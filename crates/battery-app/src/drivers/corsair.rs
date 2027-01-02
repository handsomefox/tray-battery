//! Corsair headsets, mice, and keyboards.

mod bragi;
mod headsets;
mod keyboards;
mod mice;
pub(super) mod receiver;
mod void;

const VENDOR: u16 = 0x1b1c;

pub(super) use headsets::HEADSETS;
pub(super) use keyboards::KEYBOARDS;
pub(super) use mice::MICE;
