//! The `/agent` terminal. One browser at a time (the stats pane is the exception: one session per viewer, up to four). A new socket hangs up the
//! previous one, then runs the same fixed command. Nothing in a request is
//! placed on that command line, and the bytes in either direction are not logged.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde_json::Value;
use tokio::sync::{oneshot, watch};
use tokio::time::timeout;

use super::Panel;

const FIRST_SIZE: Duration = Duration::from_secs(5);
const HANDOFF: Duration = Duration::from_secs(2);
const INPUT_MAX: usize = 64 * 1024;
const COLS_MIN: u64 = 2;
const COLS_MAX: u64 = 500;
const ROWS_MIN: u64 = 1;
const ROWS_MAX: u64 = 200;
const FAILED: &[u8] = b"the agent session did not start\r\n";
/// Stats viewers at once. Each has its own session; one more is refused.
pub(super) const STATS_MAX: usize = 4;
const STATS_FULL: &[u8] = b"too many stats viewers (4 at most); close another tab and reload\r\n";

/// The program the session runs. The production value is [`hermes_command`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
}

/// `hermes --tui --continue` inside the den container, as uid 10000.
/// A default `podman exec` is root, so the user is part of the command.
pub(super) fn hermes_command() -> CommandSpec {
    CommandSpec {
        program: "ssh".to_owned(),
        args: [
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=8",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "ClearAllForwardings=yes",
            "-o",
            "ForwardAgent=no",
            "-o",
            "ForwardX11=no",
            "-tt",
            "cbronson@192.168.86.41",
            "podman",
            "exec",
            "--user",
            "10000",
            "--interactive",
            "--tty",
            "agent-den-hermes",
            "/opt/hermes/bin/hermes",
            "--tui",
            "--continue",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    }
}

/// The log view: the container's own output and every Hermes log, followed.
/// Read-only: the page sends no keys, and the command reads none.
pub(super) fn logs_command() -> CommandSpec {
    let mut spec = hermes_command();
    let host = spec
        .args
        .iter()
        .position(|arg| arg == "cbronson@192.168.86.41")
        .expect("host in hermes_command");
    spec.args.truncate(host + 1);
    spec.args.push(
        "podman logs -f --tail 300 agent-den-hermes 2>&1 & P=$!; \
         podman exec --user 10000 agent-den-hermes sh -c 'tail -n 200 -F /opt/data/logs/*.log'; \
         kill $P"
            .to_owned(),
    );
    spec
}

/// The eye pane's stats: `tools/agent_stats.py` in this checkout, run here
/// (this host is the den VM's hypervisor; the script reaches the den itself).
pub(super) fn stats_command() -> CommandSpec {
    let home = nonempty("HOME").unwrap_or_else(|| "/home/btgrant".to_owned());
    CommandSpec {
        program: "/usr/bin/python3".to_owned(),
        args: vec![format!("{home}/Projects/tallow/tools/agent_stats.py")],
    }
}

/// The environment handed to the command. Anything else the panel inherited stays here.
pub(super) fn limited_env() -> Vec<(String, String)> {
    let mut env = Vec::new();
    if let Some(home) = nonempty("HOME") {
        env.push(("HOME".to_owned(), home));
    }
    if let Some(user) = nonempty("USER") {
        let logname = nonempty("LOGNAME").unwrap_or_else(|| user.clone());
        env.push(("USER".to_owned(), user));
        env.push(("LOGNAME".to_owned(), logname));
    }
    env.push((
        "PATH".to_owned(),
        nonempty("PATH").unwrap_or_else(|| "/usr/bin:/bin".to_owned()),
    ));
    env.push(("TERM".to_owned(), "xterm-256color".to_owned()));
    env.push(("LANG".to_owned(), "C.UTF-8".to_owned()));
    env
}

fn nonempty(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|value| !value.is_empty())
}

/// A text frame the browser may send. Anything else, including an extra field, is refused.
pub(super) fn parse_resize(text: &str) -> Option<PtySize> {
    let value: Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    if object.len() != 2 {
        return None;
    }
    let cols = object.get("cols")?.as_u64()?;
    let rows = object.get("rows")?.as_u64()?;
    if !(COLS_MIN..=COLS_MAX).contains(&cols) || !(ROWS_MIN..=ROWS_MAX).contains(&rows) {
        return None;
    }
    Some(PtySize {
        rows: rows as u16,
        cols: cols as u16,
        pixel_width: 0,
        pixel_height: 0,
    })
}

fn fallback_size() -> PtySize {
    PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    }
}

/// Who holds the one live session, and which command it runs.
pub(super) struct AgentSession {
    command: Mutex<CommandSpec>,
    live: Mutex<Option<Live>>,
}

