//! Razer mice and keyboards.

mod keyboards;
mod mice;
mod protocol;
pub(super) mod shared_receiver;

const VENDOR: u16 = 0x1532;

pub(super) use keyboards::KEYBOARDS;
pub(super) use mice::MICE;
