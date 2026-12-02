//! The Flexus Core 100 page talks to `tools/klipsch_ble.py serve`.
//!
//! One process holds the BLE link. Each panel call writes one command and reads one
//! JSON line. The process exits itself after 90 s of silence, or when the bar drops
//! the link. A dead process is started again inside that call, once. The
//! characteristic bytes are the tool's; this module only accepts the commands the
//! 2026-11-30 listen justified.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::Mutex;

/// How long the first answer may take. The tool scans and connects before it prints.
const GREET_LIMIT: Duration = Duration::from_secs(25);
/// A command on a link that is already up.
const COMMAND_LIMIT: Duration = Duration::from_secs(8);

pub struct Soundbar {
    program: PathBuf,
    args: Vec<String>,
    link: Mutex<Option<Link>>,
}

struct Link {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<tokio::process::ChildStdout>,
    /// The greeting has not been handed to a caller yet.
    fresh: bool,
    greeting: Value,
}

impl Soundbar {
    /// The repo's tool, on the host's Bluetooth adapter.
    pub fn standard(root: &Path) -> Soundbar {
        let venv = root.join(".venv/bin/python");
        let python = if venv.is_file() {
            venv
        } else {
            PathBuf::from("python3")
        };
        Soundbar::new(
            python,
            vec![
                root.join("tools/klipsch_ble.py")
                    .to_string_lossy()
                    .into_owned(),
                "serve".to_owned(),
            ],
        )
    }

    pub fn new(program: PathBuf, args: Vec<String>) -> Soundbar {
        Soundbar {
            program,
            args,
            link: Mutex::new(None),
        }
    }

    /// Run one command. `status` on a fresh process is the tool's greeting.
    /// A dead link is dropped and started once more before the error is returned.
    /// Callers share `link`, so overlapping polls wait on that one attempt.
    pub async fn call(&self, command: &str) -> Result<Value, String> {
        let mut guard = self.link.lock().await;
        if let Some(link) = guard.as_mut() {
            match exchange(link, command).await {
                Ok(value) => return Ok(value),
                Err(Failure::Refused(error)) => {
                    *guard = None;
                    return Err(error);
                }
                Err(Failure::Dead(_)) => *guard = None,
            }
        }
        let mut link = self.spawn().await?;
        match exchange(&mut link, command).await {
            Ok(value) => {
                *guard = Some(link);
                Ok(value)
            }
            Err(Failure::Dead(error) | Failure::Refused(error)) => Err(error),
        }
    }

    async fn spawn(&self) -> Result<Link, String> {
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        let mut child = command
            .spawn()
            .map_err(|error| format!("cannot start the soundbar tool: {error}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "the soundbar tool has no stdin".to_owned())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "the soundbar tool has no stdout".to_owned())?;
        let mut link = Link {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            fresh: true,
            greeting: Value::Null,
        };
        link.greeting = answer(read_line(&mut link, GREET_LIMIT).await?)?;
        if link.child.id().is_none() {
            return Err("the soundbar tool exited before it answered".to_owned());
        }
        Ok(link)
    }
}

/// The tool command for one POST body. Exactly one of the keys the page sends.
pub fn command(body: &Map<String, Value>) -> Result<String, String> {
    if body.len() != 1 {
        return Err("send one of volume, mute, input, dialog, transport".to_owned());
    }
    if let Some(volume) = body.get("volume") {
        return match volume {
            Value::String(word) if word == "up" || word == "down" => Ok(format!("volume {word}")),
            Value::Number(level) => {
                let Some(level) = level.as_u64() else {
                    return Err("volume is 0-255".to_owned());
                };
                if level > 255 {
                    return Err("volume is 0-255".to_owned());
                }
                Ok(format!("volume {level}"))
            }
            _ => Err("volume is up, down, or 0-255".to_owned()),
        };
    }
    if let Some(mute) = body.get("mute") {
        return match mute.as_bool() {
            Some(true) => Ok("mute 1".to_owned()),
            Some(false) => Ok("mute 0".to_owned()),
            None => Err("mute is true or false".to_owned()),
        };
    }
    if let Some(input) = body.get("input") {
        return match input.as_u64() {
            Some(id) if matches!(id, 1 | 2 | 3 | 5) => Ok(format!("input {id}")),
            _ => Err("input is 1, 2, 3, or 5".to_owned()),
        };
    }
    if let Some(dialog) = body.get("dialog") {
        return match dialog.as_u64() {
            Some(level) if level <= 3 => Ok(format!("dialog {level}")),
            _ => Err("dialog is 0, 1, 2, or 3".to_owned()),
        };
    }
    if let Some(transport) = body.get("transport") {
        return match transport.as_str() {
            Some(word @ ("play" | "next" | "prev")) => Ok(word.to_owned()),
            _ => Err("transport is play, next, or prev".to_owned()),
        };
    }
    Err("send one of volume, mute, input, dialog, transport".to_owned())
}

enum Failure {
    /// The process is gone, or the pipe closed. The caller starts one new link.
    Dead(String),
    /// The tool answered and refused the command. The link is not started again.
    Refused(String),
}

async fn exchange(link: &mut Link, command: &str) -> Result<Value, Failure> {
    if command == "status" && link.fresh {
        link.fresh = false;
        return Ok(link.greeting.clone());
    }
    link.fresh = false;
    if let Err(error) = send(link, command).await {
        return Err(Failure::Dead(error));
    }
    match read_line(link, COMMAND_LIMIT).await {
        Ok(value) => answer(value).map_err(Failure::Refused),
        Err(error) => Err(Failure::Dead(error)),
    }
}

async fn send(link: &mut Link, command: &str) -> Result<(), String> {
    link.stdin
        .write_all(format!("{command}\n").as_bytes())
        .await
        .map_err(|error| format!("the soundbar link closed: {error}"))?;
    link.stdin
        .flush()
        .await
        .map_err(|error| format!("the soundbar link closed: {error}"))
}

async fn read_line(link: &mut Link, limit: Duration) -> Result<Value, String> {
    let mut line = String::new();
    match tokio::time::timeout(limit, link.stdout.read_line(&mut line)).await {
        Err(_) => Err("the soundbar did not answer".to_owned()),
        Ok(Err(error)) => Err(format!("the soundbar link closed: {error}")),
        Ok(Ok(0)) => Err("the soundbar link closed".to_owned()),
        Ok(Ok(_)) => serde_json::from_str(line.trim())
            .map_err(|_| "the soundbar tool gave no answer".to_owned()),
    }
}

fn answer(value: Value) -> Result<Value, String> {
    if value.get("ok").and_then(Value::as_bool) == Some(false) {
        let message = value
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the bar refused the command");
        return Err(message.to_owned());
    }
    if !value.is_object() {
        return Err("the soundbar tool gave no answer".to_owned());
    }
    Ok(value)
}