struct Live {
    cancel: watch::Sender<bool>,
    finished: oneshot::Receiver<()>,
}

struct Claim {
    cancel: watch::Receiver<bool>,
    previous: Option<oneshot::Receiver<()>>,
    /// Dropped when this session ends, which releases the next one.
    done: oneshot::Sender<()>,
}

impl AgentSession {
    pub(super) fn new() -> Self {
        Self::running(hermes_command())
    }

    pub(super) fn running(spec: CommandSpec) -> Self {
        Self {
            command: Mutex::new(spec),
            live: Mutex::new(None),
        }
    }

    #[cfg(test)]
    pub(super) fn set_command(&self, program: &str, args: &[&str]) {
        *self
            .command
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = CommandSpec {
            program: program.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        };
    }

    fn command(&self) -> CommandSpec {
        self.command
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    /// Takes the session. The previous one is told to hang up.
    fn claim(&self) -> Claim {
        let (cancel_tx, cancel_rx) = watch::channel(false);
        let (done_tx, done_rx) = oneshot::channel();
        let mut live = self
            .live
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let previous = live.replace(Live {
            cancel: cancel_tx,
            finished: done_rx,
        });
        let previous = previous.map(|old| {
            let _ = old.cancel.send(true);
            old.finished
        });
        Claim {
            cancel: cancel_rx,
            previous,
            done: done_tx,
        }
    }
}

impl Claim {
    fn is_cancelled(&self) -> bool {
        self.cancel.has_changed().unwrap_or(true) || *self.cancel.borrow()
    }

    async fn until_cancelled(&mut self) {
        if self.is_cancelled() {
            return;
        }
        let _ = self.cancel.changed().await;
    }
}

enum ToChild {
    Bytes(Vec<u8>),
    Size(PtySize),
}

struct Pty {
    output: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    to_child: Sender<ToChild>,
    child: Box<dyn Child + Send + Sync>,
}

impl Pty {
    fn open(spec: &CommandSpec, size: PtySize) -> Result<Self, ()> {
        let pair = native_pty_system().openpty(size).map_err(|_| ())?;
        let mut cmd = CommandBuilder::new(&spec.program);
        cmd.args(&spec.args);
        cmd.env_clear();
        for (key, value) in limited_env() {
            cmd.env(key, value);
        }
        make_raw(pair.master.as_ref());
        let child = pair.slave.spawn_command(cmd).map_err(|_| ())?;
        let reader = pair.master.try_clone_reader().map_err(|_| ())?;
        let writer = pair.master.take_writer().map_err(|_| ())?;
        let (out_tx, out_rx) = tokio::sync::mpsc::unbounded_channel();
        thread::spawn(move || read_output(reader, out_tx));
        let (in_tx, in_rx) = mpsc::channel();
        let master = pair.master;
        thread::spawn(move || write_input(master, writer, in_rx));
        Ok(Self {
            output: out_rx,
            to_child: in_tx,
            child,
        })
    }

    fn write(&self, bytes: &[u8]) -> Result<(), ()> {
        self.to_child
            .send(ToChild::Bytes(bytes.to_vec()))
            .map_err(|_| ())
    }

    fn resize(&self, size: PtySize) -> Result<(), ()> {
        self.to_child.send(ToChild::Size(size)).map_err(|_| ())
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        hangup(&mut *self.child);
    }
}

fn read_output(mut reader: Box<dyn Read + Send>, tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>) {
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        }
    }
}

fn write_input(
    master: Box<dyn MasterPty + Send>,
    mut writer: Box<dyn Write + Send>,
    rx: Receiver<ToChild>,
) {
    while let Ok(message) = rx.recv() {
        match message {
            ToChild::Bytes(bytes) => {
                if writer
                    .write_all(&bytes)
                    .and_then(|()| writer.flush())
                    .is_err()
                {
                    break;
                }
            }
            ToChild::Size(size) => {
                let _ = master.resize(size);
            }
        }
    }
}

/// The pty starts cooked, which echoes the TUI's terminal-query replies onto the screen.
/// Raw mode is what ssh copies onto the remote pty.
fn make_raw(master: &dyn MasterPty) {
    let Some(fd) = master.as_raw_fd() else {
        return;
    };
    let mut termios = unsafe { std::mem::zeroed::<libc::termios>() };
    // SAFETY: `fd` is the pty master just opened, and `termios` is a local struct
    // `tcgetattr` fills. A failure leaves the pty as it was.
    if unsafe { libc::tcgetattr(fd, &mut termios) } != 0 {
        return;
    }
    // SAFETY: `cfmakeraw` only writes the struct we own.
    unsafe { libc::cfmakeraw(&mut termios) };
    // SAFETY: `tcsetattr` applies that struct to the same pty. `TCSANOW` does not wait.
    let _ = unsafe { libc::tcsetattr(fd, libc::TCSANOW, &termios) };
}

