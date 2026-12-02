//! `tallowd cync scan` and `tallowd cync provision`: take a factory-reset Cync bulb
//! over Bluetooth, join it to a mesh of ours, and hand it the isolated Wi-Fi network.
//!
//! The bulb has to be reset first (it then advertises `telink_mesh1`). This reads
//! the SSID and passphrase from `secrets/iot-ap/`, and keeps the mesh name and
//! password in `secrets/cync/mesh.toml` (mode 0600), so no secret is a command-line
//! argument. The byte layout is in `tallow_cync::provision` and has not been run
//! against this bulb: every step prints what it sent and what answered.

use std::collections::HashMap;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use bluer::gatt::remote::{Characteristic, CharacteristicWriteRequest};
use bluer::gatt::WriteOp;
use bluer::{Adapter, AdapterEvent, Address, Device, Session, Uuid};
use futures_util::StreamExt;
use tallow_cync::provision as proto;
use tallow_cync::xlink::hex;
use tallow_govee::ble::seed_adapter;

const MFG: u16 = 0x0211;
const SERVICE_PAIR: &str = "00010203-0405-0607-0809-0a0b0c0d1914";
const SERVICE_CONTROL: &str = "00010203-0405-0607-0809-0a0b0c0d1912";
const SERVICE_NOTIFY: &str = "00010203-0405-0607-0809-0a0b0c0d1911";
const CONNECT_FOR: Duration = Duration::from_secs(20);

pub fn command(args: &[String]) -> Result<i32> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("cannot start a runtime")?;
    match args.first().map(String::as_str) {
        Some("scan") => runtime.block_on(scan(&Options::parse(&args[1..])?)),
        Some("provision") => runtime.block_on(provision(&Options::parse(&args[1..])?)),
        _ => {
            eprintln!(
                "usage: tallowd cync scan [--adapter hciN] [--seconds 10] [--all]\n\
                 \x20      tallowd cync provision --address AA:BB:CC:DD:EE:FF --device-type N [--adapter hciN] [--root DIR]"
            );
            Ok(2)
        }
    }
}

#[derive(Default)]
struct Options {
    adapter: Option<String>,
    address: Option<String>,
    device_type: Option<u8>,
    seconds: u64,
    all: bool,
    root: Option<PathBuf>,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self> {
        let mut options = Self {
            seconds: 10,
            ..Self::default()
        };
        let mut iter = args.iter();
        while let Some(flag) = iter.next() {
            let mut value = |name: &str| {
                iter.next()
                    .cloned()
                    .ok_or_else(|| anyhow!("{name} needs a value"))
            };
            match flag.as_str() {
                "--adapter" => options.adapter = Some(value("--adapter")?),
                "--address" => options.address = Some(value("--address")?),
                "--device-type" => {
                    let text = value("--device-type")?;
                    let parsed = match text.strip_prefix("0x") {
                        Some(hex) => u8::from_str_radix(hex, 16),
                        None => text.parse(),
                    };
                    options.device_type = Some(parsed.context("--device-type is one byte")?);
                }
                "--seconds" => options.seconds = value("--seconds")?.parse()?,
                "--root" => options.root = Some(PathBuf::from(value("--root")?)),
                "--all" => options.all = true,
                other => bail!("unknown option {other}"),
            }
        }
        Ok(options)
    }

    fn adapter_name(&self) -> String {
        self.adapter.clone().unwrap_or_else(seed_adapter)
    }

    fn root(&self) -> PathBuf {
        self.root
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }
}

/// What one advertisement showed.
struct Seen {
    address: Address,
    name: Option<String>,
    rssi: Option<i16>,
    mfg: Option<Vec<u8>>,
}

async fn look(device: &Device) -> Seen {
    Seen {
        address: device.address(),
        name: device.name().await.ok().flatten(),
        rssi: device.rssi().await.ok().flatten(),
        mfg: device
            .manufacturer_data()
            .await
            .ok()
            .flatten()
            .and_then(|data: HashMap<u16, Vec<u8>>| data.get(&MFG).cloned()),
    }
}

