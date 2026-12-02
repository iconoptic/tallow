//! Desk firmware for the XIAO ESP32-S3.
//!
//! This image prints its name and the free heap, then waits. The station,
//! the display, and the status server are later tasks.

#![warn(clippy::undocumented_unsafe_blocks)]

use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::sys;

const _: &str = tallow_desk_core::CRATE;

fn main() {
    // SAFETY: esp_get_free_heap_size reads the IDF heap and returns a count.
    // It takes no pointer and returns no reference. The main task is the
    // documented caller once the runtime is up, which it is before main.
    let heap = unsafe { sys::esp_get_free_heap_size() };
    println!("tallow-desk heap {heap}");
    loop {
        FreeRtos::delay_ms(1000);
    }
}
