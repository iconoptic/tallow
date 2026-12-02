//! Bytes for taking a factory-reset Cync bulb over Bluetooth: join it to a mesh we
//! name, then hand it a Wi-Fi network.
//!
//! The layout follows `references/protocols-wifi/cync-lan` (`ble_provision.py` and
//! `ble_mesh.py`), which read it from the vendor app. Neither path has been run
//! against this bulb. Nothing here opens an adapter or a socket.

use crate::{encrypt, mixed, plain_packet};

/// What an unpaired Telink node advertises and accepts.
pub const FACTORY_NAME: &str = "telink_mesh1";
pub const FACTORY_PASSWORD: &str = "123";
/// The pairing write's nonce. The vendor app sends this one fixed value.
pub const R_APP: [u8; 8] = [0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7];
/// The first byte of the pairing characteristic when a node took the new mesh.
pub const CONFIRMED: u8 = 7;
/// The long-term key the vendor app hands a node.
pub const DEFAULT_LTK: [u8; 16] = [
    0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf,
];

/// Opcode byte of a mesh-credential write to the pairing characteristic.
pub const SET_NAME: u8 = 4;
pub const SET_PASSWORD: u8 = 5;
pub const SET_LTK: u8 = 6;

/// The command opcode and sub-code of the Wi-Fi hand-off.
pub const WIFI: u8 = 0xf6;
const WIFI_SUB: u8 = 0x02;
const WIFI_CHUNK: usize = 8;

/// True when `reply` (the pairing characteristic after our first write) proves the
/// node knows `name` and `password`. The vendor app checks this; a node that does
/// not pass it is on some other mesh.
pub fn proof_ok(name: &str, password: &str, reply: &[u8]) -> bool {
    if reply.len() < 17 {
        return false;
    }
    let mut key = [0u8; 16];
    key[..8].copy_from_slice(&reply[1..9]);
    let proof = encrypt(&key, &mixed(name, password));
    reply[9..17] == proof[..8]
}

/// One of the three credential writes: `opcode` then the first 8 bytes of the value
/// (padded to 16) sealed with the session key, zero-padded to 17 bytes.
pub fn credential_write(opcode: u8, value: &[u8], sk: &[u8; 16]) -> [u8; 17] {
    let sealed = encrypt(sk, &padded_bytes(value));
    let mut out = [0u8; 17];
    out[0] = opcode;
    out[1..9].copy_from_slice(&sealed[..8]);
    out
}

