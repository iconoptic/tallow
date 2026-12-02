//! Host-testable logic for the desk unit.
//!
//! The ESP-IDF binary is `firmware/desk`. This crate has no ESP dependency.

#![forbid(unsafe_code)]

pub mod buttons;
pub mod layout;
pub mod policy;
pub mod request;
pub mod status;
pub mod util;

/// Crate name, so the firmware binary links this library.
pub const CRATE: &str = "tallow-desk-core";

#[cfg(test)]
mod tests {
    #[test]
    fn the_library_builds_on_the_host() {
        assert_eq!(super::CRATE, "tallow-desk-core");
    }
}
