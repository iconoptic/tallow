//! The TCP framing a Cync Wi-Fi bulb speaks to its cloud ("xlink").
//!
//! A Direct Connect bulb dials out, sends a few housekeeping frames, and then carries
//! mesh commands and status inside `0x73` frames. This module builds and reads those
//! frames so a local server can stand in for the cloud. The layout follows
//! `references/protocols-wifi/cync-lan` (`packet/builder.py`, `devices.py`) and one
//! real capture in its `docs/mesh_opcodes.md`. It has not been run against this bulb.
//! Nothing here opens a socket.

/// A frame boundary byte inside a `0x73`/`0x83` body.
pub const BOUND: u8 = 0x7e;

/// Frame types a bulb sends.
pub const AUTH: u8 = 0x23;
pub const CONNECT: u8 = 0xc3;
pub const PING: u8 = 0xd3;
pub const STATUS: u8 = 0x43;
pub const MESH: u8 = 0x73;
pub const SELF_STATUS: u8 = 0x83;

/// The biggest frame body we accept. The longest real frame seen is about a kilobyte.
const MAX_BODY: usize = 8192;

/// One whole frame, header included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub raw: Vec<u8>,
}

impl Frame {
    pub fn kind(&self) -> u8 {
        self.raw[0]
    }

    /// The bytes after the 5-byte header.
    pub fn body(&self) -> &[u8] {
        &self.raw[5..]
    }

    /// The 4 bytes that name this bulb's session in later frames. A `0x23` carries
    /// them one byte later than every other frame.
    pub fn queue_id(&self) -> Option<[u8; 4]> {
        let from = if self.kind() == AUTH { 6 } else { 5 };
        self.raw.get(from..from + 4)?.try_into().ok()
    }

    /// The 3 bytes that follow the queue id, which an ack repeats.
    pub fn msg_id(&self) -> Option<[u8; 3]> {
        self.raw.get(9..12)?.try_into().ok()
    }

    /// The part after queue and message id.
    pub fn payload(&self) -> &[u8] {
        self.raw.get(12..).unwrap_or(&[])
    }
}

/// Reassembles frames from a byte stream.
#[derive(Debug, Default)]
pub struct Frames {
    buffer: Vec<u8>,
}

impl Frames {
    pub fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// The next whole frame, `Ok(None)` when more bytes are needed, and an error when
    /// the stream cannot be a frame stream (a length no bulb sends).
    pub fn take(&mut self) -> Result<Option<Frame>, String> {
        if self.buffer.len() < 5 {
            return Ok(None);
        }
        let body = usize::from(self.buffer[3]) * 256 + usize::from(self.buffer[4]);
        if body > MAX_BODY {
            return Err(format!(
                "a frame of type {:#04x} claims {body} bytes",
                self.buffer[0]
            ));
        }
        let total = 5 + body;
        if self.buffer.len() < total {
            return Ok(None);
        }
        let raw: Vec<u8> = self.buffer.drain(..total).collect();
        Ok(Some(Frame { raw }))
    }
}

/// `0x28`: the auth ack.
pub fn auth_ack() -> Vec<u8> {
    vec![0x28, 0, 0, 0, 0x02, 0, 0]
}

/// `0xc8`: the connection ack. The 11-byte body looks like a time stamp; this fixed
/// one is what the reference server sends and bulbs accept.
pub fn connect_ack() -> Vec<u8> {
    vec![
        0xc8, 0, 0, 0, 0x0b, 0x0d, 0x07, 0xe8, 0x03, 0x0a, 0x01, 0x0c, 0x04, 0x1f, 0xfe, 0x0c,
    ]
}

/// `0xd8`: the ping ack.
pub fn ping_ack() -> Vec<u8> {
    vec![0xd8, 0, 0, 0, 0]
}

/// `0x48`: the ack of a status frame. It repeats the first two bytes of the msg id.
pub fn status_ack(msg: [u8; 3]) -> Vec<u8> {
    vec![0x48, 0, 0, 0, 0x03, msg[0], msg[1], 0x00]
}

/// `0x78`: the ack of a mesh frame.
pub fn mesh_ack(queue: [u8; 4], msg: [u8; 3]) -> Vec<u8> {
    let mut out = vec![0x78, 0, 0, 0, 0x07];
    out.extend_from_slice(&queue);
    out.extend_from_slice(&msg);
    out
}

