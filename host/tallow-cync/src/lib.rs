//! The Telink mesh codec a Cync / C by GE bulb speaks.
//!
//! The bytes follow `google/python-dimond`: one AES-128-ECB block, with the key and
//! the block reversed on the way in and the ciphertext reversed on the way out.
//! A command is sealed with `seal`. A notification is opened with `open`. Those two
//! are not inverses of each other; each matches the direction dimond uses it for.
//! Nothing here opens a socket or a Bluetooth adapter.

use aes::cipher::{BlockEncrypt, KeyInit};
use aes::Aes128;

pub mod provision;
pub mod xlink;

/// Telink's Bluetooth company id, little-endian `11 02` on the wire.
pub const VENDOR: u16 = 0x0211;
/// Power. The data byte is 1 or 0.
pub const POWER: u8 = 0xd0;
/// Brightness for the sol-lamp command the C by GE library sends.
pub const BRIGHTNESS: u8 = 0xd2;
/// White temperature. The data is `05` then the level.
pub const WHITE: u8 = 0xe2;
/// Ask the mesh for a status notification.
pub const STATUS: u8 = 0xda;
/// The opcode on a status notification, after `open`.
pub const REPORT: u8 = 0xdc;

/// What one status slot says. Brightness is 0–100. `white` is set when the slot
/// is a temperature, and absent when the high bit marks a colour slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub id: u8,
    pub brightness: u8,
    pub white: Option<u8>,
}

/// The 17-byte pairing write: `0x0c`, the 8-byte nonce, and 8 bytes of the check.
pub fn pairing_request(name: &str, password: &str, nonce: &[u8; 8]) -> [u8; 17] {
    let mut key = [0u8; 16];
    key[..8].copy_from_slice(nonce);
    let check = encrypt(&key, &mixed(name, password));
    let mut packet = [0u8; 17];
    packet[0] = 0x0c;
    packet[1..9].copy_from_slice(nonce);
    packet[9..17].copy_from_slice(&check[..8]);
    packet
}

/// The session key from the nonce we sent and the 8 bytes at `reply[1..9]`.
pub fn session_key(name: &str, password: &str, nonce: &[u8; 8], reply: &[u8; 8]) -> [u8; 16] {
    let mut block = [0u8; 16];
    block[..8].copy_from_slice(nonce);
    block[8..].copy_from_slice(reply);
    encrypt(&mixed(name, password), &block)
}

/// A clear command. `data` is at most 10 bytes; a longer slice is cut.
pub fn plain_packet(counter: u16, target: u16, opcode: u8, data: &[u8]) -> [u8; 20] {
    let mut packet = [0u8; 20];
    packet[0] = counter as u8;
    packet[1] = (counter >> 8) as u8;
    packet[5] = target as u8;
    packet[6] = (target >> 8) as u8;
    packet[7] = opcode;
    packet[8] = VENDOR as u8;
    packet[9] = (VENDOR >> 8) as u8;
    let take = data.len().min(10);
    packet[10..10 + take].copy_from_slice(&data[..take]);
    packet
}

/// Encrypt a command in place. `mac` is the address reversed, the way dimond stores it.
pub fn seal(sk: &[u8; 16], mac: &[u8; 6], packet: &mut [u8; 20]) {
    let mut auth_nonce = [0u8; 16];
    auth_nonce[..4].copy_from_slice(&mac[..4]);
    auth_nonce[4] = 0x01;
    auth_nonce[5] = packet[0];
    auth_nonce[6] = packet[1];
    auth_nonce[7] = packet[2];
    auth_nonce[8] = 15;
    let mut authenticator = encrypt(sk, &auth_nonce);
    for (byte, plain) in authenticator.iter_mut().zip(packet[5..20].iter()) {
        *byte ^= plain;
    }
    let tag = encrypt(sk, &authenticator);
    packet[3] = tag[0];
    packet[4] = tag[1];

    let mut iv = [0u8; 16];
    iv[1..5].copy_from_slice(&mac[..4]);
    iv[5] = 0x01;
    iv[6] = packet[0];
    iv[7] = packet[1];
    iv[8] = packet[2];
    let stream = encrypt(sk, &iv);
    for (byte, mask) in packet[5..20].iter_mut().zip(stream) {
        *byte ^= mask;
    }
}

/// Decrypt a notification in place, from byte 7 onward.
pub fn open(sk: &[u8; 16], mac: &[u8; 6], packet: &mut [u8]) {
    if packet.len() < 8 {
        return;
    }
    let mut iv = [0u8; 16];
    iv[0] = mac[0];
    iv[1] = mac[1];
    iv[2] = mac[2];
    iv[3] = packet[0];
    iv[4] = packet[1];
    iv[5] = packet[2];
    iv[6] = packet[3];
    iv[7] = packet[4];
    let mut block = [0u8; 16];
    block[1..].copy_from_slice(&iv[..15]);
    let stream = encrypt(sk, &block);
    let count = (packet.len() - 7).min(stream.len());
    for (byte, mask) in packet[7..7 + count].iter_mut().zip(stream) {
        *byte ^= mask;
    }
}

