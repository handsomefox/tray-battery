//! `SteelSeries` headsets and mice.

mod headsets;
mod mice;

const VENDOR: u16 = 0x1038;

pub(super) use headsets::HEADSETS;
pub(super) use mice::MICE;
