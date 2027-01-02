//! `HyperX` headsets.

use super::Device;

mod cloud_flight_2_wireless;
mod cloud_ii_core_wireless;
mod cloud_iii_wireless;

/// HP's vendor ID. `HyperX` belongs to HP.
const VENDOR: u16 = 0x03f0;

pub(super) const DEVICES: &[Device] = &[
    cloud_iii_wireless::DEVICE,
    cloud_ii_core_wireless::DEVICE,
    cloud_flight_2_wireless::DEVICE,
];
