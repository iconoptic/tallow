//! The firmware page. It reads each node's version from the map, and it runs
//! `tallowd ota` on the root port when a signed image is behind.
//!
//! The map writer holds that port. A run writes `data/mesh/pause` first, which
//! makes the writer let go, and removes the file when the run ends. The port
//! stays closed when the image is missing or no node is behind: opening it
//! resets the root.

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::mesh_host::Status;
use crate::ota;

const TAIL: usize = 80;
/// How long the map writer is given to notice the pause file. Its own check is one second.
const RELEASE_S: u64 = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Running,
    Done,
    Failed,
}

impl Phase {
    fn code(self) -> &'static str {
        match self {
            Phase::Idle => "idle",
            Phase::Running => "running",
            Phase::Done => "done",
            Phase::Failed => "failed",
        }
    }
}

/// Why `start` did not begin a run.
#[derive(Debug)]
pub enum StartError {
    /// The image or the map cannot be used. Nothing was paused.
    Bad(String),
    /// A run is going, or the root port is not the panel's to take.
    Busy(String),
}

impl StartError {
    pub fn status(&self) -> u16 {
        match self {
            StartError::Bad(_) => 400,
            StartError::Busy(_) => 409,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            StartError::Bad(detail) | StartError::Busy(detail) => detail,
        }
    }
}

/// One update, shared by the page. The thread is the run; dropping this stops it
/// and gives the port back.
pub struct Update {
    map_path: PathBuf,
    image_path: PathBuf,
    sig_path: PathBuf,
    lines: Arc<Mutex<Vec<String>>>,
    /// The one node the last request named. A run updates this node and no other.
    target: Mutex<Option<String>>,
    phase: Arc<Mutex<Phase>>,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Update {
    /// The image is `firmware/mesh/node/target/ota.bin` beside a map at `data/mesh/map.json`.
    pub fn new(map_path: PathBuf) -> Self {
        let image_path = map_path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .map(|root| root.join("firmware/mesh/node/target/ota.bin"))
            .unwrap_or_else(|| PathBuf::from("firmware/mesh/node/target/ota.bin"));
        let sig_path = image_path.with_extension("bin.sig");
        Self {
            map_path,
            image_path,
            sig_path,
            lines: Arc::new(Mutex::new(Vec::new())),
            target: Mutex::new(None),
            phase: Arc::new(Mutex::new(Phase::Idle)),
            stop: Arc::new(AtomicBool::new(false)),
            child: Arc::new(Mutex::new(None)),
            thread: Mutex::new(None),
        }
    }

    /// Versions, the signed image, and the lines of the run so far.
    pub fn document(&self) -> Value {
        let planned = ota::plan(&self.image_path, &self.sig_path, &self.map_path, None);
        let (image, plan_lines, due) = match planned {
            Ok(plan) => (
                json!({
                    "ready": true,
                    "product": plan.product,
                    "version": plan.version,
                }),
                plan.lines,
                plan.due,
            ),
            Err(error) => (
                json!({"ready": false, "detail": error.to_string()}),
                Vec::new(),
                Vec::new(),
            ),
        };
        let phase = *self
            .phase
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let mut lines = self
            .lines
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        // Before a run, the plan is the thing to read. A run replaces it with the tool's own lines.
        if phase == Phase::Idle && lines.is_empty() {
            lines = plan_lines;
        }
        let asked = self
            .target
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        let reflashing = if phase == Phase::Running {
            asked.as_deref()
        } else {
            None
        };
        let nodes = nodes_of(&self.map_path, &due, reflashing);
        json!({
            "nodes": nodes,
            "image": image,
            "run": {"state": phase.code(), "target": asked, "lines": lines},
        })
    }

    /// Starts a run of one node, or records that this node is not behind and
    /// leaves the port alone. A run never names a second node.
    pub fn start(&self, mesh: Option<&Arc<Status>>, target: u32) -> Result<(), StartError> {
        self.reap();
        if self.running() {
            return Err(StartError::Busy("an update is already running".to_owned()));
        }
        let asked = format!("{target:08x}");
        *self
            .target
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(asked.clone());
        let plan = ota::plan(
            &self.image_path,
            &self.sig_path,
            &self.map_path,
            Some(target),
        )
        .map_err(|error| StartError::Bad(error.to_string()))?;
        if plan.due.is_empty() {
            self.set_phase(Phase::Idle);
            self.set_lines(plan.lines);
            return Ok(());
        }
        let status = mesh.ok_or_else(|| {
            StartError::Busy(
                "the panel is not holding the root port, so this page will not open it".to_owned(),
            )
        })?;
        if status.code() != "running" {
            return Err(StartError::Busy("the root port is not free".to_owned()));
        }
        let Some(port) = status.port() else {
            return Err(StartError::Busy("the root port is not free".to_owned()));
        };
        let pause = self.map_path.with_file_name("pause");
        if pause.exists() {
            return Err(StartError::Busy("the root port is not free".to_owned()));
        }
        let exe = std::env::current_exe().map_err(|_| {
            StartError::Bad("this program could not find itself to run the update".to_owned())
        })?;
        self.stop.store(false, Ordering::SeqCst);
        self.set_phase(Phase::Running);
        self.set_lines(Vec::new());
        let lines = Arc::clone(&self.lines);
        let phase = Arc::clone(&self.phase);
        let stop = Arc::clone(&self.stop);
        let child = Arc::clone(&self.child);
        let status = Arc::clone(status);
        let image = self.image_path.clone();
        let sig = self.sig_path.clone();
        let map = self.map_path.clone();
        let handle = thread::Builder::new()
            .name("ota".to_owned())
            .spawn(move || {
                run(RunJob {
                    exe,
                    port,
                    map,
                    image,
                    sig,
                    target: asked,
                    pause,
                    status,
                    lines,
                    phase,
                    stop,
                    child,
                });
            })
            .map_err(|error| {
                self.set_phase(Phase::Failed);
                StartError::Bad(format!("the update could not start: {error}"))
            })?;
        *self
            .thread
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(handle);
        Ok(())
    }

    fn running(&self) -> bool {
        self.thread
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .as_ref()
            .is_some_and(|handle| !handle.is_finished())
    }

    fn reap(&self) {
        let mut slot = self
            .thread
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if slot.as_ref().is_some_and(JoinHandle::is_finished) {
            if let Some(handle) = slot.take() {
                let _ = handle.join();
            }
        }
    }

    fn set_phase(&self, phase: Phase) {
        *self
            .phase
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = phase;
    }

    fn set_lines(&self, lines: Vec<String>) {
        *self
            .lines
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = lines;
    }
}

impl Drop for Update {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(child) = self
            .child
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .as_mut()
        {
            let _ = child.kill();
        }
        if let Some(handle) = self
            .thread
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .take()
        {
            let _ = handle.join();
        }
    }
}

