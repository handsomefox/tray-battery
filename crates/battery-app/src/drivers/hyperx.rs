//! `HyperX` headsets.

use super::Device;

mod cloud_iii_wireless;

/// HP's vendor ID. `HyperX` belongs to HP.
const VENDOR: u16 = 0x03f0;

pub(super) const DEVICES: &[Device] = &[cloud_iii_wireless::DEVICE];