/// `0x88`: the ack of a self-status frame.
pub fn self_status_ack(msg: [u8; 3]) -> Vec<u8> {
    let mut out = vec![0x88, 0, 0, 0, 0x03];
    out.extend_from_slice(&msg);
    out
}

/// `0xa3`: tells the bulb we want to control it. The bulb does not take commands
/// until it has seen this.
pub fn control_request(queue: [u8; 4], msg: [u8; 3]) -> Vec<u8> {
    let mut out = vec![0xa3, 0, 0, 0, 0x07];
    out.extend_from_slice(&queue);
    out.extend_from_slice(&msg);
    out
}

/// A `0x73` frame that asks the bulb for every node it knows.
pub fn mesh_info_request(queue: [u8; 4]) -> Vec<u8> {
    outer(
        MESH,
        queue,
        [0, 0, 0],
        &[
            BOUND, 0x1f, 0, 0, 0, 0xf8, 0x52, 0x06, 0, 0, 0, 0xff, 0xff, 0, 0, 0x56, BOUND,
        ],
    )
}

/// The ack of a page of the mesh list.
pub fn mesh_info_ack(queue: [u8; 4]) -> Vec<u8> {
    outer(
        MESH,
        queue,
        [0, 0, 0],
        &[
            BOUND, 0x1e, 0, 0, 0, 0xf8, 0xaf, 0x02, 0, 0xaf, 0x01, 0x61, BOUND,
        ],
    )
}

/// A frame header, the queue id, the msg id, and the inner bytes.
pub fn outer(kind: u8, queue: [u8; 4], msg: [u8; 3], inner: &[u8]) -> Vec<u8> {
    let length = 4 + 3 + inner.len();
    let mut out = vec![kind, 0, 0, (length / 256) as u8, (length % 256) as u8];
    out.extend_from_slice(&queue);
    out.extend_from_slice(&msg);
    out.extend_from_slice(inner);
    out
}

/// The inner, boundary-wrapped mesh command. `data` follows the repeated opcode.
pub fn control_inner(msg_id: u8, target: u8, sub: u8, op: u8, data: &[u8]) -> Vec<u8> {
    // 7 bytes of routing, the repeated opcode, then the data.
    let cmd = (7 + 1 + data.len()) as u8;
    let mut inner = vec![msg_id, 0, 0, 0, 0xf8, op, cmd, 0];
    inner.extend_from_slice(&[msg_id, 0, 0, 0, 0, target, sub]);
    inner.push(op);
    inner.extend_from_slice(data);
    let sum = inner[5..]
        .iter()
        .fold(0u8, |sum, byte| sum.wrapping_add(*byte));
    let mut out = vec![BOUND];
    out.extend_from_slice(&inner);
    out.push(sum);
    out.push(BOUND);
    out
}

/// What a page can ask of one light. `mesh()` gives the opcode and data the mesh
/// carries, which are the same bytes over Bluetooth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Power(bool),
    /// 0-100.
    Brightness(u8),
    /// 0-100 across the white range.
    White(u8),
    Rgb(u8, u8, u8),
    /// A run mode: mode code, index, nonce.
    Effect(u8, u8, u8),
}

impl Command {
    /// The opcode and the data after the `11 02` vendor id.
    pub fn mesh(self) -> (u8, Vec<u8>) {
        match self {
            Command::Power(on) => (0xd0, vec![u8::from(on), 0, 0]),
            Command::Brightness(level) => {
                (0xf0, vec![0x01, level.min(100), 0xff, 0xff, 0xff, 0xff])
            }
            Command::White(level) => (0xf0, vec![0x01, 0xff, level.min(100), 0, 0, 0]),
            Command::Rgb(red, green, blue) => (0xf0, vec![0x01, 0xff, 0xfe, red, green, blue]),
            Command::Effect(mode, index, nonce) => (0xe2, vec![0x07, mode, index, nonce]),
        }
    }

    /// The `0x73` frame that carries this command to the node `target` through the
    /// bulb named by `queue`.
    pub fn frame(self, queue: [u8; 4], msg_id: u8, target: u8) -> Vec<u8> {
        let (op, data) = self.mesh();
        let mut payload = vec![0x11, 0x02];
        payload.extend_from_slice(&data);
        outer(
            MESH,
            queue,
            [0, 0, 0],
            &control_inner(msg_id, target, 0, op, &payload),
        )
    }
}

