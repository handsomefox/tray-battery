//! Razer mice, keyboards, and headsets.

use super::Device;

mod blackshark_v2_pro;
mod blackshark_v3;
mod blackshark_v3_x;
mod keyboards;
mod mice;
mod protocol;
pub(super) mod shared_receiver;

const VENDOR: u16 = 0x1532;

pub(super) use keyboards::KEYBOARDS;
pub(super) use mice::MICE;

pub(super) const HEADSETS: &[Device] = &[
    blackshark_v2_pro::DEVICE,
    blackshark_v3::DEVICE,
    blackshark_v3::PRO,
    blackshark_v3_x::DEVICE,
    blackshark_v2_pro::BARRACUDA_X,
];
