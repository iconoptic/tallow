//! Bakes the Wi-Fi credentials and the bearer token.
//!
//! They come from `firmware/desk/secrets.yaml`, mounted at `/run/secrets.yaml`.
//! A missing file, an empty value, any SSID but `tallow-iot`, or a token that
//! is not 32 hex characters stops the build. The messages name the file and
//! the keys. They do not include the values. This build reads no mesh key and
//! no `ota.pub`.

use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

const FILE_NOTE: &str = "firmware/desk/secrets.yaml is missing or unreadable";
const SSID_MISSING: &str = "firmware/desk/secrets.yaml wifi_ssid is missing or empty";
const SSID_WRONG: &str = "firmware/desk/secrets.yaml wifi_ssid must be tallow-iot";
const PASSWORD_MISSING: &str = "firmware/desk/secrets.yaml wifi_password is missing or empty";
const PASSWORD_LONG: &str = "firmware/desk/secrets.yaml wifi_password does not fit the Wi-Fi field";
const TOKEN_MISSING: &str = "firmware/desk/secrets.yaml desk_token is missing or empty";
const TOKEN_BAD: &str = "firmware/desk/secrets.yaml desk_token must be 32 hex characters";
const SSID: &str = "tallow-iot";

fn main() {
    let path = env::var("WIFI_SECRETS_FILE").unwrap_or_else(|_| "/run/secrets.yaml".into());
    println!("cargo:rerun-if-env-changed=WIFI_SECRETS_FILE");
    println!("cargo:rerun-if-changed={path}");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{FILE_NOTE}"));
    let ssid = field(&text, "wifi_ssid").unwrap_or_default();
    let password = field(&text, "wifi_password").unwrap_or_default();
    let token = field(&text, "desk_token").unwrap_or_default();
    if ssid.is_empty() {
        panic!("{SSID_MISSING}");
    }
    if ssid != SSID {
        panic!("{SSID_WRONG}");
    }
    if password.is_empty() {
        panic!("{PASSWORD_MISSING}");
    }
    if password.len() > 64 {
        panic!("{PASSWORD_LONG}");
    }
    if token.is_empty() {
        panic!("{TOKEN_MISSING}");
    }
    if token.len() != 32 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        panic!("{TOKEN_BAD}");
    }
    embuild::espidf::sysenv::output();
    write_secret("wifi_ssid.bin", ssid.as_bytes());
    write_secret("wifi_password.bin", password.as_bytes());
    write_secret("desk_token.bin", token.as_bytes());
}

/// The value of one `key:` line. Quoted values keep a `#` inside the quotes.
/// An unquoted value stops at a `#` comment.
fn field(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, raw)) = line.split_once(':') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        return Some(unquote(raw.trim()));
    }
    None
}

fn unquote(raw: &str) -> String {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && (bytes[0] == b'"' || bytes[0] == b'\'') {
        let quote = bytes[0];
        if let Some(end) = raw.as_bytes()[1..].iter().position(|byte| *byte == quote) {
            return raw[1..1 + end].to_string();
        }
    }
    raw.split('#').next().unwrap_or(raw).trim().to_string()
}

/// Writes the bytes to `OUT_DIR` at mode `0600`. The file is replaced on rebuild.
fn write_secret(name: &str, bytes: &[u8]) {
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join(name);
    let _ = fs::remove_file(&out);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&out)
        .and_then(|mut file| file.write_all(bytes))
        .unwrap();
}
