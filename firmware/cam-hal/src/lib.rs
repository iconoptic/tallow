//! OV3660 on the Keyestudio MB0200, through Espressif's esp32-camera.
//!
//! Pins and frame settings are in docs/devices/keyestudio-mb0200-s3-cam.md
//! (Pins). BOARD_ESP32S3_WROOM is the wrong pick: its PWDN on IO38 is the SD
//! card's CMD on this board, so the pins are written out here.
//!
//! Frames are JPEG, with both frame buffers in PSRAM. `init` is 800×600
//! (SVGA) at quality 12. `open` selects that size or VGA. Each `Frame`
//! returns its buffer to the driver when it is dropped.
//!
//! The binary that depends on this crate declares the `esp32-camera` component.
//! `esp-idf-sys` generates the `camera` module from that binary's bindings header.

#![warn(clippy::undocumented_unsafe_blocks)]

use core::marker::PhantomData;
use core::slice;

use esp_idf_svc::sys::{camera as cam, esp, EspError};

// Y2..Y9 on the board are D0..D7 in the driver.
const PIN_XCLK: i32 = 15;
const PIN_SIOD: i32 = 4;
const PIN_SIOC: i32 = 5;
const PIN_D0: i32 = 11;
const PIN_D1: i32 = 9;
const PIN_D2: i32 = 8;
const PIN_D3: i32 = 10;
const PIN_D4: i32 = 12;
const PIN_D5: i32 = 18;
const PIN_D6: i32 = 17;
const PIN_D7: i32 = 16;
const PIN_VSYNC: i32 = 6;
const PIN_HREF: i32 = 7;
const PIN_PCLK: i32 = 13;

/// Output size for `Camera::open`. `init` is SVGA.
#[derive(Clone, Copy)]
pub enum FrameSize {
    /// 640×480.
    Vga,
    /// 800×600.
    Svga,
}

impl FrameSize {
    /// Short name for a log line.
    pub fn name(self) -> &'static str {
        match self {
            FrameSize::Vga => "vga",
            FrameSize::Svga => "svga",
        }
    }
}

/// The camera driver is global: call `init` or `open` once, then take frames from it.
pub struct Camera;

impl Camera {
    /// Starts the sensor at SVGA, quality 12. Same settings the station image uses.
    pub fn init() -> Result<Self, EspError> {
        Self::open(FrameSize::Svga, 12)
    }

    /// Starts the sensor, XCLK, and the frame buffers.
    ///
    /// `jpeg_quality` is the esp32-camera scale, 0–63, and a lower number is
    /// a larger JPEG. Auto exposure and auto gain stay at the driver default:
    /// this HAL does not call `set_exposure_ctrl` or `set_gain_ctrl`.
    pub fn open(size: FrameSize, jpeg_quality: i32) -> Result<Self, EspError> {
        let frame_size = match size {
            FrameSize::Vga => cam::framesize_t_FRAMESIZE_VGA,
            FrameSize::Svga => cam::framesize_t_FRAMESIZE_SVGA,
        };
        let config = cam::camera_config_t {
            pin_pwdn: -1,
            pin_reset: -1,
            pin_xclk: PIN_XCLK,
            __bindgen_anon_1: cam::camera_config_t__bindgen_ty_1 {
                pin_sccb_sda: PIN_SIOD,
            },
            __bindgen_anon_2: cam::camera_config_t__bindgen_ty_2 {
                pin_sccb_scl: PIN_SIOC,
            },
            pin_d7: PIN_D7,
            pin_d6: PIN_D6,
            pin_d5: PIN_D5,
            pin_d4: PIN_D4,
            pin_d3: PIN_D3,
            pin_d2: PIN_D2,
            pin_d1: PIN_D1,
            pin_d0: PIN_D0,
            pin_vsync: PIN_VSYNC,
            pin_href: PIN_HREF,
            pin_pclk: PIN_PCLK,
            xclk_freq_hz: 20_000_000,
            ledc_timer: cam::ledc_timer_t_LEDC_TIMER_0,
            ledc_channel: cam::ledc_channel_t_LEDC_CHANNEL_0,
            pixel_format: cam::pixformat_t_PIXFORMAT_JPEG,
            frame_size,
            jpeg_quality,
            fb_count: 2,
            fb_location: cam::camera_fb_location_t_CAMERA_FB_IN_PSRAM,
            grab_mode: cam::camera_grab_mode_t_CAMERA_GRAB_LATEST,
            // Unused: the SCCB pins above are set, so the driver owns its own bus.
            sccb_i2c_port: -1,
        };
        // SAFETY: `config` is a complete camera_config_t that lives for this call.
        // esp_camera_init copies it (`s_saved_config = *config`) and keeps no
        // pointer to it. The driver is only started here, from the main task.
        esp!(unsafe { cam::esp_camera_init(&config) })?;
        Ok(Camera)
    }

