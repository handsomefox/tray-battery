//! Logitech mice, keyboards, and headsets. Most of them speak HID++.

mod astro_a50;
mod battery;
mod centurion;
mod headsets;
mod hidpp;
pub(super) mod receiver;

pub(super) use headsets::HEADSETS;

const VENDOR: u16 = 0x046d;
