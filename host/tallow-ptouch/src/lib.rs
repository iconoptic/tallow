//! Raster jobs for the Brother PT-D600.
//!
//! The printer's PC path is a 128-pin, 180 dpi raster plus a full cut. High
//! resolution is 180×360: the same pins, each line sent twice, with the
//! advanced-mode high-resolution bit set. This crate builds those bytes. It
//! opens no USB device.
//!
//! The sequence is the PT-P710BT family, which is what a D600 accepts: raster
//! mode `ESC i a`, auto-cut in `ESC i K`, PackBits, then `ESC i z` with the
//! media flags. A non-zero error status builds no job.

mod font;

/// Pins across the print head.
pub const HEAD_PINS: usize = 128;
/// Bytes in one uncompressed raster line.
pub const LINE_BYTES: usize = HEAD_PINS / 8;
/// Longest label this crate will build, in feed columns at 180 dpi.
pub const MAX_COLUMNS: usize = 2000;

const LEAD: usize = 12;
const TAIL: usize = 16;
/// `ESC i K` bit 3: feed and cut after the label, no chain.
const AUTO_CUT: u8 = 0x08;
/// `ESC i K` bit 6: 180×360. Each line is also sent twice.
const HIGH_RESOLUTION: u8 = 0x40;

/// One raster line across the head. Bit 7 of byte 0 is pin 0, the top of the tape.
pub type Line = [u8; LINE_BYTES];

/// Why a status or a job was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Fewer than 32 bytes came back.
    ShortStatus,
    /// The header is not a Brother status packet.
    NotStatus,
    /// The printer reported an error. No raster is built.
    Printer { code: u16 },
    /// The status named a width this head does not print.
    UnknownTape(u8),
    /// The status reported no tape width.
    NoTape,
    /// The text was empty, or the image had no pixels.
    Empty,
    /// The label would be longer than [`MAX_COLUMNS`].
    TooLong,
    /// The face has no glyph for this character.
    BadChar(char),
    /// The gray buffer does not match its width and height.
    BadImage,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::ShortStatus => write!(f, "the printer status was short"),
            Error::NotStatus => write!(f, "the printer status was not a status"),
            Error::Printer { code } => match error_name(*code) {
                Some(name) => write!(f, "{name} ({code:#06x})"),
                None => write!(f, "printer error {code:#06x}"),
            },
            Error::UnknownTape(mm) => write!(f, "tape width {mm} mm is not a PT-D600 tape"),
            Error::NoTape => write!(f, "no tape width reported"),
            Error::Empty => write!(f, "nothing to print"),
            Error::TooLong => write!(f, "that label is too long"),
            Error::BadChar(ch) => write!(f, "no glyph for {ch:?}"),
            Error::BadImage => write!(f, "the image is empty or the wrong size"),
        }
    }
}

impl std::error::Error for Error {}

/// What the 32-byte status says about the cassette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    pub error: u16,
    pub media_width_mm: u8,
    pub media_type: u8,
    pub media_length_mm: u8,
    pub status_type: u8,
}

impl Status {
    /// Parse a 32-byte status. The first two bytes are the Brother mark and the size.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < 32 {
            return Err(Error::ShortStatus);
        }
        if bytes[0] != 0x80 || bytes[1] != 0x20 {
            return Err(Error::NotStatus);
        }
        Ok(Self {
            error: u16::from_le_bytes([bytes[8], bytes[9]]),
            media_width_mm: bytes[10],
            media_type: bytes[11],
            media_length_mm: bytes[17],
            status_type: bytes[18],
        })
    }

    /// Printable pins for this cassette, centered later on the 128-pin head.
    pub fn pins(&self) -> Result<usize, Error> {
        pins_for_width(self.media_width_mm)
    }

    pub fn media_type_name(&self) -> &'static str {
        match self.media_type {
            0x00 => "none",
            0x01 => "laminated",
            0x02 => "non-laminated",
            0x03 => "fabric",
            0x04 => "heat-shrink",
            0x09 => "heat-shrink",
            0x0a => "flexible id",
            0xff => "incompatible",
            _ => "other",
        }
    }

    pub fn error_name(&self) -> Option<&'static str> {
        if self.error == 0 {
            None
        } else {
            error_name(self.error).or(Some("printer error"))
        }
    }
}

