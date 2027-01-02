//! Sony headsets and `PlayStation` controllers.

use super::Device;

mod controller;
mod dualsense;
mod dualsense_edge;
mod dualshock_4;
mod inzone_buds;
mod inzone_h5;
mod inzone_h9_ii;

const VENDOR: u16 = 0x054c;

pub(super) const DEVICES: &[Device] = &[
    inzone_h9_ii::DEVICE,
    inzone_h5::DEVICE,
    inzone_buds::DEVICE,
    dualsense::DEVICE,
    dualsense_edge::DEVICE,
    dualshock_4::DEVICE,
];
