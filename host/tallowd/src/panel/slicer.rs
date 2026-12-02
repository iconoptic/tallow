//! The engine behind the `/slice` page: it hands an STL to `tools/slice_stl.py`
//! and returns that tool's JSON. The tool owns the settings, the checks, and the
//! upload, so a browser, a script, and the command line all slice the same way.
//!
//! The panel never runs a shell and never passes a browser-supplied string as a
//! command-line word on its own: the file goes to a name the panel makes, and
//! the display name is passed as `--name=<text>`, which the tool reduces to
//! `[A-Za-z0-9._-]`.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tokio::process::Command;
use tokio::sync::Semaphore;

/// The largest STL the page takes.
pub const STL_MAX: usize = 200_000_000;
/// Slicing a very large file can take a while. The tool has its own limit too.
const RUN_LIMIT: Duration = Duration::from_secs(20 * 60);
/// Older G-code beyond this many files is deleted after a slice.
const KEEP_FILES: usize = 50;

#[derive(Debug, PartialEq, Eq)]
pub enum SliceError {
    /// One slice runs at a time.
    Busy,
    /// The tool could not be run or answered nothing usable.
    Failed(String),
}

pub struct Slicer {
    python: PathBuf,
    script: PathBuf,
    in_dir: PathBuf,
    out_dir: PathBuf,
    gate: Semaphore,
}

impl Slicer {
    /// The repo's tool, with files under `data_dir/slicer`.
    pub fn standard(root: &Path, data_dir: &Path) -> Slicer {
        let venv = root.join(".venv/bin/python");
        let python = if venv.is_file() {
            venv
        } else {
            PathBuf::from("python3")
        };
        Slicer::new(
            python,
            root.join("tools/slice_stl.py"),
            &data_dir.join("slicer"),
        )
    }

    pub fn new(python: PathBuf, script: PathBuf, dir: &Path) -> Slicer {
        Slicer {
            python,
            script,
            in_dir: dir.join("in"),
            out_dir: dir.join("out"),
            gate: Semaphore::new(1),
        }
    }

    fn make_dirs(&self) -> std::io::Result<()> {
        for dir in [&self.in_dir, &self.out_dir] {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)?;
        }
        Ok(())
    }

    /// Slice `bytes` (an STL named `name`). With `send`, the tool also puts the
    /// checked file on the printer. A file that fails a check is `Ok` with
    /// `"ok": false`: the page shows the reasons.
    pub async fn slice(&self, name: &str, bytes: &[u8], send: bool) -> Result<Value, SliceError> {
        let _permit = self.gate.try_acquire().map_err(|_| SliceError::Busy)?;
        self.make_dirs().map_err(|error| {
            SliceError::Failed(format!("cannot make the slicer folders: {error}"))
        })?;
        let stl = self.in_dir.join(format!("{}.stl", unique()));
        fs::write(&stl, bytes)
            .map_err(|error| SliceError::Failed(format!("cannot save the upload: {error}")))?;
        let mut command = Command::new(&self.python);
        command
            .arg(&self.script)
            .arg(&stl)
            .arg("--out")
            .arg(&self.out_dir)
            .arg(format!("--name={}", display_stem(name)))
            .arg("--json");
        if send {
            command.arg("--send");
        }
        let answer = run_json(command).await;
        let _ = fs::remove_file(&stl);
        let mut value = answer?;
        if let Some(file) = value
            .get("gcode")
            .and_then(Value::as_str)
            .and_then(|path| Path::new(path).file_name())
            .and_then(|file| file.to_str())
            .filter(|file| valid_gcode_name(file))
            .map(str::to_owned)
        {
            value["download"] = json!(format!("/slice/files/{file}"));
            value["file"] = json!(file);
        }
        self.prune();
        Ok(value)
    }

    /// Put an existing output file on the printer, through the tool's own check.
    pub async fn send(&self, name: &str) -> Result<Value, SliceError> {
        let path = self
            .path_of(name)
            .ok_or_else(|| SliceError::Failed("no such file".to_owned()))?;
        let _permit = self.gate.try_acquire().map_err(|_| SliceError::Busy)?;
        let mut command = Command::new(&self.python);
        command
            .arg(&self.script)
            .arg(&path)
            .arg("--upload")
            .arg("--json");
        run_json(command).await
    }

    /// Output files, newest first.
    pub fn files(&self) -> Vec<Value> {
        let mut found: Vec<(SystemTime, String, u64)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.out_dir) {
            for entry in entries.flatten() {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if !valid_gcode_name(&name) {
                    continue;
                }
                if let Ok(meta) = entry.metadata() {
                    if meta.is_file() {
                        found.push((meta.modified().unwrap_or(UNIX_EPOCH), name, meta.len()));
                    }
                }
            }
        }
        found.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        found
            .into_iter()
            .map(|(time, name, size)| {
                let seconds = time
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                json!({"name": name, "size": size, "modified": seconds})
            })
            .collect()
    }

    /// The file for a download or a send, or `None` for any name this page did not make.
    pub fn path_of(&self, name: &str) -> Option<PathBuf> {
        if !valid_gcode_name(name) {
            return None;
        }
        let path = self.out_dir.join(name);
        path.is_file().then_some(path)
    }

    fn prune(&self) {
        let names: Vec<String> = self
            .files()
            .iter()
            .filter_map(|file| file["name"].as_str().map(str::to_owned))
            .collect();
        for old in names.iter().skip(KEEP_FILES) {
            let _ = fs::remove_file(self.out_dir.join(old));
            let _ = fs::remove_file(self.out_dir.join(old.replace(".gcode", ".problems.txt")));
        }
    }
}