/// The child is a session leader. Signal its process group, then the process itself.
fn hangup(child: &mut dyn Child) {
    if let Some(pid) = child.process_id().and_then(|pid| i32::try_from(pid).ok()) {
        // SAFETY: `kill` with a negative pid signals that process group. The child
        // called `setsid` before exec, so this pid is the group leader. A pid that
        // has already exited makes `kill` return an error, which is ignored.
        unsafe {
            libc::kill(-pid, libc::SIGHUP);
        }
    }
    let _ = child.kill();
}

/// The read-only stats pane: every viewer runs its own PTY, up to [`STATS_MAX`],
/// and none hangs up another. A viewer past the cap is refused.
pub(super) struct StatsPool {
    command: Mutex<CommandSpec>,
    live: Arc<AtomicUsize>,
}

/// One stats seat. Dropping it frees the seat.
struct Seat(Arc<AtomicUsize>);

impl Drop for Seat {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl StatsPool {
    pub(super) fn running(spec: CommandSpec) -> Self {
        Self {
            command: Mutex::new(spec),
            live: Arc::new(AtomicUsize::new(0)),
        }
    }

    #[cfg(test)]
    pub(super) fn set_command(&self, program: &str, args: &[&str]) {
        *self
            .command
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = CommandSpec {
            program: program.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        };
    }

    fn command(&self) -> CommandSpec {
        self.command
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn seat(&self) -> Option<Seat> {
        self.live
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < STATS_MAX).then_some(n + 1)
            })
            .ok()
            .map(|_| Seat(self.live.clone()))
    }
}

/// Runs one browser socket. Returns when the socket closes or a newer one takes over.
pub(super) async fn serve(panel: Arc<Panel>, socket: WebSocket) {
    serve_on(&panel.agent, socket).await;
}

/// `/agent/stats`: the stats TUI, one session per viewer.
pub(super) async fn serve_stats(panel: Arc<Panel>, mut socket: WebSocket) {
    let pool = &panel.agent_stats;
    let Some(_seat) = pool.seat() else {
        let _ = socket
            .send(Message::Binary(Bytes::from_static(STATS_FULL)))
            .await;
        let _ = socket.send(Message::Close(None)).await;
        return;
    };
    // Nothing cancels this claim: no other viewer displaces this one. The
    // sender stays alive here, since a dropped one reads as cancelled.
    let (_keep, cancel) = watch::channel(false);
    let (done, _) = oneshot::channel();
    let mut claim = Claim {
        cancel,
        previous: None,
        done,
    };
    let Some((size, early)) = first_size(&mut socket, &mut claim).await else {
        return;
    };
    run_after_size(pool.command(), &mut claim, &mut socket, size, early).await;
}

/// `/agent/logs`: its own slot, so the log view never hangs up the agent.
pub(super) async fn serve_logs(panel: Arc<Panel>, socket: WebSocket) {
    serve_on(&panel.agent_logs, socket).await;
}

async fn serve_on(session: &AgentSession, mut socket: WebSocket) {
    let mut claim = session.claim();
    // Held until this function returns, which is when the next session may start.
    let _done = &claim.done;
    if let Some(previous) = claim.previous.take() {
        let _ = timeout(HANDOFF, previous).await;
    }
    if claim.is_cancelled() {
        return;
    }
    let Some((size, early)) = first_size(&mut socket, &mut claim).await else {
        return;
    };
    if claim.is_cancelled() {
        return;
    }
    run_after_size(session.command(), &mut claim, &mut socket, size, early).await;
}

async fn run_after_size(
    spec: CommandSpec,
    claim: &mut Claim,
    socket: &mut WebSocket,
    size: PtySize,
    early: Vec<u8>,
) {
    let Ok(mut pty) = Pty::open(&spec, size) else {
        let _ = socket
            .send(Message::Binary(Bytes::from_static(FAILED)))
            .await;
        return;
    };
    if !early.is_empty() && pty.write(&early).is_err() {
        return;
    }
    drive(claim, socket, &mut pty).await;
}

async fn first_size(socket: &mut WebSocket, claim: &mut Claim) -> Option<(PtySize, Vec<u8>)> {
    let waiting = async {
        let mut early = Vec::new();
        loop {
            tokio::select! {
                biased;
                _ = claim.until_cancelled() => return None,
                incoming = socket.recv() => {
                    match incoming {
                        Some(Ok(Message::Text(text))) => {
                            if let Some(size) = parse_resize(text.as_str()) {
                                return Some((size, early));
                            }
                        }
                        Some(Ok(Message::Binary(bytes))) => {
                            if early.len().saturating_add(bytes.len()) <= INPUT_MAX {
                                early.extend_from_slice(&bytes);
                            }
                        }
                        Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                        Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return None,
                    }
                }
            }
        }
    };
    match timeout(FIRST_SIZE, waiting).await {
        Ok(found) => found,
        // A client that never sends a size still gets a session. Keystrokes
        // that arrived during the wait were inside it, and are dropped here.
        Err(_) => Some((fallback_size(), Vec::new())),
    }
}

