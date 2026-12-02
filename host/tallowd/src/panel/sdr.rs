//! `/sdr`: the RTL-SDR on hermes-1 (the den's annex box), heard from the panel.
//!
//! The dongle is not on this host. hermes-1 runs a receive-only radio broker in a
//! no-network jail; this panel reaches it only by `ssh` with its own key, which
//! hermes-1's `authorized_keys` forces to `relay.py --stream` (the broker's socket,
//! nothing else) and accepts only from this host's address. The key, the pinned
//! host key, the target and the broker's radio-only API key live in
//! `~/.config/tallow/sdr/` (mode 0600). Nothing in a request reaches the ssh
//! command line.
//!
//! Two kinds of call:
//! - JSON jobs (`status`, `scan`, `adsb`, `decode`), one ssh per call with a deadline.
//! - The live receiver: `/sdr/iq` is a WebSocket bridged to the broker's
//!   `POST /sdr/iq` upgrade, which runs rtl_tcp inside the jail. IQ bytes go to the
//!   browser as binary messages; the browser's 5-byte rtl_tcp commands come back.
//!   This module checks every command before it goes on (the broker checks again):
//!   only frequency, rate, gain mode, gain, gain index and ppm, and never a passband
//!   that touches the cellular bands (47 CFR 15.121).
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::time::timeout;

/// Bands nobody may listen to (US cellular uplink and downlink), in Hz.
const REFUSED: [(u64, u64, &str); 2] = [
    (824_000_000, 849_000_000, "cellular uplink"),
    (869_000_000, 894_000_000, "cellular downlink"),
];
const TUNER_MIN: u64 = 24_000_000;
const TUNER_MAX: u64 = 1_766_000_000;
/// The sample rate of an `/sdr/analyze` capture; the broker uses the same.
pub const ANALYZE_RATE: u32 = 250_000;
/// One live session at most this long; the broker enforces the same cap.
const IQ_SECONDS: u64 = 1800;
/// Largest JSON reply read from the broker.
const REPLY_MAX: usize = 8 * 1024 * 1024;

/// The sample rates the broker accepts: the Radio Receiver set, up to 2.4 MS/s.
pub fn rates() -> Vec<u32> {
    let mut rates = vec![256_000];
    rates.extend((1_024_000..=2_400_000).step_by(256_000));
    rates.extend((960_000..=2_400_000).step_by(192_000));
    rates.sort_unstable();
    rates.dedup();
    rates
}

/// Why this center frequency and rate may not be used, or `None`.
pub fn passband_problem(freq: u64, rate: u32) -> Option<String> {
    if !(TUNER_MIN..=TUNER_MAX).contains(&freq) {
        return Some(format!("{freq} Hz is outside the tuner's 24-1766 MHz"));
    }
    let half = u64::from(rate) / 2;
    let (lo, hi) = (freq.saturating_sub(half), freq + half);
    REFUSED
        .iter()
        .find(|(a, b, _)| lo <= *b && hi >= *a)
        .map(|(a, b, why)| {
            format!(
                "{}-{} MHz ({why}) is off limits",
                a / 1_000_000,
                b / 1_000_000
            )
        })
}

/// The live receiver's starting point, from `/sdr/iq?freq_hz=..&rate=..&gain=..&ppm=..`.
#[derive(Debug, PartialEq)]
pub struct IqStart {
    pub freq_hz: u64,
    pub rate: u32,
    /// Tenths of a dB; `None` is automatic gain.
    pub gain: Option<u32>,
    pub ppm: i32,
}

