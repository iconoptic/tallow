//! The Cync bulb on the access-point stick.
//!
//! The stick is the same radio as the isolated network. A call connects only when
//! `secrets/iot-ble/accept_macs` lists the bulb. The house LAN never gets a route
//! to it; this page is the path. A preview does not build one, so a preview never
//! reads that file.

use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
#[cfg(test)]
use std::sync::Mutex;
use std::time::Duration;

use bluer::gatt::remote::{Characteristic, CharacteristicWriteRequest};
use bluer::gatt::WriteOp;
use bluer::{Adapter, AdapterEvent, Address, Device, DeviceEvent, DeviceProperty, Session, Uuid};
use futures_util::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tallow_cync::xlink::{self, Command};
use tallow_cync::{self, Report};

use super::cync_cloud::{self, Cloud, Refused};
use tokio::sync::Mutex as AsyncMutex;

use tallow_govee::ble::seed_adapter;

/// The bulb found on 2026-12-01. GE Lighting OUI, Telink mesh advertisement.
pub const BULB: &str = "78:6d:eb:1f:f0:3e";

const PAIR_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d1914";
const CONTROL_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d1912";
const NOTIFY_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d1911";
const HEAR_FOR: Duration = Duration::from_secs(6);
const CONNECT_FOR: Duration = Duration::from_secs(15);
const ANSWER_FOR: Duration = Duration::from_secs(2);

type Notes = Pin<Box<dyn Stream<Item = Vec<u8>> + Send>>;
type Events = Pin<Box<dyn Stream<Item = DeviceEvent> + Send>>;

pub struct Cync {
    inner: Inner,
}

enum Inner {
    Live(Box<Live>),
    #[cfg(test)]
    Fake(Mutex<Fake>),
}

struct Live {
    root: PathBuf,
    link: AsyncMutex<Option<Radio>>,
    /// The bulb's Wi-Fi side, when it has joined the isolated network.
    cloud: Cloud,
}

#[cfg(test)]
struct Fake {
    allowed: bool,
    power: Option<bool>,
    brightness: Option<u8>,
    temperature: Option<u8>,
}

struct Radio {
    adapter: String,
    mesh_from_file: bool,
    /// Kept for the life of the link. The device handles stop working without it.
    session: Session,
    device: Device,
    control: Characteristic,
    notes: Notes,
    events: Events,
    sk: [u8; 16],
    mac: [u8; 6],
    counter: u16,
    power: Option<bool>,
    brightness: Option<u8>,
    temperature: Option<u8>,
}

struct Mesh {
    name: String,
    password: String,
    from_file: bool,
}

/// Why a call did not change the bulb.
pub enum Fail {
    /// The MAC is not on the seed's allow list.
    Denied(String),
    /// The radio, the link, or the mesh password failed.
    Down(String),
}

/// One thing the page can ask for.
pub enum Order {
    Status,
    Power(bool),
    Brightness(u8),
    Temperature(u8),
    Rgb(u8, u8, u8),
    /// A run mode by name (`xlink::EFFECTS`), already resolved to its three codes.
    Effect(u8, u8, u8),
}

impl Fail {
    pub fn status(&self) -> u16 {
        match self {
            Fail::Denied(_) => 403,
            Fail::Down(_) => 502,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Fail::Denied(detail) | Fail::Down(detail) => detail,
        }
    }
}

impl Cync {
    /// The real bulb, on the seed adapter, allowed only from this checkout's list.
    pub fn standard(root: &Path) -> Self {
        Self {
            inner: Inner::Live(Box::new(Live {
                root: root.to_path_buf(),
                link: AsyncMutex::new(None),
                cloud: Cloud::start(root, cync_cloud::LISTEN),
            })),
        }
    }

    /// A bulb the tests drive. `allowed` is the isolated-network check.
    #[cfg(test)]
    pub fn fake(allowed: bool) -> Self {
        Self {
            inner: Inner::Fake(Mutex::new(Fake {
                allowed,
                power: None,
                brightness: None,
                temperature: None,
            })),
        }
    }

