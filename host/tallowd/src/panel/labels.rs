//! The Brother PT-D600 on this host's USB.
//!
//! The printer never joins `tallow-iot`. This page is the path from the house
//! LAN. A preview does not open the device. One call at a time holds the
//! interface: the kernel printer driver is detached for the transfer and
//! attached again when the call ends.

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;

use nusb::descriptors::TransferType;
use nusb::transfer::{Bulk, Direction, In, Out};
use nusb::MaybeFuture;
use serde_json::{json, Map, Value};
use tallow_ptouch::{self, Error as CodecError, Status};

/// Brother PT-D600, the unit plugged in on 2026-12-01.
pub const VENDOR: u16 = 0x04f9;
pub const PRODUCT: u16 = 0x2074;

const STATUS_WAIT: Duration = Duration::from_secs(3);
const PRINT_WAIT: Duration = Duration::from_secs(60);

pub struct Labels {
    inner: Inner,
}

enum Inner {
    Live(Arc<std::sync::Mutex<()>>),
    #[cfg(test)]
    Fake(std::sync::Mutex<Fake>),
}

#[cfg(test)]
struct Fake {
    status: [u8; 32],
    jobs: Vec<Vec<u8>>,
}

/// What the page asked for.
pub enum Order {
    Status,
    Print {
        text: Option<String>,
        png: Option<Vec<u8>>,
        high_resolution: bool,
        copies: u8,
    },
}

/// Why a call did not print.
pub enum Fail {
    /// The cassette or the printer refused the job. Nothing was sent to the head.
    Refused(String),
    /// The device, the USB link, or the transfer failed.
    Down(String),
    /// The request itself is not a label.
    Bad(String),
}

impl Fail {
    pub fn status(&self) -> u16 {
        match self {
            Fail::Refused(_) => 409,
            Fail::Down(_) => 502,
            Fail::Bad(_) => 400,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Fail::Refused(detail) | Fail::Down(detail) | Fail::Bad(detail) => detail,
        }
    }
}

impl Labels {
    /// The printer on the USB bus, if it is plugged in when a call runs.
    pub fn standard() -> Self {
        Self {
            inner: Inner::Live(Arc::new(std::sync::Mutex::new(()))),
        }
    }

    /// A printer the tests drive. `status` is the 32-byte packet it reports.
    #[cfg(test)]
    pub fn fake(status: [u8; 32]) -> Self {
        Self {
            inner: Inner::Fake(std::sync::Mutex::new(Fake {
                status,
                jobs: Vec::new(),
            })),
        }
    }

    /// Jobs the fake printer accepted. Empty when the status refused the print.
    #[cfg(test)]
    pub fn jobs(&self) -> Vec<Vec<u8>> {
        match &self.inner {
            Inner::Fake(fake) => fake.lock().expect("label test state").jobs.clone(),
            Inner::Live(_) => Vec::new(),
        }
    }

    pub async fn call(&self, order: Order) -> Result<Value, Fail> {
        match &self.inner {
            #[cfg(test)]
            Inner::Fake(fake) => {
                let mut fake = fake.lock().expect("label test state");
                let status =
                    Status::parse(&fake.status).map_err(|error| Fail::Down(error.to_string()))?;
                match order {
                    Order::Status => Ok(status_value(&status)),
                    Order::Print {
                        text,
                        png,
                        high_resolution,
                        copies,
                    } => {
                        let bytes =
                            one_job(&status, text.as_deref(), png.as_deref(), high_resolution)?;
                        for _ in 0..copies {
                            fake.jobs.push(bytes.clone());
                        }
                        let mut value = status_value(&status);
                        value["copies"] = json!(copies);
                        Ok(value)
                    }
                }
            }
            Inner::Live(lock) => {
                let lock = Arc::clone(lock);
                tokio::task::spawn_blocking(move || {
                    let _guard = lock.lock().unwrap_or_else(|poison| poison.into_inner());
                    usb_call(order)
                })
                .await
                .map_err(|_| Fail::Down("the printer task stopped".to_owned()))?
            }
        }
    }
}

/// The POST body. Text or a base64 PNG, not both. Copies default to 1.
pub fn order(body: &Map<String, Value>) -> Result<Order, String> {
    let text = match body.get("text") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .ok_or_else(|| "text is a string".to_owned())?
                .to_owned(),
        ),
    };
    let png = match body.get("png") {
        None => None,
        Some(value) => Some(decode_base64(
            value.as_str().ok_or_else(|| "png is base64".to_owned())?,
        )?),
    };
    match (text, png) {
        (None, None) => Err("send text or a png".to_owned()),
        (Some(_), Some(_)) => Err("send text or a png, not both".to_owned()),
        (text, png) => {
            let high_resolution = match body.get("high_resolution") {
                None => false,
                Some(value) => value
                    .as_bool()
                    .ok_or_else(|| "high_resolution is true or false".to_owned())?,
            };
            let copies = match body.get("copies") {
                None => 1,
                Some(value) => match value.as_u64() {
                    Some(copies) if (1..=5).contains(&copies) => copies as u8,
                    _ => return Err("copies is 1-5".to_owned()),
                },
            };
            Ok(Order::Print {
                text,
                png,
                high_resolution,
                copies,
            })
        }
    }
}