pub fn iq_start(pairs: &[(String, String)]) -> Result<IqStart, String> {
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    if let Some((key, _)) = pairs
        .iter()
        .find(|(k, _)| !matches!(k.as_str(), "freq_hz" | "rate" | "gain" | "ppm"))
    {
        return Err(format!("unknown parameter {key}"));
    }
    let freq_hz: u64 = get("freq_hz")
        .ok_or("freq_hz is required")?
        .parse()
        .map_err(|_| "freq_hz must be a whole number of Hz")?;
    let rate: u32 = get("rate")
        .unwrap_or("1024000")
        .parse()
        .map_err(|_| "rate must be a whole number")?;
    if !rates().contains(&rate) {
        return Err(format!("rate {rate} is not offered (up to 2.4 MS/s)"));
    }
    if let Some(why) = passband_problem(freq_hz, rate) {
        return Err(why);
    }
    let gain = match get("gain") {
        None | Some("") => None,
        Some(v) => Some(
            v.parse::<u32>()
                .ok()
                .filter(|g| *g <= 500)
                .ok_or("gain is tenths of a dB, 0-500")?,
        ),
    };
    let ppm = match get("ppm") {
        None | Some("") => 0,
        Some(v) => v
            .parse::<i32>()
            .ok()
            .filter(|p| (-200..=200).contains(p))
            .ok_or("ppm must be -200..200")?,
    };
    Ok(IqStart {
        freq_hz,
        rate,
        gain,
        ppm,
    })
}

/// Tracks the tuning a live session has, and passes only safe rtl_tcp commands.
#[derive(Debug)]
pub struct Gate {
    freq: u64,
    rate: u32,
    pending: Vec<u8>,
    pub refused: u32,
}

impl Gate {
    pub fn new(freq: u64, rate: u32) -> Self {
        Self {
            freq,
            rate,
            pending: Vec::new(),
            refused: 0,
        }
    }

    /// The whole 5-byte frames in `data` (plus any held back) that may pass.
    pub fn feed(&mut self, data: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(data);
        let whole = self.pending.len() / 5 * 5;
        let frames: Vec<u8> = self.pending.drain(..whole).collect();
        let mut out = Vec::new();
        for frame in frames.chunks_exact(5) {
            let param = u32::from_be_bytes([frame[1], frame[2], frame[3], frame[4]]);
            let ok = match frame[0] {
                0x01 => {
                    let ok = passband_problem(u64::from(param), self.rate).is_none();
                    if ok {
                        self.freq = u64::from(param);
                    }
                    ok
                }
                0x02 => {
                    let ok =
                        rates().contains(&param) && passband_problem(self.freq, param).is_none();
                    if ok {
                        self.rate = param;
                    }
                    ok
                }
                0x03 | 0x0d => true,
                0x04 => param <= 500,
                0x05 => (-200..=200).contains(&(param as i32)),
                _ => false,
            };
            if ok {
                out.extend_from_slice(frame);
            } else {
                self.refused += 1;
            }
        }
        out
    }
}

/// The ssh link to the broker. `None` from [`SdrLink::standard`] when it is not set up.
pub struct SdrLink {
    dir: PathBuf,
}

impl SdrLink {
    /// `~/.config/tallow/sdr`, when its four files exist.
    pub fn standard() -> Option<Self> {
        let home = std::env::var_os("HOME")?;
        let dir = PathBuf::from(home).join(".config/tallow/sdr");
        ["id_ed25519", "known_hosts", "target", "api-key"]
            .iter()
            .all(|name| dir.join(name).is_file())
            .then_some(Self { dir })
    }

    fn read(&self, name: &str) -> Result<String, String> {
        std::fs::read_to_string(self.dir.join(name))
            .map(|text| text.trim().to_owned())
            .map_err(|_| format!("cannot read ~/.config/tallow/sdr/{name}"))
    }