    /// What the Wi-Fi side is doing: connected or not, the nodes it lists, recent frames.
    pub fn lan(&self) -> Value {
        match &self.inner {
            #[cfg(test)]
            Inner::Fake(_) => Cloud::inert().view(),
            Inner::Live(live) => live.cloud.view(),
        }
    }

    pub async fn call(&self, order: Order) -> Result<Value, Fail> {
        match &self.inner {
            #[cfg(test)]
            Inner::Fake(fake) => {
                let mut fake = fake.lock().expect("cync test state");
                if !fake.allowed {
                    return Err(denied());
                }
                match order {
                    Order::Status => {}
                    Order::Power(on) => fake.power = Some(on),
                    Order::Brightness(level) => fake.brightness = Some(level),
                    Order::Temperature(level) => fake.temperature = Some(level),
                    Order::Rgb(..) | Order::Effect(..) => {}
                }
                Ok(state(
                    "hci0",
                    false,
                    fake.power,
                    fake.brightness,
                    fake.temperature,
                ))
            }
            Inner::Live(live) => live.call(order).await,
        }
    }
}

impl Live {
    async fn call(&self, order: Order) -> Result<Value, Fail> {
        if self.cloud.connected() {
            return self.over_lan(order).await;
        }
        let mut value = self.over_ble(order).await?;
        value["lan"] = self.cloud.view();
        Ok(value)
    }

    /// The Wi-Fi path: the bulb dialled us, so a command is one frame down that socket.
    async fn over_lan(&self, order: Order) -> Result<Value, Fail> {
        // A bulb that has just connected needs a few seconds to list its nodes.
        for _ in 0..30 {
            if self.cloud.ready() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let command = match order {
            Order::Status => {
                self.cloud.refresh();
                None
            }
            Order::Power(on) => Some(Command::Power(on)),
            Order::Brightness(level) => Some(Command::Brightness(level)),
            Order::Temperature(level) => Some(Command::White(level)),
            Order::Rgb(red, green, blue) => Some(Command::Rgb(red, green, blue)),
            Order::Effect(mode, index, nonce) => Some(Command::Effect(mode, index, nonce)),
        };
        if let Some(command) = command {
            self.cloud.send(command).map_err(|refused| match refused {
                Refused::Offline => Fail::Down("the bulb dropped its Wi-Fi link".to_owned()),
                Refused::Identifying => Fail::Down(
                    "the bulb is connected and has not listed its mesh nodes yet".to_owned(),
                ),
            })?;
        }
        let lan = self.cloud.view();
        let own = lan["lights"]
            .as_array()
            .and_then(|lights| lights.iter().find(|light| light["id"] == lan["bridge"]));
        Ok(json!({
            "ok": true,
            "transport": "lan",
            "address": BULB,
            "power": own.map(|light| light["power"].clone()),
            "brightness": own.map(|light| light["brightness"].clone()),
            "temperature": own.map(|light| light["temperature"].clone()),
            "rgb": own.map(|light| light["rgb"].clone()),
            "lan": lan,
        }))
    }

    async fn over_ble(&self, order: Order) -> Result<Value, Fail> {
        if !allow_file_has_bulb(&self.root.join("secrets/iot-ble/accept_macs")) {
            let mut guard = self.link.lock().await;
            if let Some(radio) = guard.take() {
                radio.shutdown().await;
            }
            return Err(denied());
        }
        let mut guard = self.link.lock().await;
        if guard.is_none() {
            *guard = Some(Radio::open(&self.root).await?);
        }
        let radio = guard.as_mut().expect("the link was just opened");
        match radio.apply(order).await {
            Ok(value) => Ok(value),
            Err(error) => {
                if let Some(radio) = guard.take() {
                    radio.shutdown().await;
                }
                Err(error)
            }
        }
    }
}

impl Radio {
    async fn open(root: &Path) -> Result<Self, Fail> {
        let mesh = mesh_from(root)?;
        let mac = tallow_cync::mac_le(BULB)
            .ok_or_else(|| Fail::Down("the bulb MAC is not a MAC".to_owned()))?;
        let address: Address = BULB
            .parse()
            .map_err(|_| Fail::Down("the bulb MAC is not a MAC".to_owned()))?;
        let adapter_name = seed_adapter();
        let session = Session::new().await.map_err(down)?;
        let adapter = session.adapter(&adapter_name).map_err(down)?;
        hear(&adapter, address).await?;
        let device = adapter.device(address).map_err(down)?;
        tokio::time::timeout(CONNECT_FOR, device.connect())
            .await
            .map_err(|_| Fail::Down("connect timed out".to_owned()))?
            .map_err(down)?;
        let (pairing, control, notify) = match characteristics(&device).await {
            Ok(found) => found,
            Err(error) => {
                let _ = device.disconnect().await;
                return Err(error);
            }
        };
        let sk = match pair(&pairing, &mesh).await {
            Ok(sk) => sk,
            Err(error) => {
                let _ = device.disconnect().await;
                return Err(error);
            }
        };
        let notes = match notify.notify().await {
            Ok(notes) => Box::pin(notes),
            Err(error) => {
                let _ = device.disconnect().await;
                return Err(down(error));
            }
        };
        let events = match device.events().await {
            Ok(events) => Box::pin(events),
            Err(error) => {
                let _ = device.disconnect().await;
                return Err(down(error));
            }
        };
        Ok(Self {
            adapter: adapter_name,
            mesh_from_file: mesh.from_file,
            session,
            device,
            control,
            notes,
            events,
            sk,
            mac,
            counter: counter(),
            power: None,
            brightness: None,
            temperature: None,
        })
    }