fn one_job(
    status: &Status,
    text: Option<&str>,
    png: Option<&[u8]>,
    high_resolution: bool,
) -> Result<Vec<u8>, Fail> {
    let lines = if let Some(text) = text {
        tallow_ptouch::text_lines(text, status.media_width_mm)
    } else if let Some(png) = png {
        let image =
            image::load_from_memory(png).map_err(|_| Fail::Bad("that is not a png".to_owned()))?;
        let width = image.width() as usize;
        let height = image.height() as usize;
        if width.saturating_mul(height) > 2_000_000 {
            return Err(Fail::Bad("that image is too large".to_owned()));
        }
        let gray = image.into_luma8();
        tallow_ptouch::image_lines(gray.as_raw(), width, height, status.media_width_mm)
    } else {
        return Err(Fail::Bad("send text or a png".to_owned()));
    };
    let lines = lines.map_err(codec_fail)?;
    tallow_ptouch::job(status, &lines, high_resolution).map_err(codec_fail)
}

fn codec_fail(error: CodecError) -> Fail {
    match error {
        CodecError::Printer { .. } | CodecError::NoTape | CodecError::UnknownTape(_) => {
            Fail::Refused(error.to_string())
        }
        other => Fail::Bad(other.to_string()),
    }
}

fn status_value(status: &Status) -> Value {
    json!({
        "media_width_mm": status.media_width_mm,
        "media_type": status.media_type_name(),
        "media_type_code": status.media_type,
        "error": status.error,
        "error_name": status.error_name(),
        "status_type": status.status_type,
    })
}

fn usb_call(order: Order) -> Result<Value, Fail> {
    let info = nusb::list_devices()
        .wait()
        .map_err(|error| Fail::Down(format!("cannot list usb devices: {error}")))?
        .find(|device| device.vendor_id() == VENDOR && device.product_id() == PRODUCT)
        .ok_or_else(|| Fail::Down("the label printer is not plugged in".to_owned()))?;
    let device = info
        .open()
        .wait()
        .map_err(|error| Fail::Down(format!("cannot open the label printer: {error}")))?;
    let interface = device
        .detach_and_claim_interface(0)
        .wait()
        .map_err(|error| Fail::Down(format!("cannot claim the label printer: {error}")))?;
    let result = session(&interface, order);
    drop(interface);
    let _ = device.attach_kernel_driver(0);
    result
}

fn session(interface: &nusb::Interface, order: Order) -> Result<Value, Fail> {
    let (out_addr, in_addr) = bulk_endpoints(interface)?;
    let mut writer = interface
        .endpoint::<Bulk, Out>(out_addr)
        .map_err(|error| Fail::Down(format!("cannot open the printer output: {error}")))?
        .writer(4096)
        .with_write_timeout(PRINT_WAIT);
    let mut reader = interface
        .endpoint::<Bulk, In>(in_addr)
        .map_err(|error| Fail::Down(format!("cannot open the printer input: {error}")))?
        .reader(64)
        .with_read_timeout(STATUS_WAIT);
    writer
        .write_all(&tallow_ptouch::status_request())
        .and_then(|()| writer.flush())
        .map_err(|error| Fail::Down(format!("cannot ask the printer for status: {error}")))?;
    let mut packet = [0u8; 32];
    reader
        .read_exact(&mut packet)
        .map_err(|error| Fail::Down(format!("the printer sent no status: {error}")))?;
    let status = Status::parse(&packet).map_err(|error| Fail::Down(error.to_string()))?;
    match order {
        Order::Status => Ok(status_value(&status)),
        Order::Print {
            text,
            png,
            high_resolution,
            copies,
        } => {
            let bytes = one_job(&status, text.as_deref(), png.as_deref(), high_resolution)?;
            for _ in 0..copies {
                writer
                    .write_all(&bytes)
                    .and_then(|()| writer.flush())
                    .map_err(|error| Fail::Down(format!("the print stopped: {error}")))?;
            }
            let mut value = status_value(&status);
            value["copies"] = json!(copies);
            Ok(value)
        }
    }
}

fn bulk_endpoints(interface: &nusb::Interface) -> Result<(u8, u8), Fail> {
    let Some(descriptor) = interface.descriptor() else {
        return Ok((0x02, 0x81));
    };
    let mut out_addr = None;
    let mut in_addr = None;
    for endpoint in descriptor.endpoints() {
        if endpoint.transfer_type() != TransferType::Bulk {
            continue;
        }
        match endpoint.direction() {
            Direction::Out => out_addr = Some(endpoint.address()),
            Direction::In => in_addr = Some(endpoint.address()),
        }
    }
    match (out_addr, in_addr) {
        (Some(out_addr), Some(in_addr)) => Ok((out_addr, in_addr)),
        _ => Err(Fail::Down(
            "the label printer has no bulk endpoints".to_owned(),
        )),
    }
}

fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
    fn value(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for byte in text.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if byte == b'=' {
            break;
        }
        let value = value(byte).ok_or_else(|| "png is not base64".to_owned())?;
        acc = (acc << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if out.len() > 1_500_000 {
        return Err("png is too large".to_owned());
    }
    Ok(out)
}