/// The pause file. Removing it is what lets the map writer take the port again.
struct Pause(PathBuf);

impl Drop for Pause {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

struct RunJob {
    exe: PathBuf,
    port: String,
    map: PathBuf,
    image: PathBuf,
    sig: PathBuf,
    target: String,
    pause: PathBuf,
    status: Arc<Status>,
    lines: Arc<Mutex<Vec<String>>>,
    phase: Arc<Mutex<Phase>>,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

fn run(job: RunJob) {
    let RunJob {
        exe,
        port,
        map,
        image,
        sig,
        target,
        pause: pause_path,
        status,
        lines,
        phase,
        stop,
        child,
    } = job;
    if OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pause_path)
        .is_err()
    {
        push(&lines, "the root port is not free");
        *phase.lock().unwrap_or_else(|poison| poison.into_inner()) = Phase::Failed;
        return;
    }
    let _pause = Pause(pause_path);
    let deadline = Instant::now() + Duration::from_secs(RELEASE_S);
    loop {
        if stop.load(Ordering::SeqCst) {
            *phase.lock().unwrap_or_else(|poison| poison.into_inner()) = Phase::Failed;
            return;
        }
        if status.code() == "paused" {
            break;
        }
        if Instant::now() >= deadline {
            push(&lines, "the map writer did not let go of the port");
            *phase.lock().unwrap_or_else(|poison| poison.into_inner()) = Phase::Failed;
            return;
        }
        thread::sleep(Duration::from_millis(200));
    }
    let mut command = Command::new(exe);
    command
        .arg("ota")
        .arg("--port")
        .arg(port)
        .arg("--map")
        .arg(map)
        .arg("--image")
        .arg(image)
        .arg("--sig")
        .arg(sig)
        .arg("--target")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut spawned = match command.spawn() {
        Ok(spawned) => spawned,
        Err(error) => {
            push(&lines, &format!("the update could not start: {error}"));
            *phase.lock().unwrap_or_else(|poison| poison.into_inner()) = Phase::Failed;
            return;
        }
    };
    let stdout = spawned.stdout.take();
    let stderr = spawned.stderr.take();
    *child.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(spawned);
    // The two pipes are read on their own threads so one full pipe cannot stall the tool.
    let out_lines = Arc::clone(&lines);
    let err_lines = Arc::clone(&lines);
    let out = thread::spawn(move || {
        if let Some(pipe) = stdout {
            read_pipe(pipe, &out_lines);
        }
    });
    let err = thread::spawn(move || {
        if let Some(pipe) = stderr {
            read_pipe(pipe, &err_lines);
        }
    });
    let status_code = loop {
        if stop.load(Ordering::SeqCst) {
            if let Some(running) = child
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .as_mut()
            {
                let _ = running.kill();
            }
        }
        let waited = child
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .as_mut()
            .and_then(|running| running.try_wait().ok())
            .flatten();
        if let Some(code) = waited {
            break code.success();
        }
        thread::sleep(Duration::from_millis(100));
    };
    drop(
        child
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .take(),
    );
    let _ = out.join();
    let _ = err.join();
    *phase.lock().unwrap_or_else(|poison| poison.into_inner()) = if status_code {
        Phase::Done
    } else {
        Phase::Failed
    };
}

fn read_pipe(pipe: impl std::io::Read, lines: &Mutex<Vec<String>>) {
    for line in BufReader::new(pipe).lines() {
        let Ok(line) = line else {
            break;
        };
        push(lines, line.trim_end());
    }
}

fn push(lines: &Mutex<Vec<String>>, line: &str) {
    if line.is_empty() {
        return;
    }
    let mut kept = lines.lock().unwrap_or_else(|poison| poison.into_inner());
    if kept.len() >= TAIL {
        let drop_at = usize::from(kept.len() > 1);
        kept.remove(drop_at);
    }
    kept.push(line.to_owned());
}

fn nodes_of(path: &Path, due: &[u32], reflashing: Option<&str>) -> Vec<Value> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    let Some(nodes) = value.get("nodes").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut rows: Vec<Value> = nodes
        .iter()
        .filter(|(id, _)| !id.is_empty())
        .map(|(id, row)| {
            let id = id.to_ascii_lowercase();
            let mut node = json!({"id": id});
            let reported = firmware(row);
            if let Some((product, running, floor)) = reported {
                node["product"] = json!(product);
                node["running"] = json!(running);
                node["floor"] = json!(floor);
            }
            let behind = u32::from_str_radix(&id, 16)
                .ok()
                .is_some_and(|parsed| due.contains(&parsed));
            if reflashing == Some(id.as_str()) {
                node["mark"] = json!("reflashing");
            } else if reported.is_none() || behind {
                node["mark"] = json!("missing");
            }
            node
        })
        .collect();
    rows.sort_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    rows
}