    /// Takes the newest frame, or `None` if the driver has none ready.
    /// The `&mut self` borrow means at most one frame is out at a time.
    pub fn capture(&mut self) -> Option<Frame<'_>> {
        // SAFETY: esp_camera_fb_get takes no arguments. It returns null or a
        // buffer the driver holds until esp_camera_fb_return. The non-null
        // result is wrapped in a Frame, whose Drop returns it exactly once.
        let fb = unsafe { cam::esp_camera_fb_get() };
        if fb.is_null() {
            None
        } else {
            Some(Frame {
                fb,
                _camera: PhantomData,
            })
        }
    }
}

/// One captured frame. Dropping it returns the buffer to the driver, so an
/// early return or an error path cannot leak it.
pub struct Frame<'a> {
    fb: *mut cam::camera_fb_t,
    _camera: PhantomData<&'a mut Camera>,
}

impl Frame<'_> {
    /// The JPEG bytes. The slice borrows the frame, so it cannot outlive the buffer.
    pub fn jpeg(&self) -> &[u8] {
        // SAFETY: `fb` is non-null (checked in `capture`) and is not returned
        // until this Frame drops. The driver has written `len` bytes at `buf`.
        // A null `buf` is an empty frame, so it is not passed to from_raw_parts.
        unsafe {
            let fb = &*self.fb;
            if fb.buf.is_null() {
                &[]
            } else {
                slice::from_raw_parts(fb.buf, fb.len)
            }
        }
    }

    /// Width and height in pixels.
    pub fn size(&self) -> (usize, usize) {
        // SAFETY: same as `jpeg`. `fb` is valid while this Frame exists, and the
        // two fields are plain integers that the driver sets before handing it over.
        unsafe { ((*self.fb).width, (*self.fb).height) }
    }

    /// Microseconds since boot of the first DMA buffer of this frame.
    ///
    /// This is `camera_fb_t.timestamp`, a `timeval`. In esp32-camera 2.1.7 that
    /// struct has `buf`, `len`, `width`, `height`, `format`, and `timestamp`.
    /// It has no exposure field and no gain field.
    pub fn captured_us(&self) -> u64 {
        // SAFETY: same as `size`. The driver writes `timestamp` before it
        // hands the buffer over, and both members are plain integers.
        unsafe {
            let fb = &*self.fb;
            timeval_to_us(fb.timestamp.tv_sec, fb.timestamp.tv_usec)
        }
    }
}

/// `tv_sec` is seconds. `tv_usec` is the leftover microseconds, normally 0–999_999.
fn timeval_to_us(sec: i64, usec: i32) -> u64 {
    if sec < 0 {
        return 0;
    }
    let usec = i64::from(usec).clamp(0, 999_999);
    (sec as u64)
        .saturating_mul(1_000_000)
        .saturating_add(usec as u64)
}

impl Drop for Frame<'_> {
    fn drop(&mut self) {
        // SAFETY: `fb` came from esp_camera_fb_get and has not been returned,
        // because Frame is the only owner and this is its single drop. After this
        // call the pointer is not used again.
        unsafe { cam::esp_camera_fb_return(self.fb) };
    }
}