/// The run modes the app offers: name, mode code, index, nonce. The nonce is random
/// in the app and unchecked by the bulb.
pub const EFFECTS: &[(&str, u8, u8, u8)] = &[
    ("static", 0x00, 0x00, 0x00),
    ("candle", 0x01, 0x01, 0xf1),
    ("rainbow", 0x01, 0x02, 0x7a),
    ("fireworks", 0x01, 0x03, 0xda),
    ("volcanic", 0x01, 0x04, 0xf4),
    ("aurora", 0x01, 0x05, 0x1c),
    ("happy_holidays", 0x01, 0x06, 0x54),
    ("red_white_blue", 0x01, 0x07, 0x4f),
    ("vegas", 0x01, 0x08, 0xe3),
    ("party_time", 0x01, 0x09, 0x06),
    ("cyber", 0x01, 0x43, 0x9f),
    ("music_midnight", 0x02, 1, 0),
    ("music_earth_tones", 0x02, 2, 0),
    ("music_heat_wave", 0x02, 3, 0),
    ("music_solar_flare", 0x02, 4, 0),
    ("music_breeze", 0x02, 5, 0),
    ("music_tropical", 0x02, 6, 0),
    ("music_spectrum", 0x02, 7, 0),
    ("music_supernova", 0x02, 8, 0),
    ("music_burst", 0x02, 65, 0),
    ("reveal", 0x03, 0x00, 0x00),
    ("multicolor", 0x04, 1, 0),
    ("cool_blues", 0x04, 2, 0),
];

/// The effect called `name`, as a command.
pub fn effect(name: &str) -> Option<Command> {
    EFFECTS
        .iter()
        .find(|(known, ..)| known.eq_ignore_ascii_case(name))
        .map(|(_, mode, index, nonce)| Command::Effect(*mode, *index, *nonce))
}

/// What one node last reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    pub id: u8,
    /// The device-type id from the mesh list. Zero in a broadcast, which does not carry it.
    pub kind: u8,
    pub on: bool,
    pub brightness: u8,
    /// 0-100 white, or above 100 when the node is showing a colour.
    pub temperature: u8,
    pub rgb: (u8, u8, u8),
}

impl Light {
    /// True when the node is showing a colour, not a white.
    pub fn colour(&self) -> bool {
        self.temperature > 100
    }
}

/// The nodes in a `0x43` broadcast status: 19-byte records after the 12-byte head.
/// A time-stamp frame (`c7 90`) has none.
pub fn broadcast(frame: &Frame) -> Vec<Light> {
    let data = frame.payload();
    if data.starts_with(&[0xc7, 0x90]) {
        return Vec::new();
    }
    data.chunks_exact(19)
        .filter(|record| record[3] != 0)
        .map(|record| Light {
            id: record[3],
            kind: 0,
            on: record[4] != 0,
            brightness: record[5],
            temperature: record[6],
            rgb: (record[7], record[8], record[9]),
        })
        .collect()
}

/// A page of the node list from a `0x73` frame: the nodes, and whether the frame
/// was a page at all. The first record of the first page is the bulb itself.
pub fn mesh_page(frame: &Frame) -> Option<Vec<Light>> {
    let data = frame.payload();
    if data.first() != Some(&BOUND) || data.get(5..7)? != [0xf9, 0x52] {
        return None;
    }
    let end = data[1..].iter().position(|byte| *byte == BOUND)? + 1;
    let inner = &data[1..end];
    let mut at = 14;
    if *inner.get(at)? == 0 {
        at += 1;
    }
    let mut lights = Vec::new();
    while let Some(record) = inner.get(at..at + 24) {
        if record[0] != 0 {
            lights.push(Light {
                id: record[0],
                kind: record[2],
                on: record[8] != 0,
                brightness: if record[8] == 0 { 0 } else { record[12] },
                temperature: record[16],
                rgb: (record[20], record[21], record[22]),
            });
        }
        at += 24;
    }
    Some(lights)
}