/// Pins across the tape at 180 dpi. `4` is the 3.5 mm cassette.
pub fn pins_for_width(mm: u8) -> Result<usize, Error> {
    match mm {
        0 => Err(Error::NoTape),
        4 => Ok(24),
        6 => Ok(32),
        9 => Ok(52),
        12 => Ok(76),
        18 => Ok(120),
        24 => Ok(128),
        other => Err(Error::UnknownTape(other)),
    }
}

fn error_name(code: u16) -> Option<&'static str> {
    match code {
        0x0001 => Some("no media"),
        0x0002 => Some("end of media"),
        0x0004 => Some("cutter jam"),
        0x0008 => Some("weak batteries"),
        0x0010 => Some("printer in use"),
        0x0040 => Some("high-voltage adapter"),
        0x0080 => Some("fan"),
        0x0100 => Some("wrong media"),
        _ => None,
    }
}

/// The three bytes that ask for a status packet.
pub fn status_request() -> [u8; 3] {
    [0x1b, 0x69, 0x53]
}

/// One line of text, scaled to the cassette and padded so the cut does not clip it.
pub fn text_lines(text: &str, tape_mm: u8) -> Result<Vec<Line>, Error> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::Empty);
    }
    let pins = pins_for_width(tape_mm)?;
    let scale = ((pins.saturating_sub(4)) / 7).max(1);
    let mut columns: Vec<[bool; 7]> = Vec::new();
    for ch in text.chars() {
        let glyph = font::glyph(ch).ok_or(Error::BadChar(ch))?;
        for col in 0..5 {
            let mut bits = [false; 7];
            for (row, bits_row) in glyph.iter().enumerate() {
                bits[row] = bits_row & (0b10000 >> col) != 0;
            }
            for _ in 0..scale {
                columns.push(bits);
            }
        }
        for _ in 0..scale {
            columns.push([false; 7]);
        }
    }
    let mut lines = Vec::with_capacity(LEAD + columns.len() + TAIL);
    for _ in 0..LEAD {
        lines.push(blank());
    }
    let top = band_top(pins) + (pins - 7 * scale) / 2;
    for bits in &columns {
        let mut line = blank();
        for (row, on) in bits.iter().enumerate() {
            if *on {
                for step in 0..scale {
                    set_pin(&mut line, top + row * scale + step);
                }
            }
        }
        lines.push(line);
    }
    for _ in 0..TAIL {
        lines.push(blank());
    }
    if lines.len() > MAX_COLUMNS {
        return Err(Error::TooLong);
    }
    Ok(lines)
}

/// Dither a row-major gray image onto the tape.
///
/// `gray` is one byte per pixel, `0` black and `255` white. The image's height
/// runs across the tape and its width runs along the feed. It is scaled so the
/// height matches the cassette, then Floyd-Steinberg dithered to the head.
pub fn image_lines(
    gray: &[u8],
    width: usize,
    height: usize,
    tape_mm: u8,
) -> Result<Vec<Line>, Error> {
    if width == 0 || height == 0 || gray.len() != width.saturating_mul(height) {
        return Err(Error::BadImage);
    }
    let pins = pins_for_width(tape_mm)?;
    let dest_h = pins;
    let dest_w_full = (width as u64).saturating_mul(dest_h as u64) / height as u64;
    if dest_w_full == 0 {
        return Err(Error::Empty);
    }
    if dest_w_full > MAX_COLUMNS as u64 {
        return Err(Error::TooLong);
    }
    let dest_w = dest_w_full as usize;
    let mut samples = vec![0i32; dest_w * dest_h];
    for y in 0..dest_h {
        let src_y = y * height / dest_h;
        for x in 0..dest_w {
            let src_x = x * width / dest_w;
            samples[y * dest_w + x] = i32::from(gray[src_y * width + src_x]);
        }
    }
    let mut ink = vec![false; dest_w * dest_h];
    for y in 0..dest_h {
        for x in 0..dest_w {
            let index = y * dest_w + x;
            let old = samples[index];
            let new = if old < 128 { 0 } else { 255 };
            ink[index] = new == 0;
            let err = old - new;
            spread(&mut samples, dest_w, dest_h, x, y, err);
        }
    }
    let top = band_top(pins);
    let mut lines = Vec::with_capacity(LEAD + dest_w + TAIL);
    for _ in 0..LEAD {
        lines.push(blank());
    }
    for x in 0..dest_w {
        let mut line = blank();
        for y in 0..dest_h {
            if ink[y * dest_w + x] {
                set_pin(&mut line, top + y);
            }
        }
        lines.push(line);
    }
    for _ in 0..TAIL {
        lines.push(blank());
    }
    Ok(lines)
}

