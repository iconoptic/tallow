//! Firmware for the Keyestudio MB0200.
//!
//! The default `station` feature is the toby-cam image. It takes its
//! `tallow-iot` address by DHCP and serves MJPEG on port 8080. Port 6053
//! accepts a TCP connection so the panel's status check can pass. Port 3232
//! takes one signed image, and the cam reboots into it. When the access point
//! is on the mesh channel, the cam also speaks ESP-NOW as a leaf and can take
//! the same signed image from the mesh. Peer frames only, never a socket, and
//! never the root. The station and those listeners come up before the sensor
//! starts, so a stuck sensor cannot keep the station off the air. There is no
//! Bluetooth and no fallback access point.

#![warn(clippy::undocumented_unsafe_blocks)]

#[cfg(feature = "station")]
mod mesh_link;
#[cfg(feature = "station")]
mod net;
#[cfg(feature = "station")]
mod ota;
#[cfg(feature = "station")]
mod push;
#[cfg(feature = "station")]
mod radio;
#[cfg(feature = "station")]
mod serve;
#[cfg(feature = "station")]
mod station;
#[cfg(feature = "station")]
mod stream;

fn main() {
    #[cfg(feature = "station")]
    station::run();
}