/// `bytes` as spaced hex, for logs.
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    // A power-on a real app sent through a real bulb, from
    // references/protocols-wifi/cync-lan/docs/mesh_opcodes.md. That node used sub id
    // 0x80 and a non-zero outer msg id, so the test builds the same bytes by hand.
    const CAPTURED_ON: [u8; 36] = [
        0x73, 0x00, 0x00, 0x00, 0x1f, 0x10, 0xd0, 0x97, 0x8b, 0x49, 0x41, 0x00, 0x7e, 0x06, 0x00,
        0x00, 0x00, 0xf8, 0xd0, 0x0d, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x80, 0xd0, 0x11,
        0x02, 0x01, 0x00, 0x00, 0x56, 0x7e,
    ];

    #[test]
    fn a_power_on_matches_the_real_capture() {
        let (op, data) = Command::Power(true).mesh();
        let mut payload = vec![0x11, 0x02];
        payload.extend_from_slice(&data);
        let inner = control_inner(0x06, 0x0f, 0x80, op, &payload);
        let frame = outer(MESH, [0x10, 0xd0, 0x97, 0x8b], [0x49, 0x41, 0x00], &inner);
        assert_eq!(frame, CAPTURED_ON);
    }

    #[test]
    fn a_frame_that_arrives_in_pieces_is_read_once() {
        let mut frames = Frames::default();
        frames.push(&CAPTURED_ON[..3]);
        assert_eq!(frames.take(), Ok(None));
        frames.push(&CAPTURED_ON[3..20]);
        assert_eq!(frames.take(), Ok(None));
        frames.push(&CAPTURED_ON[20..]);
        frames.push(&ping_ack());
        let first = frames.take().expect("ok").expect("frame");
        assert_eq!(first.raw, CAPTURED_ON);
        assert_eq!(first.kind(), MESH);
        assert_eq!(first.queue_id(), Some([0x10, 0xd0, 0x97, 0x8b]));
        assert_eq!(first.msg_id(), Some([0x49, 0x41, 0x00]));
        let second = frames.take().expect("ok").expect("frame");
        assert_eq!(second.kind(), 0xd8);
        assert_eq!(frames.take(), Ok(None));
    }

    #[test]
    fn an_absurd_length_is_an_error_not_a_wait() {
        let mut frames = Frames::default();
        frames.push(&[0x73, 0, 0, 0xff, 0xff]);
        assert!(frames.take().is_err());
    }

    #[test]
    fn the_auth_frame_keeps_its_queue_id_one_byte_later() {
        let mut raw = vec![0x23, 0, 0, 0, 0x1a, 0x03, 0x39, 0x87, 0xc8, 0x57];
        raw.resize(31, 0);
        let frame = Frame { raw };
        assert_eq!(frame.queue_id(), Some([0x39, 0x87, 0xc8, 0x57]));
    }

    #[test]
    fn the_acks_repeat_what_the_reference_server_repeats() {
        assert_eq!(auth_ack(), [0x28, 0, 0, 0, 2, 0, 0]);
        assert_eq!(status_ack([1, 1, 6]), [0x48, 0, 0, 0, 3, 1, 1, 0]);
        assert_eq!(
            mesh_ack([1, 2, 3, 4], [5, 6, 7]),
            [0x78, 0, 0, 0, 7, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(
            self_status_ack([0, 0x5e, 0]),
            [0x88, 0, 0, 0, 3, 0, 0x5e, 0]
        );
        assert_eq!(
            control_request([1, 2, 3, 4], [9, 9, 0]),
            [0xa3, 0, 0, 0, 7, 1, 2, 3, 4, 9, 9, 0]
        );
    }

    #[test]
    fn the_mesh_info_request_has_the_length_it_declares() {
        let frame = mesh_info_request([1, 2, 3, 4]);
        assert_eq!(usize::from(frame[4]) + 5, frame.len());
    }

    #[test]
    fn every_command_declares_the_length_the_app_computes() {
        for command in [
            Command::Power(false),
            Command::Brightness(55),
            Command::White(30),
            Command::Rgb(1, 2, 3),
            Command::Effect(1, 3, 0xda),
        ] {
            let frame = command.frame([1, 2, 3, 4], 9, 1);
            assert_eq!(usize::from(frame[4]) + 5, frame.len());
            let inner = &frame[12..];
            assert_eq!(inner[0], BOUND);
            assert_eq!(inner[inner.len() - 1], BOUND);
            // cmd code counts every byte after the 8-byte header.
            let cmd = usize::from(inner[7]);
            assert_eq!(cmd, inner.len() - 1 - 8 - 2, "{command:?}");
            let sum = inner[6..inner.len() - 2]
                .iter()
                .fold(0u8, |sum, byte| sum.wrapping_add(*byte));
            assert_eq!(inner[inner.len() - 2], sum, "{command:?}");
        }
    }

    #[test]
    fn a_colour_and_a_white_use_the_two_forms_the_app_does() {
        assert_eq!(
            Command::Rgb(10, 20, 30).mesh(),
            (0xf0, vec![1, 0xff, 0xfe, 10, 20, 30])
        );
        assert_eq!(
            Command::White(40).mesh(),
            (0xf0, vec![1, 0xff, 40, 0, 0, 0])
        );
        assert_eq!(Command::Brightness(200).mesh().1[1], 100);
    }

    #[test]
    fn effects_are_found_by_name_without_regard_to_case() {
        assert_eq!(effect("Fireworks"), Some(Command::Effect(1, 3, 0xda)));
        assert_eq!(effect("reveal"), Some(Command::Effect(3, 0, 0)));
        assert_eq!(effect("nope"), None);
    }

    // The node list a real plug sent, from the reference's debugging notes: four
    // 24-byte records after a 14-byte head, the first being the plug itself.
    fn captured_page() -> Frame {
        let mut inner = vec![
            0x7e, 0x1f, 0x00, 0x00, 0x00, 0xf9, 0x52, 0x66, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04,
            0x00,
        ];
        let records: [[u8; 24]; 4] = [
            [
                0x05, 0x00, 0x44, 0x01, 0x00, 0x00, 0x44, 0x01, 0x00, 0x00, 0x00, 0x00, 0x64, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
            [
                0x07, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x64, 0x00,
                0x00, 0x00, 0x64, 0, 0, 0, 0, 0, 0, 0,
            ],
            [
                0x03, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x32, 0, 0, 0, 0, 0, 0, 0,
            ],
            [
                0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x32, 0, 0, 0, 0, 0, 0, 0xf2,
            ],
        ];
        // The first byte after the head is the 15th of the inner struct; the head above
        // already carries the leading boundary, so the records follow directly.
        for record in records {
            inner.extend_from_slice(&record);
        }
        inner.push(BOUND);
        Frame {
            raw: outer(MESH, [0x2d, 0xe4, 0xb5, 0xd2], [0, 0, 0], &inner),
        }
    }

    #[test]
    fn a_real_node_list_page_reads_four_nodes_and_the_first_is_the_bulb() {
        let page = mesh_page(&captured_page()).expect("a page");
        let ids: Vec<u8> = page.iter().map(|light| light.id).collect();
        assert_eq!(ids, [5, 7, 3, 2]);
        // The plug reports its own device type, and only for itself.
        assert_eq!(page[0].kind, 0x44);
        assert!(!page[0].on);
        assert_eq!(
            page[0].brightness, 0,
            "off reads as zero whatever the byte says"
        );
        assert!(page[1].on);
        assert_eq!(page[1].brightness, 100);
        assert_eq!(page[1].temperature, 100);
        assert_eq!(page[2].temperature, 50);
        let not_a_page = Frame {
            raw: outer(
                MESH,
                [1, 2, 3, 4],
                [0, 0, 0],
                &[BOUND, 0x1f, 0, 0, 0, 0xfa, 0xdb, 0x13],
            ),
        };
        assert!(mesh_page(&not_a_page).is_none());
    }

    #[test]
    fn a_broadcast_status_yields_one_light_per_record() {
        // Two 19-byte records after a 12-byte head, from the reference notes.
        let mut raw = vec![
            0x43, 0, 0, 0, 0x2d, 0x16, 0xb0, 0x56, 0xfc, 0x01, 0x01, 0x06,
        ];
        raw.extend_from_slice(&[
            0x05, 0x00, 0x10, 0x0b, 0x01, 0x64, 0x0e, 0xff, 0xff, 0xff, 0x01, 0x00, 0x0b, 0, 0, 0,
            0, 0, 0,
        ]);
        raw.extend_from_slice(&[
            0x06, 0x00, 0x10, 0x08, 0x00, 0x00, 0xfe, 0x00, 0x00, 0xf0, 0x01, 0x14, 0x0b, 0, 0, 0,
            0, 0, 0,
        ]);
        let lights = broadcast(&Frame { raw });
        assert_eq!(lights.len(), 2);
        assert_eq!(lights[0].id, 0x0b);
        assert!(lights[0].on);
        assert_eq!(lights[0].brightness, 100);
        assert!(!lights[0].colour());
        assert_eq!(lights[1].id, 0x08);
        assert!(!lights[1].on);
        assert!(lights[1].colour());
        assert_eq!(lights[1].rgb, (0, 0, 0xf0));
    }
}