fn spread(samples: &mut [i32], width: usize, height: usize, x: usize, y: usize, err: i32) {
    let apply = |samples: &mut [i32], x: usize, y: usize, num: i32| {
        if x < width && y < height {
            let index = y * width + x;
            samples[index] = (samples[index] + err * num / 16).clamp(0, 255);
        }
    };
    apply(samples, x + 1, y, 7);
    if x > 0 {
        apply(samples, x - 1, y + 1, 3);
    }
    apply(samples, x, y + 1, 5);
    apply(samples, x + 1, y + 1, 1);
}

/// The bytes of one print, ending in a full cut.
///
/// `high_resolution` sets `ESC i K` bit 6 and sends every line twice. A status
/// whose error byte is not zero returns [`Error::Printer`] and no bytes.
pub fn job(status: &Status, lines: &[Line], high_resolution: bool) -> Result<Vec<u8>, Error> {
    if status.error != 0 {
        return Err(Error::Printer { code: status.error });
    }
    if lines.is_empty() {
        return Err(Error::Empty);
    }
    let _pins = status.pins()?;
    let raster_lines = if high_resolution {
        lines.len().saturating_mul(2)
    } else {
        lines.len()
    };
    if raster_lines > MAX_COLUMNS.saturating_mul(2) {
        return Err(Error::TooLong);
    }
    let mut out = Vec::with_capacity(128 + raster_lines * (4 + LINE_BYTES));
    out.extend(std::iter::repeat_n(0u8, 100));
    out.extend_from_slice(&[0x1b, 0x40]);
    out.extend_from_slice(&[0x1b, 0x69, 0x61, 0x01]);
    let mut mode = AUTO_CUT;
    if high_resolution {
        mode |= HIGH_RESOLUTION;
    }
    out.extend_from_slice(&[0x1b, 0x69, 0x4b, mode]);
    out.extend_from_slice(&[0x4d, 0x02]);
    out.extend_from_slice(&info(status, raster_lines as u32));
    for line in lines {
        push_packbits(&mut out, line);
        if high_resolution {
            push_packbits(&mut out, line);
        }
    }
    out.push(0x1a);
    Ok(out)
}

fn info(status: &Status, raster_lines: u32) -> [u8; 13] {
    let mut cmd = [0u8; 13];
    cmd[0] = 0x1b;
    cmd[1] = 0x69;
    cmd[2] = 0x7a;
    cmd[3] = 0x86;
    cmd[4] = status.media_type;
    cmd[5] = status.media_width_mm;
    cmd[7..11].copy_from_slice(&raster_lines.to_le_bytes());
    cmd
}

fn push_packbits(out: &mut Vec<u8>, line: &Line) {
    // One literal PackBits run of the 16 head bytes.
    out.push(0x47);
    out.push((LINE_BYTES + 1) as u8);
    out.push(0x00);
    out.push((LINE_BYTES - 1) as u8);
    out.extend_from_slice(line);
}

fn blank() -> Line {
    [0; LINE_BYTES]
}

fn band_top(pins: usize) -> usize {
    (HEAD_PINS - pins) / 2
}