fn padded_bytes(value: &[u8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    let take = value.len().min(16);
    out[..take].copy_from_slice(&value[..take]);
    out
}

/// The credential buffer before it is cut into packets.
pub fn wifi_payload(ssid: &str, password: &str, device_type: u8) -> Result<Vec<u8>, String> {
    let ssid = ssid.as_bytes();
    let password = password.as_bytes();
    if ssid.is_empty() || ssid.len() > 255 {
        return Err(format!("the SSID must be 1-255 bytes, not {}", ssid.len()));
    }
    if password.len() > 255 {
        return Err(format!(
            "the password must be at most 255 bytes, not {}",
            password.len()
        ));
    }
    let total = ssid.len() + password.len() + 5;
    let chunks = total.div_ceil(WIFI_CHUNK);
    if chunks > 255 {
        return Err("the credentials are too long to chunk".to_owned());
    }
    let mut out = vec![chunks as u8, ssid.len() as u8];
    out.extend_from_slice(ssid);
    out.push(password.len() as u8);
    out.extend_from_slice(password);
    out.push(0x01);
    out.push(device_type);
    Ok(out)
}

/// The clear packets that carry `payload`, one per 8 bytes, counted from `counter`.
/// Each is sealed by the caller with the session key, like any other command. Byte 2
/// holds the 1-based chunk index, which a clear packet otherwise leaves at zero. The
/// target is 0, the node itself.
pub fn wifi_packets(counter: u16, payload: &[u8]) -> Vec<[u8; 20]> {
    payload
        .chunks(WIFI_CHUNK)
        .enumerate()
        .map(|(position, chunk)| {
            let index = (position + 1) as u8;
            let mut data = vec![WIFI_SUB, index];
            data.extend_from_slice(chunk);
            let mut packet = plain_packet(counter.wrapping_add(position as u16), 0, WIFI, &data);
            packet[2] = index;
            packet
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pairing_request, session_key};

    #[test]
    fn the_vendor_nonce_gives_the_published_factory_write() {
        let packet = pairing_request(FACTORY_NAME, FACTORY_PASSWORD, &R_APP);
        assert_eq!(
            packet,
            [
                0x0c, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0x8d, 0xb6, 0x74, 0x71, 0x1b,
                0x85, 0x5a, 0x79,
            ]
        );
    }

    #[test]
    fn a_node_that_knows_the_mesh_passes_the_proof_and_another_does_not() {
        let r_dev = [9u8, 8, 7, 6, 5, 4, 3, 2];
        let mut key = [0u8; 16];
        key[..8].copy_from_slice(&r_dev);
        let proof = encrypt(&key, &mixed(FACTORY_NAME, FACTORY_PASSWORD));
        let mut reply = vec![0x0d];
        reply.extend_from_slice(&r_dev);
        reply.extend_from_slice(&proof[..8]);
        assert!(proof_ok(FACTORY_NAME, FACTORY_PASSWORD, &reply));
        assert!(!proof_ok("someone_else", "pw", &reply));
        assert!(!proof_ok(FACTORY_NAME, FACTORY_PASSWORD, &reply[..16]));
    }

    // Vectors from a separate Python script that follows the algorithm in
    // references/protocols-wifi/cync-lan/docs/ble_provisioning_protocol.md (the
    // downloaded library itself was not run). Session key from the factory pair with
    // the vendor nonce and reply 01..08; it is the key the dimond test above pins.
    #[test]
    fn credential_writes_match_an_independent_implementation() {
        let sk = session_key(
            FACTORY_NAME,
            FACTORY_PASSWORD,
            &R_APP,
            &[1, 2, 3, 4, 5, 6, 7, 8],
        );
        assert_eq!(
            credential_write(SET_NAME, b"tallow", &sk),
            REF_NAME,
            "name write"
        );
        assert_eq!(
            credential_write(SET_PASSWORD, b"hunter2hunter2", &sk),
            REF_PASSWORD,
            "password write"
        );
        assert_eq!(
            credential_write(SET_LTK, &DEFAULT_LTK, &sk),
            REF_LTK,
            "ltk write"
        );
    }

    const REF_NAME: [u8; 17] = [
        0x04, 0x3d, 0x44, 0xd8, 0x40, 0xd6, 0xae, 0x31, 0x6c, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    const REF_PASSWORD: [u8; 17] = [
        0x05, 0xbd, 0x01, 0x73, 0x5d, 0xf2, 0x06, 0x04, 0xf6, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    const REF_LTK: [u8; 17] = [
        0x06, 0xf6, 0x1e, 0xdc, 0xb0, 0x08, 0x3d, 0x2d, 0x1d, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

    #[test]
    fn the_wifi_payload_counts_chunks_the_way_the_app_does() {
        let payload = wifi_payload("tallow-iot", "abcdefgh", 0x41).expect("payload");
        // 10 + 8 + 5 = 23 bytes counted, 3 chunks.
        assert_eq!(payload[0], 3);
        assert_eq!(payload[1], 10);
        assert_eq!(&payload[2..12], b"tallow-iot");
        assert_eq!(payload[12], 8);
        assert_eq!(&payload[13..21], b"abcdefgh");
        assert_eq!(&payload[21..], &[0x01, 0x41]);
        assert!(wifi_payload("", "x", 1).is_err());
    }

    #[test]
    fn wifi_packets_put_the_chunk_index_in_byte_two_and_in_the_data() {
        let payload = wifi_payload("tallow-iot", "abcdefgh", 0x41).expect("payload");
        let packets = wifi_packets(100, &payload);
        assert_eq!(packets.len(), 3);
        for (position, packet) in packets.iter().enumerate() {
            let index = (position + 1) as u8;
            assert_eq!(packet[2], index);
            assert_eq!(packet[0], 100 + position as u8);
            assert_eq!(&packet[5..7], &[0, 0], "target is the node itself");
            assert_eq!(packet[7], WIFI);
            assert_eq!(&packet[8..10], &[0x11, 0x02]);
            assert_eq!(packet[10], 0x02);
            assert_eq!(packet[11], index);
        }
        assert_eq!(&packets[0][12..20], &payload[..8]);
        assert_eq!(&packets[2][12..19], &payload[16..]);
        assert_eq!(packets[2][19], 0, "the unused tail stays zero");
    }
}