    fn ssh(&self) -> Result<Command, String> {
        let target = self.read("target")?;
        let mut command = Command::new("/usr/bin/ssh");
        command
            .args(["-F", "/dev/null", "-T", "-i"])
            .arg(self.dir.join("id_ed25519"))
            .args([
                "-o",
                "IdentitiesOnly=yes",
                "-o",
                "IdentityAgent=none",
                "-o",
                "BatchMode=yes",
            ])
            .args(["-o", "StrictHostKeyChecking=yes"])
            .arg("-o")
            .arg(format!(
                "UserKnownHostsFile={}",
                self.dir.join("known_hosts").display()
            ))
            .args([
                "-o",
                "GlobalKnownHostsFile=/dev/null",
                "-o",
                "CheckHostIP=no",
                "-o",
                "UpdateHostKeys=no",
            ])
            .args([
                "-o",
                "ConnectTimeout=8",
                "-o",
                "ServerAliveInterval=20",
                "-o",
                "ServerAliveCountMax=3",
            ])
            .args([
                "-o",
                "ForwardAgent=no",
                "-o",
                "ForwardX11=no",
                "-o",
                "ClearAllForwardings=yes",
            ])
            .args([
                "-o",
                "PermitLocalCommand=no",
                "-o",
                "RequestTTY=no",
                "-o",
                "LogLevel=ERROR",
            ])
            .arg(target)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        Ok(command)
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        body: &[u8],
        upgrade: bool,
    ) -> Result<Vec<u8>, String> {
        let key = self.read("api-key")?;
        let mut head =
            format!("{method} {path} HTTP/1.1\r\nHost: annex\r\nAuthorization: Bearer {key}\r\n");
        if upgrade {
            head.push_str("Upgrade: rtl_tcp\r\nConnection: Upgrade\r\n");
        } else {
            head.push_str("Connection: close\r\n");
        }
        if method == "POST" {
            head.push_str(&format!(
                "Content-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            ));
        }
        head.push_str("\r\n");
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(body);
        Ok(bytes)
    }

    /// One JSON job. `(status, body)`; a link failure is `(503, {"error": ...})`.
    pub async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        deadline: Duration,
    ) -> (u16, Value) {
        let offline = |why: &str| (503, json!({ "error": why }));
        let payload = body.map(|b| b.to_string().into_bytes()).unwrap_or_default();
        let request = match self.request(method, path, &payload, false) {
            Ok(request) => request,
            Err(why) => return offline(&why),
        };
        let mut child = match self
            .ssh()
            .and_then(|mut c| c.spawn().map_err(|e| e.to_string()))
        {
            Ok(child) => child,
            Err(_) => return offline("cannot start ssh"),
        };
        let mut stdin = child.stdin.take();
        if let Some(pipe) = stdin.as_mut() {
            if pipe.write_all(&request).await.is_err() {
                return offline("hermes-1 did not take the request");
            }
        }
        drop(stdin);
        let mut stdout = match child.stdout.take() {
            Some(out) => out,
            None => return offline("no reply pipe"),
        };
        let mut reply = Vec::new();
        let read = timeout(deadline, async {
            let mut buf = [0u8; 65536];
            loop {
                match stdout.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) if reply.len() + n <= REPLY_MAX => reply.extend_from_slice(&buf[..n]),
                    Ok(_) => break,
                }
            }
        })
        .await;
        let _ = child.kill().await;
        if read.is_err() {
            return offline("the radio did not answer in time");
        }
        parse_reply(&reply).unwrap_or_else(|| offline("hermes-1's radio is offline"))
    }

    /// The live receiver: the browser's socket, bridged to the broker's rtl_tcp session.
    pub async fn stream(&self, mut socket: WebSocket, start: IqStart) {
        let body = json!({
            "freq_hz": start.freq_hz, "rate": start.rate, "gain": start.gain,
            "ppm": start.ppm, "seconds": IQ_SECONDS,
        })
        .to_string();
        let opened = match self.request("POST", "/sdr/iq", body.as_bytes(), true) {
            Ok(request) => self.open_iq(request).await,
            Err(why) => Err(why),
        };
        let (mut child, early) = match opened {
            Ok(pair) => pair,
            Err(why) => {
                let _ = socket
                    .send(Message::Text(json!({ "error": why }).to_string().into()))
                    .await;
                let _ = socket.send(Message::Close(None)).await;
                return;
            }
        };
        let mut gate = Gate::new(start.freq_hz, start.rate);
        let (Some(mut stdin), Some(mut stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return;
        };
        if !early.is_empty()
            && socket
                .send(Message::Binary(Bytes::from(early)))
                .await
                .is_err()
        {
            return;
        }
        let mut buf = vec![0u8; 131072];
        let session = tokio::time::sleep(Duration::from_secs(IQ_SECONDS + 30));
        tokio::pin!(session);
        loop {
            tokio::select! {
                _ = &mut session => break,
                read = stdout.read(&mut buf) => match read {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if socket.send(Message::Binary(Bytes::copy_from_slice(&buf[..n]))).await.is_err() {
                            break;
                        }
                    }
                },
                incoming = socket.recv() => match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        let passed = gate.feed(&bytes);
                        if gate.refused > 20 {
                            break;
                        }
                        if !passed.is_empty() && stdin.write_all(&passed).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Text(_) | Message::Ping(_) | Message::Pong(_))) => {}
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                },
            }
        }
        let _ = child.kill().await;
        let _ = socket.send(Message::Close(None)).await;
    }

    /// Starts the upgrade. On `101`, the child and any IQ bytes that came with the head.
    async fn open_iq(&self, request: Vec<u8>) -> Result<(Child, Vec<u8>), String> {
        let mut child = self
            .ssh()?
            .spawn()
            .map_err(|_| "cannot start ssh".to_owned())?;
        let stdin = child.stdin.as_mut().ok_or("no request pipe")?;
        stdin
            .write_all(&request)
            .await
            .map_err(|_| "hermes-1 did not take the request")?;
        let stdout = child.stdout.as_mut().ok_or("no reply pipe")?;
        let mut head = Vec::new();
        let found = timeout(Duration::from_secs(20), async {
            let mut buf = [0u8; 4096];
            loop {
                let n = stdout.read(&mut buf).await.ok().filter(|n| *n > 0)?;
                head.extend_from_slice(&buf[..n]);
                if let Some(at) = find_head_end(&head) {
                    return Some(at);
                }
                if head.len() > 65536 {
                    return None;
                }
            }
        })
        .await
        .ok()
        .flatten()
        .ok_or_else(|| "hermes-1's radio is offline".to_owned())?;
        let rest = head.split_off(found);
        if head.starts_with(b"HTTP/1.1 101") {
            return Ok((child, rest));
        }
        // Not upgraded: the rest is the broker's JSON reason (busy, refused, ...).
        let mut body = rest;
        let _ = timeout(Duration::from_secs(5), async {
            let mut buf = [0u8; 4096];
            while let Ok(n) = stdout.read(&mut buf).await {
                if n == 0 || body.len() > 65536 {
                    break;
                }
                body.extend_from_slice(&buf[..n]);
            }
        })
        .await;
        let _ = child.kill().await;
        let why = serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_else(|| "the radio refused the session".to_owned());
        Err(why)
    }
}