async fn drive(claim: &mut Claim, socket: &mut WebSocket, pty: &mut Pty) {
    loop {
        tokio::select! {
            biased;
            _ = claim.until_cancelled() => break,
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        if bytes.len() > INPUT_MAX || pty.write(&bytes).is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Text(text))) => {
                        if let Some(size) = parse_resize(text.as_str()) {
                            if pty.resize(size).is_err() {
                                break;
                            }
                        }
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                }
            }
            chunk = pty.output.recv() => {
                match chunk {
                    Some(bytes) => {
                        if socket.send(Message::Binary(Bytes::from(bytes))).await.is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stats_pane_runs_the_checkout_script() {
        let stats = stats_command();
        assert_eq!(stats.program, "/usr/bin/python3");
        assert!(stats.args[0].ends_with("/Projects/tallow/tools/agent_stats.py"));
        assert_eq!(stats.args.len(), 1);
    }

    #[test]
    fn the_log_view_runs_one_fixed_read_only_command() {
        let logs = logs_command();
        assert_eq!(logs.program, "ssh");
        assert!(logs.args.contains(&"cbronson@192.168.86.41".to_owned()));
        assert!(!logs.args.iter().any(|arg| arg == "--interactive"));
        let remote = logs.args.last().expect("remote command");
        assert!(remote.contains("podman logs -f"));
        assert!(remote.contains("tail -n 200 -F /opt/data/logs/*.log"));
        assert!(remote.contains("kill $P"));
    }

    #[test]
    fn the_hermes_command_is_the_fixed_ssh_exec() {
        let command = hermes_command();
        assert_eq!(command.program, "ssh");
        let args: Vec<&str> = command.args.iter().map(String::as_str).collect();
        assert_eq!(
            args,
            [
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=8",
                "-o",
                "StrictHostKeyChecking=yes",
                "-o",
                "ClearAllForwardings=yes",
                "-o",
                "ForwardAgent=no",
                "-o",
                "ForwardX11=no",
                "-tt",
                "cbronson@192.168.86.41",
                "podman",
                "exec",
                "--user",
                "10000",
                "--interactive",
                "--tty",
                "agent-den-hermes",
                "/opt/hermes/bin/hermes",
                "--tui",
                "--continue",
            ]
        );
    }

    #[test]
    fn the_command_environment_is_only_the_six_names() {
        let keys: Vec<String> = limited_env().into_iter().map(|(key, _)| key).collect();
        for key in &keys {
            assert!(
                matches!(
                    key.as_str(),
                    "HOME" | "USER" | "LOGNAME" | "PATH" | "TERM" | "LANG"
                ),
                "{key}"
            );
        }
        assert!(keys.iter().any(|key| key == "PATH"));
        assert!(keys.iter().any(|key| key == "TERM"));
        assert!(keys.iter().any(|key| key == "LANG"));
        assert_eq!(
            limited_env()
                .into_iter()
                .find(|(key, _)| key == "TERM")
                .map(|(_, value)| value),
            Some("xterm-256color".to_owned())
        );
    }

    #[test]
    fn a_resize_is_two_integers_in_range_and_nothing_else() {
        let size = parse_resize(r#"{"cols":80,"rows":24}"#).expect("a size");
        assert_eq!((size.cols, size.rows), (80, 24));
        assert!(parse_resize(r#"{"rows":24,"cols":2}"#).is_some());
        assert!(parse_resize(r#"{"cols":500,"rows":200}"#).is_some());
        assert!(parse_resize(r#"{"cols":1,"rows":24}"#).is_none());
        assert!(parse_resize(r#"{"cols":501,"rows":24}"#).is_none());
        assert!(parse_resize(r#"{"cols":80,"rows":0}"#).is_none());
        assert!(parse_resize(r#"{"cols":80,"rows":201}"#).is_none());
        assert!(parse_resize(r#"{"cols":80,"rows":24,"extra":1}"#).is_none());
        assert!(parse_resize(r#"{"cols":80.5,"rows":24}"#).is_none());
        assert!(parse_resize(r#"{"cols":"80","rows":24}"#).is_none());
        assert!(parse_resize("not json").is_none());
        assert!(parse_resize("").is_none());
    }
}