async fn run_json(mut command: Command) -> Result<Value, SliceError> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let output = match tokio::time::timeout(RUN_LIMIT, command.output()).await {
        Err(_) => {
            return Err(SliceError::Failed(
                "slicing took too long and was stopped".to_owned(),
            ))
        }
        Ok(Err(error)) => {
            return Err(SliceError::Failed(format!(
                "cannot run the slicing tool: {error}"
            )))
        }
        Ok(Ok(output)) => output,
    };
    match serde_json::from_slice::<Value>(&output.stdout) {
        Ok(value) if value.is_object() => Ok(value),
        _ => {
            let tail = String::from_utf8_lossy(&output.stderr);
            let tail: String = tail.lines().rev().take(3).collect::<Vec<_>>().join(" | ");
            Err(SliceError::Failed(format!(
                "the slicing tool gave no answer: {}",
                tail.chars().take(300).collect::<String>()
            )))
        }
    }
}

fn unique() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}-{:x}", std::process::id())
}

/// The text the tool will reduce to a file name. Control characters and a long
/// tail are dropped here, so the argument stays one short word.
fn display_stem(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect::<String>()
}

/// A name this page makes: letters, digits, `.`, `_`, `-`, ending `.gcode`, with no
/// leading dot or dash and no `..`.
pub fn valid_gcode_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".gcode") else {
        return false;
    };
    !stem.is_empty()
        && name.len() <= 100
        && !name.starts_with(['.', '-'])
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// `a=b&c=d` with `%XX` and `+` decoded. Bad escapes are left as they are.
pub fn query_pairs(query: Option<&str>) -> Vec<(String, String)> {
    query
        .unwrap_or("")
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(key), percent_decode(value))
        })
        .collect()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_names_this_page_makes_are_valid() {
        assert!(valid_gcode_name("cube20.gcode"));
        assert!(valid_gcode_name("My_Part-v2.1.gcode"));
        for bad in [
            "../x.gcode",
            "a/b.gcode",
            "a\\b.gcode",
            ".hidden.gcode",
            "-rf.gcode",
            "x.gcode.sh",
            ".gcode",
            "a b.gcode",
            "a..b.gcode",
            "x.stl",
            "",
        ] {
            assert!(!valid_gcode_name(bad), "{bad}");
        }
        assert!(!valid_gcode_name(&format!("{}.gcode", "a".repeat(100))));
    }

    #[test]
    fn a_query_is_decoded_and_a_bad_escape_does_not_panic() {
        let pairs = query_pairs(Some("name=My%20Part+v2.stl&send=1&x=%zz&y=%4"));
        assert_eq!(pairs[0], ("name".to_owned(), "My Part v2.stl".to_owned()));
        assert_eq!(pairs[1], ("send".to_owned(), "1".to_owned()));
        assert_eq!(pairs[2].1, "%zz");
        assert_eq!(pairs[3].1, "%4");
        assert!(query_pairs(None).is_empty());
    }

    #[tokio::test]
    async fn a_second_slice_while_one_runs_is_busy() {
        let dir = std::env::temp_dir().join(format!("tallow-slicer-busy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp folder");
        let script = dir.join("slow.sh");
        std::fs::write(&script, "sleep 1\necho '{\"ok\": true}'\n").expect("a stub");
        let slicer = std::sync::Arc::new(Slicer::new(PathBuf::from("sh"), script, &dir));
        let first = {
            let slicer = slicer.clone();
            tokio::spawn(async move { slicer.slice("a.stl", b"x", false).await })
        };
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(
            slicer.slice("b.stl", b"y", false).await,
            Err(SliceError::Busy)
        );
        assert!(first.await.expect("joined").is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_display_name_loses_control_characters_and_is_bounded() {
        assert_eq!(display_stem("a\nb\u{0}c.stl"), "abc.stl");
        assert_eq!(display_stem(&"x".repeat(500)).len(), 120);
    }
}