async fn open(options: &Options) -> Result<(Session, Adapter)> {
    let session = Session::new().await.context("cannot reach BlueZ")?;
    let name = options.adapter_name();
    let adapter = session
        .adapter(&name)
        .with_context(|| format!("no adapter {name}"))?;
    adapter.set_powered(true).await.ok();
    println!("adapter {name}");
    Ok((session, adapter))
}

async fn scan(options: &Options) -> Result<i32> {
    let (_session, adapter) = open(options).await?;
    let mut events = adapter.discover_devices().await?;
    let until = tokio::time::sleep(Duration::from_secs(options.seconds));
    tokio::pin!(until);
    loop {
        tokio::select! {
            () = &mut until => break,
            event = events.next() => if event.is_none() { break },
        }
    }
    drop(events);
    let mut shown = 0;
    for address in adapter.device_addresses().await? {
        let device = adapter.device(address)?;
        let seen = look(&device).await;
        if seen.mfg.is_none() && !options.all {
            continue;
        }
        shown += 1;
        println!(
            "{}  rssi {:>4}  name {:<20}  mfg {}",
            seen.address,
            seen.rssi.map_or("?".to_owned(), |rssi| rssi.to_string()),
            seen.name.as_deref().unwrap_or("?"),
            seen.mfg.as_deref().map_or("-".to_owned(), hex),
        );
    }
    if shown == 0 {
        println!("nothing with Telink manufacturer data (company {MFG:#06x}) was heard");
    }
    Ok(0)
}

fn mesh_path(root: &Path) -> PathBuf {
    root.join("secrets/cync/mesh.toml")
}

/// The mesh we name the bulb. Written once, mode 0600, before the bulb is touched.
fn mesh(root: &Path) -> Result<(String, String)> {
    let path = mesh_path(root);
    if let Ok(text) = std::fs::read_to_string(&path) {
        let parsed: toml::Value = toml::from_str(&text).context("mesh.toml is not TOML")?;
        let name = parsed.get("name").and_then(|v| v.as_str());
        let password = parsed.get("password").and_then(|v| v.as_str());
        if let (Some(name), Some(password)) = (name, password) {
            println!("mesh {name} (from {})", path.display());
            return Ok((name.to_owned(), password.to_owned()));
        }
        bail!("{} needs a name and a password", path.display());
    }
    let mut bytes = [0u8; 12];
    std::fs::File::open("/dev/urandom")?.read_exact_bytes(&mut bytes)?;
    let name = format!("tallow{}", hex_compact(&bytes[..3]));
    let password = hex_compact(&bytes[3..]);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .with_context(|| {
            format!(
                "cannot create {}. Make the directory first: sudo install -d -o $USER -m 0700 {}",
                path.display(),
                path.parent()
                    .map_or(String::new(), |dir| dir.display().to_string())
            )
        })?;
    writeln!(file, "name = \"{name}\"\npassword = \"{password}\"")?;
    println!("mesh {name} (new, written to {})", path.display());
    Ok((name, password))
}

trait ReadExact {
    fn read_exact_bytes(&mut self, out: &mut [u8]) -> std::io::Result<()>;
}

impl ReadExact for std::fs::File {
    fn read_exact_bytes(&mut self, out: &mut [u8]) -> std::io::Result<()> {
        std::io::Read::read_exact(self, out)
    }
}

fn hex_compact(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn secret_line(root: &Path, file: &str) -> Result<String> {
    let path = root.join("secrets/iot-ap").join(file);
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("cannot read {}", path.display()))?;
    Ok(text.trim_end_matches(['\n', '\r']).to_owned())
}

async fn hear(adapter: &Adapter, address: Address, seconds: u64) -> Result<Seen> {
    let device = adapter.device(address)?;
    let mut events = adapter.discover_devices().await?;
    let deadline = tokio::time::sleep(Duration::from_secs(seconds));
    tokio::pin!(deadline);
    let mut heard = false;
    loop {
        tokio::select! {
            () = &mut deadline => break,
            event = events.next() => match event {
                Some(AdapterEvent::DeviceAdded(seen)) if seen == address => { heard = true; break; }
                Some(_) => {}
                None => break,
            },
        }
    }
    drop(events);
    if !heard && !adapter.device_addresses().await?.contains(&address) {
        bail!("{address} was not heard in {seconds} s. Is the bulb reset and within range of this adapter?");
    }
    Ok(look(&device).await)
}

