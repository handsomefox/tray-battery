//! ASUS ROG mice, keyboards, and headsets.
//!
//! The IDs and the offsets in the reports come from
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

mod headsets;
mod keyboards;
mod mice;
pub(super) mod omni_receiver;
mod protocol;

const VENDOR: u16 = 0x0b05;

pub(super) use headsets::HEADSETS;
pub(super) use keyboards::KEYBOARDS;
pub(super) use mice::MICE;