fn find_head_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| at + 4)
}

/// `(status, json)` from a raw HTTP reply.
fn parse_reply(reply: &[u8]) -> Option<(u16, Value)> {
    let end = find_head_end(reply)?;
    let status: u16 = std::str::from_utf8(&reply[..end])
        .ok()?
        .split(' ')
        .nth(1)?
        .parse()
        .ok()?;
    let body = serde_json::from_slice(&reply[end..])
        .unwrap_or_else(|_| json!({ "error": "unreadable reply" }));
    Some((status, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(cmd: u8, value: u32) -> Vec<u8> {
        let mut f = vec![cmd];
        f.extend_from_slice(&value.to_be_bytes());
        f
    }

    #[test]
    fn the_rates_are_the_radio_receiver_set_up_to_2_4_ms() {
        let rates = rates();
        assert_eq!(rates.first(), Some(&256_000));
        assert_eq!(rates.last(), Some(&2_304_000));
        assert!(
            rates.contains(&1_024_000) && rates.contains(&2_048_000) && rates.contains(&960_000)
        );
        assert!(!rates.contains(&2_560_000) && !rates.contains(&1_000_000));
    }

    #[test]
    fn a_passband_that_touches_a_cellular_band_is_refused() {
        assert!(passband_problem(101_100_000, 2_048_000).is_none());
        assert!(passband_problem(848_000_000, 256_000).is_some());
        assert!(passband_problem(823_000_000, 2_048_000).is_some());
        assert!(passband_problem(850_000_000, 2_048_000).is_some());
        assert!(passband_problem(859_000_000, 2_048_000).is_none());
        assert!(passband_problem(868_000_000, 2_048_000).is_some());
        assert!(passband_problem(10_000_000, 1_024_000).is_some());
    }

    #[test]
    fn the_start_parameters_are_checked() {
        let pairs = |v: &[(&str, &str)]| {
            v.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            iq_start(&pairs(&[
                ("freq_hz", "101100000"),
                ("rate", "1024000"),
                ("gain", "296")
            ]))
            .unwrap(),
            IqStart {
                freq_hz: 101_100_000,
                rate: 1_024_000,
                gain: Some(296),
                ppm: 0
            }
        );
        for bad in [
            vec![("freq_hz", "881500000")],
            vec![("freq_hz", "101100000"), ("rate", "3200000")],
            vec![("freq_hz", "101100000"), ("bias_tee", "1")],
            vec![("freq_hz", "x")],
            vec![("freq_hz", "101100000"), ("gain", "999")],
            vec![("freq_hz", "101100000"), ("ppm", "-500")],
            vec![],
        ] {
            assert!(iq_start(&pairs(&bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn only_safe_commands_pass_the_gate() {
        let mut gate = Gate::new(101_100_000, 1_024_000);
        let safe = [
            frame(0x01, 99_500_000),
            frame(0x03, 1),
            frame(0x04, 296),
            frame(0x0d, 5),
        ]
        .concat();
        assert_eq!(gate.feed(&safe), safe);
        for bad in [
            frame(0x01, 881_500_000),
            frame(0x0e, 1),
            frame(0x09, 2),
            frame(0x02, 3_200_000),
            frame(0x04, 9999),
        ] {
            assert!(gate.feed(&bad).is_empty(), "{bad:?}");
        }
        assert_eq!(gate.refused, 5);
    }

    #[test]
    fn a_rate_change_cannot_widen_into_a_refused_band() {
        let mut gate = Gate::new(868_200_000, 1_024_000);
        assert!(gate.feed(&frame(0x02, 2_304_000)).is_empty());
        assert_eq!(
            gate.feed(&frame(0x01, 866_000_000)),
            frame(0x01, 866_000_000)
        );
        assert_eq!(gate.feed(&frame(0x02, 2_304_000)), frame(0x02, 2_304_000));
    }

    #[test]
    fn frames_split_across_messages_are_joined() {
        let mut gate = Gate::new(101_100_000, 1_024_000);
        let whole = [frame(0x01, 102_300_000), frame(0x03, 0)].concat();
        let mut out = gate.feed(&whole[..3]);
        out.extend(gate.feed(&whole[3..7]));
        out.extend(gate.feed(&whole[7..]));
        assert_eq!(out, whole);
    }

    #[test]
    fn an_analyze_window_is_checked_as_wide_as_the_capture() {
        // A 250 kS/s capture reaches 125 kHz each side of its center.
        assert!(passband_problem(433_920_000, ANALYZE_RATE).is_none());
        assert!(passband_problem(849_050_000, ANALYZE_RATE).is_some());
        assert!(passband_problem(823_900_000, ANALYZE_RATE).is_some());
        assert!(passband_problem(868_900_000, ANALYZE_RATE).is_some());
        assert!(passband_problem(894_100_000, ANALYZE_RATE).is_some());
        assert!(passband_problem(859_000_000, ANALYZE_RATE).is_none());
    }

    #[test]
    fn a_reply_is_read_as_status_and_json() {
        let (status, body) = parse_reply(
            b"HTTP/1.1 409 X\r\nContent-Type: application/json\r\n\r\n{\"error\": \"busy\"}",
        )
        .unwrap();
        assert_eq!(status, 409);
        assert_eq!(body["error"], "busy");
        assert!(parse_reply(b"garbage").is_none());
    }
}