    async fn apply(&mut self, order: Order) -> Result<Value, Fail> {
        match order {
            Order::Status => self.query().await?,
            Order::Power(on) => {
                self.send(tallow_cync::POWER, &[u8::from(on)]).await?;
                self.power = Some(on);
            }
            Order::Brightness(level) => {
                self.send(tallow_cync::BRIGHTNESS, &[level]).await?;
                self.brightness = Some(level);
            }
            Order::Temperature(level) => {
                self.send(tallow_cync::WHITE, &[0x05, level]).await?;
                self.temperature = Some(level);
            }
            Order::Rgb(red, green, blue) => {
                let (op, data) = Command::Rgb(red, green, blue).mesh();
                self.send(op, &data).await?;
            }
            Order::Effect(mode, index, nonce) => {
                let (op, data) = Command::Effect(mode, index, nonce).mesh();
                self.send(op, &data).await?;
            }
        }
        Ok(self.view())
    }

    async fn query(&mut self) -> Result<(), Fail> {
        self.send(tallow_cync::STATUS, &[]).await?;
        let mut frame = self.next_note().await?;
        tallow_cync::open(&self.sk, &self.mac, &mut frame);
        if let Some(report) = tallow_cync::reports(&frame).into_iter().next() {
            remember(self, report);
        }
        Ok(())
    }

    async fn send(&mut self, opcode: u8, data: &[u8]) -> Result<(), Fail> {
        let mut packet = tallow_cync::plain_packet(self.counter, 0, opcode, data);
        tallow_cync::seal(&self.sk, &self.mac, &mut packet);
        self.counter = self.counter.wrapping_add(1).max(1);
        let request = CharacteristicWriteRequest {
            op_type: WriteOp::Command,
            ..Default::default()
        };
        self.control
            .write_ext(&packet, &request)
            .await
            .map_err(down)?;
        Ok(())
    }

    async fn next_note(&mut self) -> Result<Vec<u8>, Fail> {
        let notes = &mut self.notes;
        let events = &mut self.events;
        let wait = tokio::time::timeout(ANSWER_FOR, async {
            loop {
                tokio::select! {
                    frame = notes.next() => return frame,
                    event = events.next() => match event {
                        None | Some(DeviceEvent::PropertyChanged(DeviceProperty::Connected(false))) => {
                            return None;
                        }
                        Some(_) => {}
                    },
                }
            }
        })
        .await;
        match wait {
            Ok(Some(frame)) => Ok(frame),
            _ => Err(Fail::Down("the bulb did not answer".to_owned())),
        }
    }

