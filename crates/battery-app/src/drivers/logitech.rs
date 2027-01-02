//! Logitech mice, keyboards, and headsets, which all speak HID++.

mod battery;
mod headsets;
mod hidpp;
pub(super) mod receiver;

pub(super) use headsets::HEADSETS;

const VENDOR: u16 = 0x046d;
