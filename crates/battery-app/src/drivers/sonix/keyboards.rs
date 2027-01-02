//! Keyboards with a receiver that answers the `SONiX` battery request.
//!
//! The IDs come from
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).
//! An interface number is there where the vendor ID belongs to someone else, or
//! where two collections look alike.

use super::protocol::Sonix;
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const fn keyboard(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Keyboard,
        hardware,
        source: Source::Hid(&Sonix),
    }
}

pub(in crate::drivers) const KEYBOARDS: &[Device] = &[
    // Both come with the same receiver, which uses an ID of Apple.
    keyboard(
        "ajazz-ak820-max",
        "AJAZZ AK820 MAX or AULA F108 Pro",
        &[HardwareId::receiver(0x05ac, 0x024f).on_interface(3)],
    ),
    keyboard(
        "ajazz-ak820-pro",
        "AJAZZ AK820 Pro",
        &[HardwareId::receiver(0x0c45, 0xfdfd).on_interface(3)],
    ),
    keyboard(
        "ajazz-ak980-v2",
        "AJAZZ AK980 V2",
        &[HardwareId::receiver(0x0c45, 0xfefe).on_interface(3)],
    ),
    keyboard(
        "akko-gem-01",
        "Akko Gem 01 VIA",
        &[HardwareId::receiver(0x342d, 0xe4e3)],
    ),
    keyboard(
        "atk-a87-pro",
        "ATK A87 Pro",
        &[HardwareId::receiver(0x373b, 0x111f)],
    ),
    keyboard(
        "atk-a98-pro",
        "ATK A98 Pro",
        &[HardwareId::receiver(0x373b, 0x1151)],
    ),
    keyboard(
        "atk-yogo-75-pro",
        "ATK YOGO 75 Pro",
        &[HardwareId::receiver(0x373b, 0x11ff)],
    ),
    keyboard(
        "cidoo-qk61",
        "CIDOO QK61",
        &[HardwareId::receiver(0x36b0, 0x3035)],
    ),
    keyboard(
        "cidoo-qk75",
        "CIDOO QK75",
        &[HardwareId::receiver(0x36b0, 0x30cc)],
    ),
    keyboard(
        "cidoo-qk104-pro",
        "CIDOO QK104 Pro",
        &[HardwareId::receiver(0x36b0, 0x3122)],
    ),
    keyboard(
        "epomaker-galaxy100",
        "EPOMAKER Galaxy100",
        &[HardwareId::receiver(0x342d, 0xe489).on_interface(2)],
    ),
    keyboard(
        "epomaker-p75",
        "EPOMAKER P75",
        &[HardwareId::receiver(0x342d, 0xe479)],
    ),
    keyboard(
        "epomaker-tide-75",
        "EPOMAKER TIDE 75",
        &[HardwareId::receiver(0x342d, 0xe471)],
    ),
    keyboard(
        "evoworks-evo75",
        "Evoworks EVO75",
        &[HardwareId::receiver(0x36b0, 0x30a9)],
    ),
    keyboard(
        "evoworks-evo80",
        "Evoworks EVO80",
        &[HardwareId::receiver(0x36b0, 0x300e)],
    ),
    keyboard(
        "iqunix-ev63",
        "IQUNIX EV63",
        &[
            HardwareId::receiver(0x3869, 0x63e1),
            HardwareId::receiver(0x3869, 0x7c18),
        ],
    ),
    keyboard(
        "james-donkey-a3-he",
        "James Donkey A3 HE",
        &[HardwareId::receiver(0x362d, 0x150c)],
    ),
    // The receiver comes with several Lemokey keyboards, such as the P1 Pro.
    keyboard(
        "lemokey-link",
        "Lemokey Keyboard",
        &[HardwareId::receiver(0x362d, 0xd030)],
    ),
    keyboard(
        "meletrix-zoom64",
        "Meletrix Zoom64",
        &[HardwareId::receiver(0x6d66, 0x8572)],
    ),
    keyboard(
        "meletrix-zoom75",
        "Meletrix Zoom75",
        &[
            HardwareId::receiver(0x6d66, 0x8888),
            HardwareId::receiver(0x1ea7, 0xced3),
        ],
    ),
    keyboard(
        "monsgeek-m1-v5",
        "MonsGeek M1 V5 VIA",
        &[
            HardwareId::receiver(0x342d, 0xe4c2),
            HardwareId::receiver(0x342d, 0xe4c5),
            HardwareId::receiver(0x342d, 0xe4d2),
        ],
    ),
    keyboard(
        "monsgeek-m2-v5",
        "MonsGeek M2 V5 VIA",
        &[HardwareId::receiver(0x342d, 0xe4d3)],
    ),
    keyboard(
        "msi-forge-gk600-tkl",
        "MSI FORGE GK600 TKL WIRELESS",
        &[HardwareId::receiver(0x0db0, 0x8a8f)],
    ),
    keyboard(
        "msi-forge-tkl-frieren",
        "MSI FORGE TKL W Frieren Edition",
        &[HardwareId::receiver(0x0db0, 0x0ca0)],
    ),
    keyboard(
        "nuphy-air75-v2",
        "NuPhy Air75 V2",
        &[HardwareId::receiver(0x19f5, 0x3245)],
    ),
    keyboard(
        "nuphy-air96-v2",
        "NuPhy Air96 V2",
        &[HardwareId::receiver(0x19f5, 0x3265)],
    ),
    keyboard(
        "nuphy-halo75-v2",
        "NuPhy Halo75 V2",
        &[HardwareId::receiver(0x19f5, 0x32f5)],
    ),
    keyboard(
        "qwertykeys-qk80-mk2",
        "Qwertykeys QK80 MK2",
        &[HardwareId::receiver(0x514b, 0x4d02)],
    ),
    keyboard(
        "redragon-k742b",
        "Redragon K742B Arlokks",
        &[HardwareId::receiver(0x342d, 0xe4bc)],
    ),
    keyboard(
        "rekt-hiro-60",
        "REKT Hiro 60",
        &[HardwareId::receiver(0x373b, 0x1193)],
    ),
    keyboard(
        "royal-kludge-r75",
        "Royal Kludge R75",
        &[HardwareId::receiver(0x342d, 0xe485)],
    ),
    keyboard(
        "vortex-ns75",
        "Vortex NS75",
        &[HardwareId::receiver(0xfffe, 0x0047)],
    ),
    keyboard(
        "weikav-lucky65-v2",
        "WEIKAV Lucky65 V2",
        &[HardwareId::receiver(0x342d, 0xe407)],
    ),
    keyboard(
        "weikav-lucky65-v3",
        "WEIKAV Lucky65 V3",
        &[HardwareId::receiver(0x342d, 0xe538)],
    ),
    keyboard(
        "weikav-max102",
        "WEIKAV MAX102",
        &[HardwareId::receiver(0x342d, 0xe537)],
    ),
    keyboard(
        "weikav-nut65",
        "WEIKAV NUT65",
        &[HardwareId::receiver(0x342d, 0xe51a)],
    ),
    keyboard(
        "weikav-nut108",
        "WEIKAV NUT108",
        &[HardwareId::receiver(0x342d, 0xe554)],
    ),
];