    fn view(&self) -> Value {
        state(
            &self.adapter,
            self.mesh_from_file,
            self.power,
            self.brightness,
            self.temperature,
        )
    }

    async fn shutdown(self) {
        let _ = self.device.disconnect().await;
        drop(self.session);
    }
}

fn remember(radio: &mut Radio, report: Report) {
    radio.brightness = Some(report.brightness);
    if let Some(white) = report.white {
        radio.temperature = Some(white);
    }
    if report.brightness > 0 {
        radio.power = Some(true);
    }
}

async fn hear(adapter: &Adapter, address: Address) -> Result<(), Fail> {
    let known = adapter.device_addresses().await.map_err(down)?;
    if known.contains(&address) {
        return Ok(());
    }
    let mut found = adapter.discover_devices().await.map_err(down)?;
    let heard = tokio::time::timeout(HEAR_FOR, async {
        while let Some(event) = found.next().await {
            if let AdapterEvent::DeviceAdded(seen) = event {
                if seen == address {
                    return true;
                }
            }
        }
        false
    })
    .await
    .unwrap_or(false);
    drop(found);
    if heard {
        Ok(())
    } else {
        Err(Fail::Down(format!(
            "the access-point stick has not heard {BULB}"
        )))
    }
}

async fn characteristics(
    device: &Device,
) -> Result<(Characteristic, Characteristic, Characteristic), Fail> {
    let pair_uuid = parse_uuid(PAIR_UUID)?;
    let control_uuid = parse_uuid(CONTROL_UUID)?;
    let notify_uuid = parse_uuid(NOTIFY_UUID)?;
    let mut pairing = None;
    let mut control = None;
    let mut notify = None;
    for service in device.services().await.map_err(down)? {
        for characteristic in service.characteristics().await.map_err(down)? {
            let uuid = characteristic.uuid().await.map_err(down)?;
            if uuid == pair_uuid {
                pairing = Some(characteristic);
            } else if uuid == control_uuid {
                control = Some(characteristic);
            } else if uuid == notify_uuid {
                notify = Some(characteristic);
            }
        }
    }
    match (pairing, control, notify) {
        (Some(pairing), Some(control), Some(notify)) => Ok((pairing, control, notify)),
        _ => Err(Fail::Down(
            "the bulb does not offer the Telink mesh characteristics".to_owned(),
        )),
    }
}

async fn pair(pairing: &Characteristic, mesh: &Mesh) -> Result<[u8; 16], Fail> {
    let nonce = nonce()?;
    let packet = tallow_cync::pairing_request(&mesh.name, &mesh.password, &nonce);
    let request = CharacteristicWriteRequest {
        op_type: WriteOp::Request,
        ..Default::default()
    };
    pairing
        .write_ext(&packet, &request)
        .await
        .map_err(|_| refused(mesh))?;
    let reply = pairing.read().await.map_err(|_| refused(mesh))?;
    let Some(body) = reply.get(1..9) else {
        return Err(refused(mesh));
    };
    let mut reply_nonce = [0u8; 8];
    reply_nonce.copy_from_slice(body);
    Ok(tallow_cync::session_key(
        &mesh.name,
        &mesh.password,
        &nonce,
        &reply_nonce,
    ))
}

fn refused(mesh: &Mesh) -> Fail {
    let detail = if mesh.from_file {
        "the bulb refused the mesh name in secrets/cync/mesh.toml".to_owned()
    } else {
        "the bulb refused the factory mesh name. Put its mesh name and password in secrets/cync/mesh.toml".to_owned()
    };
    Fail::Down(detail)
}

fn mesh_from(root: &Path) -> Result<Mesh, Fail> {
    let path = root.join("secrets/cync/mesh.toml");
    let mut file = match std::fs::File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Mesh {
                name: "telink_mesh1".to_owned(),
                password: "123".to_owned(),
                from_file: false,
            });
        }
        Err(error) => {
            return Err(Fail::Down(format!(
                "cannot read {}: {error}",
                path.display()
            )))
        }
    };
    let mode = file
        .metadata()
        .map_err(|error| Fail::Down(format!("cannot stat {}: {error}", path.display())))?
        .permissions()
        .mode()
        & 0o777;
    if mode != 0o600 {
        return Err(Fail::Down(format!(
            "{} is mode {mode:o}; it must be 600",
            path.display()
        )));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)
        .map_err(|error| Fail::Down(format!("cannot read {}: {error}", path.display())))?;
    let parsed: MeshFile = toml::from_str(&text).map_err(|_| {
        Fail::Down(format!(
            "{} is not a mesh name and password",
            path.display()
        ))
    })?;
    if parsed.name.is_empty() || parsed.password.is_empty() {
        return Err(Fail::Down(format!(
            "{} needs a name and a password",
            path.display()
        )));
    }
    Ok(Mesh {
        name: parsed.name,
        password: parsed.password,
        from_file: true,
    })
}