struct Link {
    device: Device,
    pair: Characteristic,
    control: Characteristic,
    notify: Characteristic,
}

async fn connect(adapter: &Adapter, address: Address) -> Result<Link> {
    let device = adapter.device(address)?;
    tokio::time::timeout(CONNECT_FOR, device.connect())
        .await
        .map_err(|_| anyhow!("connect timed out"))?
        .context("connect failed")?;
    let (pair_id, control_id, notify_id) = (
        Uuid::parse_str(SERVICE_PAIR)?,
        Uuid::parse_str(SERVICE_CONTROL)?,
        Uuid::parse_str(SERVICE_NOTIFY)?,
    );
    let (mut pair, mut control, mut notify) = (None, None, None);
    for service in device.services().await? {
        for characteristic in service.characteristics().await? {
            let id = characteristic.uuid().await?;
            if id == pair_id {
                pair = Some(characteristic);
            } else if id == control_id {
                control = Some(characteristic);
            } else if id == notify_id {
                notify = Some(characteristic);
            }
        }
    }
    match (pair, control, notify) {
        (Some(pair), Some(control), Some(notify)) => Ok(Link {
            device,
            pair,
            control,
            notify,
        }),
        _ => {
            let _ = device.disconnect().await;
            bail!("the bulb does not offer the Telink mesh characteristics")
        }
    }
}

async fn write(characteristic: &Characteristic, bytes: &[u8], op_type: WriteOp) -> Result<()> {
    let request = CharacteristicWriteRequest {
        op_type,
        ..Default::default()
    };
    characteristic
        .write_ext(bytes, &request)
        .await
        .context("write failed")
}

fn random_nonce() -> Result<[u8; 8]> {
    let mut nonce = [0u8; 8];
    std::fs::File::open("/dev/urandom")?.read_exact_bytes(&mut nonce)?;
    Ok(nonce)
}

async fn provision(options: &Options) -> Result<i32> {
    let address: Address = options
        .address
        .as_deref()
        .ok_or_else(|| anyhow!("--address is required"))?
        .parse()
        .context("--address is not a MAC")?;
    let device_type = options
        .device_type
        .ok_or_else(|| anyhow!("--device-type is required: run `tallowd cync scan`, then read the bulb's manufacturer bytes against docs/devices/cync-bulb.md"))?;
    let root = options.root();
    let ssid = secret_line(&root, "ssid")?;
    let passphrase = secret_line(&root, "passphrase")?;
    let payload = proto::wifi_payload(&ssid, &passphrase, device_type).map_err(|e| anyhow!(e))?;
    let (name, password) = mesh(&root)?;

    let (_session, adapter) = open(options).await?;
    let seen = hear(&adapter, address, 20).await?;
    println!(
        "heard {} as {:?}, rssi {:?}, mfg {}",
        seen.address,
        seen.name,
        seen.rssi,
        seen.mfg.as_deref().map_or("-".to_owned(), hex)
    );

    // Step A: if it still carries the factory mesh, move it to ours.
    if seen.name.as_deref() == Some(proto::FACTORY_NAME) {
        println!("A. the bulb is on the factory mesh; joining it to {name}");
        let link = connect(&adapter, address).await?;
        let result = join(&link, &name, &password).await;
        // The bulb leaves this connection once it takes the new mesh.
        let _ = link.device.disconnect().await;
        result?;
        println!("   waiting for it to restart on the new mesh");
        tokio::time::sleep(Duration::from_secs(4)).await;
        let again = hear(&adapter, address, 20).await?;
        println!("   now advertising as {:?}", again.name);
    } else {
        println!(
            "A. skipped: it advertises {:?}, not {}. Trying our mesh next; if it refuses, reset the bulb.",
            seen.name,
            proto::FACTORY_NAME
        );
    }

    // Step B: pair with our mesh and hand over the Wi-Fi network.
    println!("B. pairing with {name} and sending the Wi-Fi network {ssid:?}");
    let link = connect(&adapter, address).await?;
    let outcome = send_wifi(&link, address, &name, &password, &payload).await;
    let _ = link.device.disconnect().await;
    outcome?;
    println!(
        "done. The bulb should now join {ssid:?} and dial the stand-in cloud.\n\
         Watch with: tools/cync_sandbox.sh status"
    );
    Ok(0)
}