fn firmware(row: &Value) -> Option<(u64, u64, u64)> {
    let product = row.get("product")?.as_u64()?;
    let running = row.get("running")?.as_u64()?;
    let floor = row.get("floor")?.as_u64()?;
    if product > u64::from(u8::MAX) || running > u64::from(u32::MAX) || floor > u64::from(u32::MAX)
    {
        return None;
    }
    Some((product, running, floor))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::testing::TempDir;

    /// A repo-shaped tree: the map is `data/mesh/map.json` and the image is the node target.
    fn laid_out(running: u32, version: u32) -> (TempDir, Update) {
        let dir = TempDir::new("ota-page");
        let map = dir.path().join("data/mesh/map.json");
        fs::create_dir_all(map.parent().expect("mesh dir")).expect("mesh dir");
        fs::write(
            &map,
            format!(r#"{{"nodes":{{"0a0b0c0d":{{"product":1,"running":{running},"floor":1}}}}}}"#),
        )
        .expect("map");
        let image = dir.path().join("firmware/mesh/node/target/ota.bin");
        fs::create_dir_all(image.parent().expect("target")).expect("target");
        fs::write(&image, [0_u8]).expect("image");
        let mut sig = vec![1_u8];
        sig.extend(version.to_le_bytes());
        sig.resize(69, 0);
        fs::write(image.with_extension("bin.sig"), sig).expect("sig");
        let update = Update::new(map);
        (dir, update)
    }

    #[test]
    fn a_node_already_current_does_not_touch_the_port() {
        let (dir, update) = laid_out(5, 2);
        update.start(None, 0x0a0b_0c0d).expect("nobody is behind");
        let pause = dir.path().join("data/mesh/pause");
        assert!(!pause.exists());
        let doc = update.document();
        let lines = doc["run"]["lines"].as_array().expect("lines");
        assert!(
            lines
                .iter()
                .any(|line| line.as_str().unwrap().contains("already at version")),
            "{lines:?}"
        );
        assert_eq!(doc["run"]["state"].as_str(), Some("idle"));
        assert_eq!(doc["image"]["version"].as_u64(), Some(2));
        assert_eq!(doc["nodes"][0]["running"].as_u64(), Some(5));
        assert!(doc["nodes"][0].get("mark").is_none());
        assert_eq!(doc["run"]["target"].as_str(), Some("0a0b0c0d"));
    }

    #[test]
    fn a_node_behind_is_not_started_without_the_root_port() {
        let (dir, update) = laid_out(1, 2);
        let error = update.start(None, 0x0a0b_0c0d).expect_err("no port");
        assert_eq!(error.status(), 409);
        assert!(!dir.path().join("data/mesh/pause").exists());
        let doc = update.document();
        assert_eq!(doc["run"]["state"].as_str(), Some("idle"));
        assert_eq!(doc["nodes"][0]["mark"].as_str(), Some("missing"));
        assert_ne!(doc["nodes"][0]["mark"].as_str(), Some("reflashing"));
    }

    #[test]
    fn a_missing_image_is_refused_before_any_pause() {
        let dir = TempDir::new("ota-missing");
        let map = dir.path().join("mesh-map.json");
        fs::write(
            &map,
            r#"{"nodes":{"aaaaaaaa":{"product":1,"running":1,"floor":1}}}"#,
        )
        .expect("map");
        let update = Update::new(map);
        let error = update.start(None, 0xaaaa_aaaa).expect_err("no image");
        assert_eq!(error.status(), 400);
        assert!(error.detail().contains("ota-image"));
        assert!(!dir.path().join("pause").exists());
        let doc = update.document();
        assert_eq!(doc["image"]["ready"].as_bool(), Some(false));
        assert_eq!(doc["nodes"][0]["running"].as_u64(), Some(1));
    }

    #[test]
    fn a_request_names_one_node_and_leaves_the_other_missing() {
        let (dir, update) = laid_out(1, 2);
        let map = dir.path().join("data/mesh/map.json");
        fs::write(
            &map,
            r#"{"nodes":{"0a0b0c0d":{"product":1,"running":1,"floor":1},"0a0b0c0e":{"product":1,"running":9,"floor":1},"0a0b0c0f":{}}}"#,
        )
        .expect("map");
        update
            .start(None, 0x0a0b_0c0e)
            .expect("the current node is not sent");
        assert!(!dir.path().join("data/mesh/pause").exists());
        let doc = update.document();
        assert_eq!(doc["run"]["target"].as_str(), Some("0a0b0c0e"));
        assert_eq!(doc["run"]["state"].as_str(), Some("idle"));
        let nodes = doc["nodes"].as_array().expect("nodes");
        assert_eq!(nodes[0]["mark"].as_str(), Some("missing"));
        assert!(nodes[1].get("mark").is_none(), "{nodes:?}");
        assert_eq!(nodes[2]["mark"].as_str(), Some("missing"));
        let lines = doc["run"]["lines"].as_array().expect("lines");
        assert!(
            lines.iter().any(|line| {
                line.as_str()
                    .unwrap()
                    .contains("0a0b0c0e is already at version")
            }),
            "{lines:?}"
        );
        assert!(lines
            .iter()
            .all(|line| { !line.as_str().unwrap().contains("update 0a0b0c0d") }));
    }
}
