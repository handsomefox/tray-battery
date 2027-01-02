//! Razer's wireless mice, which speak the same protocol.
//!
//! The IDs and the transactions are those of
//! [`OpenRazer`](https://github.com/openrazer/openrazer). The cable comes first
//! in each list, because a mouse on a cable keeps its receiver plugged in.

use super::VENDOR;
use super::protocol::{Razer, Transaction};
use crate::drivers::{Device, Kind, Source};
use crate::hid::{HardwareId, Usage};

const MOUSE: Razer = answering_to(Transaction::MOUSE);
const OLDER_MOUSE: Razer = answering_to(Transaction(0x3f));
const OLDEST_MOUSE: Razer = answering_to(Transaction(0xff));

const fn answering_to(transaction: Transaction) -> Razer {
    Razer {
        on_cable: transaction,
        on_receiver: transaction,
        usage: Some(Usage::MOUSE),
    }
}

const fn mouse(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Razer,
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Mouse,
        hardware,
        source: Source::Hid(driver),
    }
}

const fn usb(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const MICE: &[Device] = &[
    mouse(
        "viper-v3-pro",
        "Razer Viper V3 Pro",
        &[usb(0x00c0), receiver(0x00c1)],
        &MOUSE,
    ),
    mouse(
        "lancehead",
        "Razer Lancehead",
        &[usb(0x0059), receiver(0x005a)],
        &OLDER_MOUSE,
    ),
    mouse(
        "lancehead-wireless",
        "Razer Lancehead Wireless",
        &[usb(0x0070), receiver(0x006f)],
        &MOUSE,
    ),
    mouse(
        "mamba-2012",
        "Razer Mamba 2012",
        &[usb(0x0024), receiver(0x0025)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "mamba",
        "Razer Mamba",
        &[usb(0x0044), receiver(0x0045)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "mamba-wireless",
        "Razer Mamba Wireless",
        &[usb(0x0073), receiver(0x0072)],
        &OLDER_MOUSE,
    ),
    mouse(
        "ouroboros",
        "Razer Ouroboros",
        &[receiver(0x0032)],
        &OLDEST_MOUSE,
    ),
    mouse("atheris", "Razer Atheris", &[receiver(0x0062)], &MOUSE),
    mouse("orochi-v2", "Razer Orochi V2", &[receiver(0x0094)], &MOUSE),
    mouse(
        "orochi-v2-2026",
        "Razer Orochi V2 2026",
        &[receiver(0x00e0)],
        &MOUSE,
    ),
    mouse(
        "basilisk-x-hyperspeed",
        "Razer Basilisk X HyperSpeed",
        &[receiver(0x0083)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "basilisk-ultimate",
        "Razer Basilisk Ultimate",
        &[usb(0x0086), receiver(0x0088)],
        &MOUSE,
    ),
    mouse(
        "basilisk-v3-x-hyperspeed",
        "Razer Basilisk V3 X HyperSpeed",
        &[receiver(0x00b9)],
        &MOUSE,
    ),
    mouse(
        "basilisk-v3-pro",
        "Razer Basilisk V3 Pro",
        &[usb(0x00aa), receiver(0x00ab)],
        &MOUSE,
    ),
    mouse(
        "basilisk-v3-pro-35k",
        "Razer Basilisk V3 Pro 35K",
        &[usb(0x00cc), usb(0x00d6), receiver(0x00cd), receiver(0x00d7)],
        &MOUSE,
    ),
    mouse(
        "basilisk-mobile",
        "Razer Basilisk Mobile",
        &[usb(0x00d3), receiver(0x00d4)],
        &MOUSE,
    ),
    mouse(
        "cobra-hyperspeed",
        "Razer Cobra HyperSpeed",
        &[usb(0x00da), receiver(0x00db)],
        &MOUSE,
    ),
    mouse(
        "cobra-pro",
        "Razer Cobra Pro",
        &[usb(0x00af), receiver(0x00b0)],
        &MOUSE,
    ),
    mouse(
        "deathadder-v2-x-hyperspeed",
        "Razer DeathAdder V2 X HyperSpeed",
        &[receiver(0x009c)],
        &MOUSE,
    ),
    mouse(
        "deathadder-v2-pro",
        "Razer DeathAdder V2 Pro",
        &[usb(0x007c), receiver(0x007d)],
        &OLDER_MOUSE,
    ),
    mouse(
        "deathadder-v3-hyperspeed",
        "Razer DeathAdder V3 HyperSpeed",
        &[usb(0x00c4), receiver(0x00c5)],
        &MOUSE,
    ),
    mouse(
        "deathadder-v3-pro",
        "Razer DeathAdder V3 Pro",
        &[usb(0x00b6), usb(0x00c2), receiver(0x00b7), receiver(0x00c3)],
        &MOUSE,
    ),
    mouse(
        "deathadder-v4-pro",
        "Razer DeathAdder V4 Pro",
        &[usb(0x00be), receiver(0x00bf)],
        &MOUSE,
    ),
    mouse(
        "naga-epic",
        "Razer Naga Epic",
        &[receiver(0x001f)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "naga-epic-chroma",
        "Razer Naga Epic Chroma",
        &[usb(0x003e), receiver(0x003f)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "naga-pro",
        "Razer Naga Pro",
        &[usb(0x008f), receiver(0x0090)],
        &MOUSE,
    ),
    mouse(
        "naga-v2-hyperspeed",
        "Razer Naga V2 HyperSpeed",
        &[receiver(0x00b4)],
        &MOUSE,
    ),
    mouse(
        "naga-v2-pro",
        "Razer Naga V2 Pro",
        &[usb(0x00a7), receiver(0x00a8)],
        &MOUSE,
    ),
    mouse(
        "pro-click",
        "Razer Pro Click",
        &[usb(0x0080), receiver(0x0077)],
        &MOUSE,
    ),
    mouse(
        "pro-click-mini",
        "Razer Pro Click Mini",
        &[receiver(0x009a)],
        &MOUSE,
    ),
    mouse(
        "pro-click-v2",
        "Razer Pro Click V2",
        &[usb(0x00d0), receiver(0x00d1)],
        &MOUSE,
    ),
    mouse(
        "pro-click-v2-vertical",
        "Razer Pro Click V2 Vertical Edition",
        &[usb(0x00c7), receiver(0x00c8)],
        &MOUSE,
    ),
    mouse(
        "viper-ultimate",
        "Razer Viper Ultimate",
        &[usb(0x007a), receiver(0x007b)],
        &OLDEST_MOUSE,
    ),
    mouse(
        "viper-mini-signature-edition",
        "Razer Viper Mini Signature Edition",
        &[usb(0x009e), receiver(0x009f)],
        &MOUSE,
    ),
    mouse(
        "viper-v2-pro",
        "Razer Viper V2 Pro",
        &[usb(0x00a5), receiver(0x00a6)],
        &MOUSE,
    ),
    mouse(
        "viper-v3-hyperspeed",
        "Razer Viper V3 HyperSpeed",
        &[receiver(0x00b8)],
        &MOUSE,
    ),
    mouse(
        "viper-v3-pro-se",
        "Razer Viper V3 Pro SE",
        &[usb(0x00de), receiver(0x00df)],
        &MOUSE,
    ),
    mouse(
        "viper-v4-pro",
        "Razer Viper V4 Pro",
        &[usb(0x00e5), receiver(0x00e6)],
        &MOUSE,
    ),
    mouse(
        "hyperpolling-wireless-dongle",
        "Razer HyperPolling Wireless Dongle",
        &[receiver(0x00b3)],
        &MOUSE,
    ),
];
