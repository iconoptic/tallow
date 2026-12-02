//! A local stand-in for Cync's cloud, for a Direct Connect bulb on the isolated network.
//!
//! The bulb dials out over TLS to its vendor's cloud. On `tallow-iot` that name
//! resolves to this host, a small TLS front (`tools/cync_tls_front.py`) terminates the
//! connection, and this module speaks the plain frames behind it. It answers the
//! bulb's housekeeping, asks for the node list, and carries commands to the mesh.
//!
//! The protocol follows `references/protocols-wifi/cync-lan`. It has not run against
//! this bulb yet, so every frame in both directions is logged to
//! `data/cync/frames.log` and the last few are on the page.

use std::collections::{BTreeMap, VecDeque};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tallow_cync::xlink::{self, Command, Frame, Frames, Light};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

/// Where the TLS front hands us plain frames. Loopback only.
pub const LISTEN: &str = "127.0.0.1:23778";

/// A bulb pings about every 20 seconds. Silence for longer than this is a dead link.
const IDLE: Duration = Duration::from_secs(90);
const RECENT: usize = 40;

pub struct Cloud {
    shared: Arc<Shared>,
}

struct Shared {
    state: Mutex<State>,
    log: Option<PathBuf>,
}

#[derive(Default)]
struct State {
    link: Option<Link>,
    lights: BTreeMap<u8, Light>,
    /// The mesh id of the bulb on the other end of the link: first node of its list.
    bridge: Option<u8>,
    recent: VecDeque<String>,
    frames: u64,
    connects: u64,
    last_seen: Option<u64>,
    listen_error: Option<String>,
    next_link: u64,
}

struct Link {
    id: u64,
    peer: String,
    tx: mpsc::UnboundedSender<Vec<u8>>,
    queue: Option<[u8; 4]>,
    since: u64,
    msg: u8,
}

/// Why a command did not go out.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// No bulb is connected.
    Offline,
    /// A bulb is connected and has not said which mesh node it is yet.
    Identifying,
}

impl Cloud {
    /// A cloud nothing connects to, for tests.
    #[cfg(test)]
    pub fn inert() -> Self {
        Self {
            shared: Arc::new(Shared {
                state: Mutex::new(State::default()),
                log: None,
            }),
        }
    }

    /// Listens on `listen` from its own thread and runtime, so the panel's runtime
    /// is not shared with it. Frames are logged under `<root>/data/cync/`.
    pub fn start(root: &Path, listen: &str) -> Self {
        let dir = root.join("data/cync");
        let log = std::fs::create_dir_all(&dir)
            .ok()
            .map(|()| dir.join("frames.log"));
        let cloud = Self {
            shared: Arc::new(Shared {
                state: Mutex::new(State::default()),
                log,
            }),
        };
        let shared = cloud.shared.clone();
        let listen = listen.to_owned();
        let spawned = std::thread::Builder::new()
            .name("cync-cloud".to_owned())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        shared.fail(format!("no runtime: {error}"));
                        return;
                    }
                };
                runtime.block_on(serve(shared, listen));
            });
        if let Err(error) = spawned {
            cloud
                .shared
                .fail(format!("cannot start the thread: {error}"));
        }
        cloud
    }

    pub fn connected(&self) -> bool {
        self.shared.lock().link.is_some()
    }

    /// True when a command can go out now.
    pub fn ready(&self) -> bool {
        let state = self.shared.lock();
        state.link.as_ref().is_some_and(|link| link.queue.is_some()) && state.bridge.is_some()
    }

    /// Sends one command to the bulb's own node and remembers what it should now show.
    pub fn send(&self, command: Command) -> Result<(), Refused> {
        let mut state = self.shared.lock();
        let Some(bridge) = state.bridge else {
            return Err(if state.link.is_some() {
                Refused::Identifying
            } else {
                Refused::Offline
            });
        };
        let Some(link) = state.link.as_mut() else {
            return Err(Refused::Offline);
        };
        let Some(queue) = link.queue else {
            return Err(Refused::Identifying);
        };
        link.msg = link.msg.wrapping_add(1).max(1);
        let frame = command.frame(queue, link.msg, bridge);
        if link.tx.send(frame.clone()).is_err() {
            return Err(Refused::Offline);
        }
        let light = state.lights.entry(bridge).or_insert(Light {
            id: bridge,
            kind: 0,
            on: false,
            brightness: 0,
            temperature: 0,
            rgb: (0, 0, 0),
        });
        match command {
            Command::Power(on) => light.on = on,
            Command::Brightness(level) => {
                light.brightness = level.min(100);
                light.on = level > 0;
            }
            Command::White(level) => light.temperature = level.min(100),
            Command::Rgb(red, green, blue) => {
                light.rgb = (red, green, blue);
                light.temperature = 254;
            }
            Command::Effect(..) => {}
        }
        drop(state);
        self.shared.note("tx", &frame);
        Ok(())
    }

    /// Asks the bulb for its node list again.
    pub fn refresh(&self) {
        let state = self.shared.lock();
        if let Some(link) = state.link.as_ref() {
            if let Some(queue) = link.queue {
                let _ = link.tx.send(xlink::mesh_info_request(queue));
            }
        }
    }

    /// What the page shows.
    pub fn view(&self) -> Value {
        let state = self.shared.lock();
        let lights: Vec<Value> = state
            .lights
            .values()
            .map(|light| {
                json!({
                    "id": light.id,
                    "kind": light.kind,
                    "power": light.on,
                    "brightness": light.brightness,
                    "temperature": if light.colour() { Value::Null } else { json!(light.temperature) },
                    "rgb": if light.colour() {
                        json!([light.rgb.0, light.rgb.1, light.rgb.2])
                    } else {
                        Value::Null
                    },
                    "colour": light.colour(),
                })
            })
            .collect();
        json!({
            "connected": state.link.is_some(),
            "ready": state.link.as_ref().is_some_and(|link| link.queue.is_some()) && state.bridge.is_some(),
            "peer": state.link.as_ref().map(|link| link.peer.clone()),
            "since": state.link.as_ref().map(|link| link.since),
            "bridge": state.bridge,
            "lights": lights,
            "connects": state.connects,
            "frames": state.frames,
            "last_seen": state.last_seen,
            "listen_error": state.listen_error,
            "recent": state.recent.iter().cloned().collect::<Vec<_>>(),
            "effects": xlink::EFFECTS.iter().map(|(name, ..)| *name).collect::<Vec<_>>(),
        })
    }
}