#[derive(Deserialize)]
struct MeshFile {
    name: String,
    password: String,
}

/// True when the allow file lists the bulb. A missing or unreadable file does not.
pub fn allow_file_has_bulb(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    allow_text_has_bulb(&text)
}

pub fn allow_text_has_bulb(text: &str) -> bool {
    text.lines()
        .any(|line| line.trim().eq_ignore_ascii_case(BULB))
}

/// The POST body. Exactly one of power, brightness, temperature, rgb, or effect.
pub fn order(body: &Map<String, Value>) -> Result<Order, String> {
    const ONE_OF: &str = "send one of power, brightness, temperature, rgb, effect";
    if body.len() != 1 {
        return Err(ONE_OF.to_owned());
    }
    if let Some(rgb) = body.get("rgb") {
        return colour(rgb);
    }
    if let Some(effect) = body.get("effect") {
        let name = effect
            .as_str()
            .ok_or_else(|| "effect is a name".to_owned())?;
        return match xlink::effect(name) {
            Some(Command::Effect(mode, index, nonce)) => Ok(Order::Effect(mode, index, nonce)),
            _ => Err(format!("no effect called {name}")),
        };
    }
    if let Some(power) = body.get("power") {
        return power
            .as_bool()
            .map(Order::Power)
            .ok_or_else(|| "power is true or false".to_owned());
    }
    if let Some(brightness) = body.get("brightness") {
        return level(brightness, "brightness").map(Order::Brightness);
    }
    if let Some(temperature) = body.get("temperature") {
        return level(temperature, "temperature").map(Order::Temperature);
    }
    Err(ONE_OF.to_owned())
}

/// `[r, g, b]` with each 0-255, or `"#rrggbb"`.
fn colour(value: &Value) -> Result<Order, String> {
    const BAD: &str = "rgb is [r, g, b] from 0 to 255, or \"#rrggbb\"";
    if let Some(text) = value.as_str() {
        let hex = text.strip_prefix('#').unwrap_or(text);
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(BAD.to_owned());
        }
        let part =
            |from: usize| u8::from_str_radix(&hex[from..from + 2], 16).map_err(|_| BAD.to_owned());
        return Ok(Order::Rgb(part(0)?, part(2)?, part(4)?));
    }
    let channels = value.as_array().ok_or_else(|| BAD.to_owned())?;
    if channels.len() != 3 {
        return Err(BAD.to_owned());
    }
    let mut out = [0u8; 3];
    for (slot, channel) in out.iter_mut().zip(channels) {
        *slot = channel
            .as_u64()
            .filter(|value| *value <= 255)
            .ok_or_else(|| BAD.to_owned())? as u8;
    }
    Ok(Order::Rgb(out[0], out[1], out[2]))
}