async fn join(link: &Link, name: &str, password: &str) -> Result<()> {
    let first = proto::R_APP;
    let write_first =
        tallow_cync::pairing_request(proto::FACTORY_NAME, proto::FACTORY_PASSWORD, &first);
    println!("   > pair   {}", hex(&write_first));
    write(&link.pair, &write_first, WriteOp::Request).await?;
    let reply = link.pair.read().await.context("no pairing reply")?;
    println!("   < pair   {}", hex(&reply));
    if reply.len() < 9 {
        bail!("the pairing reply is {} bytes", reply.len());
    }
    if !proto::proof_ok(proto::FACTORY_NAME, proto::FACTORY_PASSWORD, &reply) {
        println!(
            "   note: the reply did not carry the factory proof; continuing as the vendor app does"
        );
    }
    let mut reply_nonce = [0u8; 8];
    reply_nonce.copy_from_slice(&reply[1..9]);
    let sk = tallow_cync::session_key(
        proto::FACTORY_NAME,
        proto::FACTORY_PASSWORD,
        &first,
        &reply_nonce,
    );
    for (opcode, value) in [
        (proto::SET_NAME, name.as_bytes()),
        (proto::SET_PASSWORD, password.as_bytes()),
        (proto::SET_LTK, &proto::DEFAULT_LTK[..]),
    ] {
        let packet = proto::credential_write(opcode, value, &sk);
        println!("   > cred {opcode} {}", hex(&packet));
        write(&link.pair, &packet, WriteOp::Request).await?;
    }
    match link.pair.read().await {
        Ok(confirm) => {
            println!("   < confirm {}", hex(&confirm));
            if confirm.first() != Some(&proto::CONFIRMED) {
                bail!(
                    "the bulb did not confirm the new mesh (first byte {:?}, wanted 7)",
                    confirm.first()
                );
            }
        }
        // A node that has taken the new mesh may drop the link before we can read.
        Err(error) => println!("   (no confirm read: {error}; checking by re-pairing)"),
    }
    Ok(())
}

async fn send_wifi(
    link: &Link,
    address: Address,
    name: &str,
    password: &str,
    payload: &[u8],
) -> Result<()> {
    let nonce = random_nonce()?;
    let request = tallow_cync::pairing_request(name, password, &nonce);
    write(&link.pair, &request, WriteOp::Request)
        .await
        .map_err(|e| {
            anyhow!("{e:#}: the bulb refused the mesh name. Reset it and run this again")
        })?;
    let reply = link.pair.read().await.context("no pairing reply")?;
    println!("   < pair   {}", hex(&reply));
    if reply.len() < 9 {
        bail!("the pairing reply is {} bytes", reply.len());
    }
    if !proto::proof_ok(name, password, &reply) {
        bail!(
            "the bulb is not on mesh {name}: the pairing proof failed. Reset it and run this again"
        );
    }
    let mut reply_nonce = [0u8; 8];
    reply_nonce.copy_from_slice(&reply[1..9]);
    let sk = tallow_cync::session_key(name, password, &nonce, &reply_nonce);
    let mac = tallow_cync::mac_le(&address.to_string()).ok_or_else(|| anyhow!("bad MAC"))?;
    let mut notes = Box::pin(link.notify.notify().await.context("cannot subscribe")?);

    let counter = u16::from_le_bytes([nonce[0], nonce[1]]).max(1);
    for mut packet in proto::wifi_packets(counter, payload) {
        tallow_cync::seal(&sk, &mac, &mut packet);
        println!("   > wifi   {}", hex(&packet));
        write(&link.control, &packet, WriteOp::Command).await?;
        tokio::time::sleep(Duration::from_millis(320)).await;
    }
    // Anything the bulb says back is worth reading: there is no ack for this command.
    let listen = tokio::time::sleep(Duration::from_secs(8));
    tokio::pin!(listen);
    loop {
        tokio::select! {
            () = &mut listen => break,
            note = notes.next() => match note {
                Some(mut bytes) => {
                    tallow_cync::open(&sk, &mac, &mut bytes);
                    println!("   < note   {}", hex(&bytes));
                }
                None => break,
            },
        }
    }
    Ok(())
}