fn set_pin(line: &mut Line, pin: usize) {
    if pin < HEAD_PINS {
        line[pin / 8] |= 0x80 >> (pin % 8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean() -> Status {
        Status {
            error: 0,
            media_width_mm: 12,
            media_type: 0x01,
            media_length_mm: 0,
            status_type: 0,
        }
    }

    #[test]
    fn a_real_status_is_twelve_millimetre_laminated_tape() {
        let raw = hex("802042306a30000000000c010000000000000000000000000108000000000000");
        let status = Status::parse(&raw).unwrap();
        assert_eq!(status.error, 0);
        assert_eq!(status.media_width_mm, 12);
        assert_eq!(status.media_type, 0x01);
        assert_eq!(status.media_type_name(), "laminated");
        assert_eq!(status.pins().unwrap(), 76);
        assert!(status.error_name().is_none());
    }

    #[test]
    fn a_wrong_media_status_names_the_error() {
        let raw = hex("802042306a30000000010c010000000000000200000000000108000000000000");
        let status = Status::parse(&raw).unwrap();
        assert_eq!(status.error, 0x0100);
        assert_eq!(status.status_type, 0x02);
        assert_eq!(status.error_name(), Some("wrong media"));
        let err = job(&status, &[blank()], false).unwrap_err();
        assert_eq!(err, Error::Printer { code: 0x0100 });
    }

    #[test]
    fn a_twelve_millimetre_job_carries_the_media_header_and_one_packbits_line() {
        let line = blank();
        let bytes = job(&clean(), &[line], false).unwrap();
        assert_eq!(&bytes[..100], &[0u8; 100]);
        let header = &bytes[100..];
        assert_eq!(&header[..2], &[0x1b, 0x40]);
        assert_eq!(&header[2..6], &[0x1b, 0x69, 0x61, 0x01]);
        assert_eq!(&header[6..10], &[0x1b, 0x69, 0x4b, AUTO_CUT]);
        assert_eq!(&header[10..12], &[0x4d, 0x02]);
        assert_eq!(
            &header[12..25],
            &[0x1b, 0x69, 0x7a, 0x86, 0x01, 12, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&header[25..29], &[0x47, 17, 0x00, 15]);
        assert_eq!(&header[29..45], &[0u8; 16]);
        assert_eq!(*header.last().unwrap(), 0x1a);
    }

    #[test]
    fn high_resolution_doubles_the_line_and_sets_the_mode_bit() {
        let mut line = blank();
        set_pin(&mut line, 40);
        let bytes = job(&clean(), &[line], true).unwrap();
        let mode = bytes
            .windows(4)
            .find(|w| w[0] == 0x1b && w[1] == 0x69 && w[2] == 0x4b);
        assert_eq!(
            mode,
            Some(&[0x1b, 0x69, 0x4b, AUTO_CUT | HIGH_RESOLUTION][..])
        );
        let info = bytes
            .windows(13)
            .find(|w| w[0] == 0x1b && w[1] == 0x69 && w[2] == 0x7a)
            .unwrap();
        assert_eq!(&info[7..11], &2u32.to_le_bytes());
        let packets: Vec<_> = bytes
            .windows(4 + LINE_BYTES)
            .filter(|w| w[0] == 0x47)
            .collect();
        assert_eq!(packets.len(), 2);
        assert_eq!(packets[0], packets[1]);
    }

    #[test]
    fn text_puts_ink_inside_the_twelve_millimetre_band() {
        let lines = text_lines("T", 12).unwrap();
        assert!(lines.len() > LEAD + TAIL);
        let top = band_top(76);
        let mut ink = false;
        for line in &lines {
            for pin in 0..HEAD_PINS {
                let on = line[pin / 8] & (0x80 >> (pin % 8)) != 0;
                if on {
                    assert!(
                        (top..top + 76).contains(&pin),
                        "pin {pin} is outside the tape"
                    );
                    ink = true;
                }
            }
        }
        assert!(ink);
    }

    #[test]
    fn a_black_pixel_dithers_to_ink_and_a_white_one_does_not() {
        let black = image_lines(&[0], 1, 1, 12).unwrap();
        let white = image_lines(&[255], 1, 1, 12).unwrap();
        assert!(black.iter().any(|line| line.iter().any(|byte| *byte != 0)));
        assert!(white.iter().all(|line| line.iter().all(|byte| *byte == 0)));
    }

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }
}