fn level(value: &Value, name: &str) -> Result<u8, String> {
    match value.as_u64() {
        Some(level) if level <= 100 => Ok(level as u8),
        _ => Err(format!("{name} is 0-100")),
    }
}

fn state(
    adapter: &str,
    mesh_from_file: bool,
    power: Option<bool>,
    brightness: Option<u8>,
    temperature: Option<u8>,
) -> Value {
    json!({
        "ok": true,
        "transport": "ble",
        "address": BULB,
        "allowed": true,
        "adapter": adapter,
        "mesh": if mesh_from_file { "file" } else { "factory" },
        "power": power,
        "brightness": brightness,
        "temperature": temperature,
    })
}

fn denied() -> Fail {
    Fail::Denied(format!(
        "{BULB} is not on the isolated Bluetooth allow list"
    ))
}

fn down(error: impl ToString) -> Fail {
    Fail::Down(error.to_string())
}

fn parse_uuid(text: &str) -> Result<Uuid, Fail> {
    Uuid::parse_str(text).map_err(|error| Fail::Down(error.to_string()))
}

fn nonce() -> Result<[u8; 8], Fail> {
    let mut bytes = [0u8; 8];
    read_urandom(&mut bytes)?;
    Ok(bytes)
}

fn counter() -> u16 {
    let mut bytes = [0u8; 2];
    if read_urandom(&mut bytes).is_err() {
        return 1;
    }
    u16::from_le_bytes(bytes).max(1)
}

fn read_urandom(bytes: &mut [u8]) -> Result<(), Fail> {
    let mut file = std::fs::File::open("/dev/urandom")
        .map_err(|error| Fail::Down(format!("cannot read randomness: {error}")))?;
    file.read_exact(bytes)
        .map_err(|error| Fail::Down(format!("cannot read randomness: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allow_file_matches_the_bulb_and_nothing_else() {
        assert!(allow_text_has_bulb("78:6D:EB:1F:F0:3E\n"));
        assert!(allow_text_has_bulb(
            "aa:bb:cc:dd:ee:ff\n78:6d:eb:1f:f0:3e\n"
        ));
        assert!(!allow_text_has_bulb(""));
        assert!(!allow_text_has_bulb("78:6d:eb:1f:f0:3f\n"));
    }

    #[test]
    fn an_order_is_one_control() {
        let power = order(&json_map(json!({"power": true}))).expect("power");
        assert!(matches!(power, Order::Power(true)));
        let brightness = order(&json_map(json!({"brightness": 40}))).expect("brightness");
        assert!(matches!(brightness, Order::Brightness(40)));
        assert!(order(&json_map(json!({"brightness": 101}))).is_err());
        assert!(order(&json_map(json!({"power": true, "brightness": 1}))).is_err());
        assert!(order(&json_map(json!({"input": 1}))).is_err());
    }

    #[test]
    fn a_colour_is_three_channels_or_a_hex_string() {
        assert!(matches!(
            order(&json_map(json!({"rgb": [255, 0, 16]}))),
            Ok(Order::Rgb(255, 0, 16))
        ));
        assert!(matches!(
            order(&json_map(json!({"rgb": "#0a141e"}))),
            Ok(Order::Rgb(10, 20, 30))
        ));
        assert!(order(&json_map(json!({"rgb": [256, 0, 0]}))).is_err());
        assert!(order(&json_map(json!({"rgb": [1, 2]}))).is_err());
        assert!(order(&json_map(json!({"rgb": "#12345"}))).is_err());
        assert!(order(&json_map(json!({"rgb": "#12345g"}))).is_err());
    }

    #[test]
    fn an_effect_is_found_by_name_and_an_unknown_one_is_refused() {
        assert!(matches!(
            order(&json_map(json!({"effect": "Fireworks"}))),
            Ok(Order::Effect(1, 3, 0xda))
        ));
        assert!(order(&json_map(json!({"effect": "disco_inferno"}))).is_err());
        assert!(order(&json_map(json!({"effect": 4}))).is_err());
    }

    fn json_map(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => panic!("object"),
        }
    }
}
