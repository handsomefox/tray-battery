//! `HyperX` headsets and mice.

use super::Device;
use crate::hid::Usage;

mod cloud_alpha_2_wireless;
mod cloud_alpha_wireless;
mod cloud_flight_2_wireless;
mod cloud_ii_core_wireless;
mod cloud_ii_wireless;
mod cloud_iii_s_wireless;
mod cloud_iii_wireless;
mod pulsefire_haste;
mod pulsefire_haste_2;

/// HP's vendor ID. `HyperX` belongs to HP.
const VENDOR: u16 = 0x03f0;

/// Where several headsets take requests.
const COMMANDS: Usage = Usage {
    page: 0xff13,
    id: 1,
};

pub(super) const DEVICES: &[Device] = &[
    cloud_iii_wireless::DEVICE,
    cloud_iii_s_wireless::DEVICE,
    cloud_ii_wireless::DEVICE,
    cloud_ii_core_wireless::DEVICE,
    cloud_alpha_wireless::DEVICE,
    cloud_alpha_2_wireless::DEVICE,
    cloud_flight_2_wireless::DEVICE,
    cloud_iii_s_wireless::STINGER_3,
    pulsefire_haste::DEVICE,
    pulsefire_haste_2::DEVICE,
    pulsefire_haste_2::MINI,
    pulsefire_haste_2::CORE,
];
