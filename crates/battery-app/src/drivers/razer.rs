//! Razer mice.

use super::Device;

mod mouse;
mod viper_v3_pro;

const VENDOR: u16 = 0x1532;

pub(super) const DEVICES: &[Device] = &[viper_v3_pro::DEVICE];