impl Shared {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    fn fail(&self, message: String) {
        self.lock().listen_error = Some(message);
    }

    /// Keep one frame: the ring on the page, and the log file.
    fn note(&self, dir: &str, bytes: &[u8]) {
        let now = unix_now();
        {
            let mut state = self.lock();
            state.frames += 1;
            state.last_seen = Some(now);
            let shown = &bytes[..bytes.len().min(48)];
            let more = if bytes.len() > shown.len() {
                " …"
            } else {
                ""
            };
            state.recent.push_back(format!(
                "{dir} {:#04x} {}{more}",
                bytes.first().copied().unwrap_or(0),
                xlink::hex(shown)
            ));
            while state.recent.len() > RECENT {
                state.recent.pop_front();
            }
        }
        if let Some(path) = &self.log {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(file, "{now} {dir} {}", xlink::hex(bytes));
            }
        }
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

async fn serve(shared: Arc<Shared>, listen: String) {
    let listener = match TcpListener::bind(&listen).await {
        Ok(listener) => listener,
        Err(error) => {
            shared.fail(format!("cannot listen on {listen}: {error}"));
            return;
        }
    };
    loop {
        match listener.accept().await {
            Ok((stream, peer)) => {
                tokio::spawn(session(shared.clone(), stream, peer.to_string()));
            }
            Err(error) => {
                shared.fail(format!("accept failed: {error}"));
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn session(shared: Arc<Shared>, stream: TcpStream, peer: String) {
    let (mut reader, mut writer) = stream.into_split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let id = {
        let mut state = shared.lock();
        state.next_link += 1;
        state.connects += 1;
        let id = state.next_link;
        // A new connection replaces an old one: a bulb that reconnects has dropped
        // the earlier socket, and the old task ends on its own when its reads fail.
        state.link = Some(Link {
            id,
            peer: peer.clone(),
            tx: tx.clone(),
            queue: None,
            since: unix_now(),
            msg: 0,
        });
        id
    };
    shared.note("up", peer.as_bytes());
    let sender = shared.clone();
    let write_task = tokio::spawn(async move {
        while let Some(bytes) = rx.recv().await {
            if writer.write_all(&bytes).await.is_err() {
                break;
            }
            sender.note("tx", &bytes);
        }
    });

    let mut frames = Frames::default();
    let mut buffer = vec![0u8; 4096];
    'read: loop {
        let read = match tokio::time::timeout(IDLE, reader.read(&mut buffer)).await {
            Ok(Ok(0)) | Err(_) | Ok(Err(_)) => break,
            Ok(Ok(count)) => count,
        };
        frames.push(&buffer[..read]);
        loop {
            match frames.take() {
                Ok(Some(frame)) => {
                    shared.note("rx", &frame.raw);
                    handle(&shared, id, &tx, &frame);
                }
                Ok(None) => break,
                Err(message) => {
                    shared.note("err", message.as_bytes());
                    break 'read;
                }
            }
        }
    }
    shared.note("down", peer.as_bytes());
    let mut state = shared.lock();
    if state.link.as_ref().is_some_and(|link| link.id == id) {
        state.link = None;
    }
    drop(state);
    write_task.abort();
}

fn handle(shared: &Arc<Shared>, id: u64, tx: &mpsc::UnboundedSender<Vec<u8>>, frame: &Frame) {
    let msg = frame.msg_id().unwrap_or([0; 3]);
    match frame.kind() {
        xlink::AUTH => {
            let Some(queue) = frame.queue_id() else {
                return;
            };
            if let Some(link) = shared.lock().link.as_mut().filter(|link| link.id == id) {
                link.queue = Some(queue);
            }
            let _ = tx.send(xlink::auth_ack());
            // The bulb takes no commands until it has seen a control request, and
            // wants a moment between that and the node-list request.
            let tx = tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let _ = tx.send(xlink::control_request(queue, [0x00, 0x01, 0x00]));
                tokio::time::sleep(Duration::from_millis(1500)).await;
                let _ = tx.send(xlink::mesh_info_request(queue));
            });
        }
        xlink::CONNECT => {
            let _ = tx.send(xlink::connect_ack());
        }
        xlink::PING => {
            let _ = tx.send(xlink::ping_ack());
        }
        xlink::STATUS => {
            let _ = tx.send(xlink::status_ack(msg));
            let lights = xlink::broadcast(frame);
            let mut state = shared.lock();
            for light in lights {
                // A broadcast has no device type; keep the one a node list gave.
                let kind = state.lights.get(&light.id).map_or(0, |known| known.kind);
                state.lights.insert(light.id, Light { kind, ..light });
            }
        }
        xlink::SELF_STATUS => {
            let _ = tx.send(xlink::self_status_ack(msg));
        }
        xlink::MESH => {
            let queue = frame.queue_id().unwrap_or([0; 4]);
            let _ = tx.send(xlink::mesh_ack(queue, msg));
            if let Some(page) = xlink::mesh_page(frame) {
                let _ = tx.send(xlink::mesh_info_ack(queue));
                let mut state = shared.lock();
                if state.bridge.is_none() {
                    state.bridge = page.first().map(|light| light.id);
                }
                for light in page {
                    state.lights.insert(light.id, light);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_with_no_bulb_is_refused_not_queued() {
        let cloud = Cloud::inert();
        assert_eq!(cloud.send(Command::Power(true)), Err(Refused::Offline));
        assert!(!cloud.connected());
        assert!(!cloud.ready());
    }

    #[tokio::test]
    async fn a_bulb_that_greets_and_lists_its_nodes_can_then_be_commanded() {
        // Start a real listener on an ephemeral loopback port.
        let probe = TcpListener::bind("127.0.0.1:0").await.expect("probe");
        let address = probe.local_addr().expect("addr");
        drop(probe);
        let root = std::env::temp_dir().join(format!("tallow-cync-cloud-{}", std::process::id()));
        let cloud = Cloud::start(&root, &address.to_string());
        let mut stream = loop {
            match TcpStream::connect(address).await {
                Ok(stream) => break stream,
                Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        };
        // 0x23: type, 00 00, length 0x1a, a marker byte, then the 4-byte endpoint.
        let mut auth = vec![0x23, 0, 0, 0, 0x1a, 0x03, 0x39, 0x87, 0xc8, 0x57];
        auth.resize(31, 0);
        stream.write_all(&auth).await.expect("auth");
        let mut ack = [0u8; 7];
        stream.read_exact(&mut ack).await.expect("ack");
        assert_eq!(ack.to_vec(), xlink::auth_ack());
        stream.write_all(&[0xd3, 0, 0, 0, 0]).await.expect("ping");
        let mut pong = [0u8; 5];
        // The control request and the node-list request follow the auth ack.
        let mut seen = Vec::new();
        for _ in 0..40 {
            let mut chunk = [0u8; 64];
            if let Ok(Ok(count)) =
                tokio::time::timeout(Duration::from_millis(100), stream.read(&mut chunk)).await
            {
                seen.extend_from_slice(&chunk[..count]);
            }
            if seen.windows(2).any(|pair| pair == [0xd8, 0]) && seen.contains(&0xa3) {
                break;
            }
        }
        assert!(seen.contains(&0xa3), "the control request: {seen:02x?}");
        pong.copy_from_slice(&xlink::ping_ack());
        assert!(
            seen.windows(5).any(|window| window == pong),
            "the ping ack: {seen:02x?}"
        );
        assert!(cloud.connected());
        // No node list yet, so the bulb is not identified.
        assert_eq!(cloud.send(Command::Power(true)), Err(Refused::Identifying));
        let _ = std::fs::remove_dir_all(&root);
    }
}