/// The address reversed into the 6 bytes the codec uses. `None` when it is not a MAC.
pub fn mac_le(address: &str) -> Option<[u8; 6]> {
    let mut bytes = [0u8; 6];
    let mut parts = address.split(':');
    for byte in &mut bytes {
        let part = parts.next()?;
        if part.len() != 2 {
            return None;
        }
        *byte = u8::from_str_radix(part, 16).ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    bytes.reverse();
    Some(bytes)
}

/// Status slots in an opened notification. Empty when byte 7 is not [`REPORT`].
pub fn reports(packet: &[u8]) -> Vec<Report> {
    if packet.len() < 18 || packet[7] != REPORT {
        return Vec::new();
    }
    packet[10..18]
        .chunks(4)
        .map(|slot| {
            let colour = slot[2] >= 128;
            Report {
                id: slot[0],
                brightness: if colour { slot[2] - 128 } else { slot[2] },
                white: if colour { None } else { Some(slot[3]) },
            }
        })
        .collect()
}

pub(crate) fn mixed(name: &str, password: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (slot, (left, right)) in out
        .iter_mut()
        .zip(padded(name).into_iter().zip(padded(password)))
    {
        *slot = left ^ right;
    }
    out
}

pub(crate) fn padded(text: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    let bytes = text.as_bytes();
    let take = bytes.len().min(16);
    out[..take].copy_from_slice(&bytes[..take]);
    out
}

/// dimond's `encrypt`: reverse the key, reverse the block, AES-ECB, reverse the result.
pub(crate) fn encrypt(key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
    let mut key_rev = *key;
    key_rev.reverse();
    let cipher = Aes128::new(&key_rev.into());
    let mut plain = *block;
    plain.reverse();
    let mut data: aes::cipher::Block<Aes128> = plain.into();
    cipher.encrypt_block(&mut data);
    let mut out = [0u8; 16];
    out.copy_from_slice(data.as_slice());
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONCE: [u8; 8] = [0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7];
    const REPLY: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

    #[test]
    fn the_factory_pairing_write_matches_the_published_constant() {
        let packet = pairing_request("telink_mesh1", "123", &NONCE);
        assert_eq!(
            packet,
            [
                0x0c, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0x8d, 0xb6, 0x74, 0x71, 0x1b,
                0x85, 0x5a, 0x79,
            ]
        );
    }

    #[test]
    fn the_session_key_and_a_sealed_power_command_match_dimond() {
        let sk = session_key("telink_mesh1", "123", &NONCE, &REPLY);
        assert_eq!(
            sk,
            [
                0x28, 0x6c, 0xcf, 0x74, 0x54, 0xfa, 0xc1, 0x9a, 0xad, 0xb3, 0x67, 0x2f, 0x0b, 0x74,
                0x55, 0x0d,
            ]
        );
        let mac = mac_le("78:6d:eb:1f:f0:3e").expect("mac");
        let mut packet = plain_packet(1, 0, POWER, &[1]);
        seal(&sk, &mac, &mut packet);
        assert_eq!(
            packet,
            [
                0x01, 0x00, 0x00, 0x20, 0xe2, 0xa7, 0xd6, 0x09, 0x14, 0xb2, 0x9d, 0xa7, 0x50, 0x46,
                0x8d, 0x3d, 0xcd, 0xc6, 0x0c, 0xee,
            ]
        );
    }

    #[test]
    fn a_notification_opens_to_the_dimond_plaintext() {
        let sk = session_key("telink_mesh1", "123", &NONCE, &REPLY);
        let mac = mac_le("78:6D:EB:1F:F0:3E").expect("mac");
        let mut packet: Vec<u8> = (0..20).collect();
        open(&sk, &mac, &mut packet);
        assert_eq!(
            packet,
            [
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x2a, 0xb1, 0x4b, 0xb1, 0xcc, 0xf2, 0xf7,
                0x2b, 0x7f, 0x59, 0x4d, 0x76, 0xb6,
            ]
        );
    }

    #[test]
    fn a_status_slot_is_white_until_the_high_bit_marks_colour() {
        let mut packet = [0u8; 20];
        packet[7] = REPORT;
        packet[10..14].copy_from_slice(&[1, 0, 40, 20]);
        packet[14..18].copy_from_slice(&[2, 0, 138, 0]);
        let found = reports(&packet);
        assert_eq!(
            found,
            vec![
                Report {
                    id: 1,
                    brightness: 40,
                    white: Some(20),
                },
                Report {
                    id: 2,
                    brightness: 10,
                    white: None,
                },
            ]
        );
        assert!(reports(&[0u8; 20]).is_empty());
        assert!(mac_le("nope").is_none());
    }
}
