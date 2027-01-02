//! Logitech G and PRO headsets, through their USB receivers.
//!
//! An older headset reports the voltage of its battery, and a newer one the
//! percentage. The product IDs and the curves come from [HeadsetControl](https://github.com/Sapd/HeadsetControl) and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use std::sync::atomic::AtomicBool;

use super::VENDOR;
use super::astro_a50::{GEN_4, GEN_5};
use super::battery::read_headset;
use super::centurion::Centurion;
use super::hidpp::Channel;
use crate::battery::Curve;
use crate::drivers::{Device, Driver, Kind};
use crate::hid::{Access, Capabilities, Handle, HardwareId};
use crate::reading::Status;

/// The vendor ID of ASTRO Gaming, which older ASTRO headsets have.
const ASTRO: u16 = 0x9886;

const G533: &Curve = &[
    (4200, 100),
    (3850, 50),
    (3790, 30),
    (3750, 20),
    (3680, 5),
    (3330, 0),
];
const G535: &Curve = &[
    (4175, 100),
    (3817, 50),
    (3766, 30),
    (3730, 20),
    (3664, 5),
    (3310, 0),
];
const G733: &Curve = &[
    (4175, 100),
    (4086, 90),
    (4001, 80),
    (3944, 70),
    (3875, 60),
    (3818, 50),
    (3783, 40),
    (3759, 30),
    (3725, 20),
    (3675, 10),
    (3630, 5),
    (3341, 0),
];
const G935: &Curve = &[
    (4100, 100),
    (3950, 80),
    (3850, 60),
    (3750, 40),
    (3650, 20),
    (3500, 10),
    (3300, 5),
    (3150, 0),
];
const G_PRO: &Curve = &[
    (4150, 100),
    (3830, 50),
    (3780, 30),
    (3740, 20),
    (3670, 5),
    (3320, 0),
];
const PRO_X: &Curve = &[
    (4102, 100),
    (3993, 90),
    (3915, 80),
    (3838, 70),
    (3789, 60),
    (3758, 50),
    (3736, 40),
    (3707, 30),
    (3661, 20),
    (3548, 10),
    (3426, 5),
    (3293, 0),
];

const fn headset(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static dyn Driver,
) -> Device {
    Device::hid(Kind::Headset, key, name, hardware, driver)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const HEADSETS: &[Device] = &[
    headset(
        "logitech-g533",
        "Logitech G533",
        &[receiver(0x0a66)],
        &Headset(G533),
    ),
    headset(
        "logitech-g535",
        "Logitech G535",
        &[receiver(0x0ac4)],
        &Headset(G535),
    ),
    headset(
        "logitech-g733",
        "Logitech G733",
        &[receiver(0x0ab5), receiver(0x0afe)],
        &Headset(G733),
    ),
    headset(
        "logitech-g933",
        "Logitech G933",
        &[receiver(0x0a5b)],
        &Headset(G935),
    ),
    headset(
        "logitech-g935",
        "Logitech G935",
        &[receiver(0x0a87)],
        &Headset(G935),
    ),
    headset(
        "logitech-g-pro-headset",
        "Logitech G PRO Headset",
        &[receiver(0x0aa7), receiver(0x0afb)],
        &Headset(G_PRO),
    ),
    headset(
        "logitech-pro-x-wireless",
        "Logitech PRO X Wireless Headset",
        &[receiver(0x0aaa), receiver(0x0aba)],
        &Headset(PRO_X),
    ),
    headset(
        "logitech-g-pro-x-2",
        "Logitech G PRO X 2 LIGHTSPEED",
        &[receiver(0x0af7)],
        &Centurion::PRO_X_2,
    ),
    headset(
        "logitech-g522",
        "Logitech G522 LIGHTSPEED",
        &[receiver(0x0b18)],
        &Centurion::OTHERS,
    ),
    headset(
        "logitech-g325",
        "Logitech G325 LIGHTSPEED",
        &[receiver(0x0b21)],
        &Centurion::OTHERS,
    ),
    headset(
        "astro-a20-x",
        "Logitech ASTRO A20 X",
        &[receiver(0x0b35)],
        &Centurion::OTHERS,
    ),
    headset(
        "astro-a50-gen-4",
        "ASTRO Gaming A50 Gen 4",
        &[
            HardwareId::receiver(ASTRO, 0x002c),
            HardwareId::receiver(ASTRO, 0x002d),
            HardwareId::receiver(ASTRO, 0x002a),
        ],
        &GEN_4,
    ),
    headset(
        "astro-a50-gen-5",
        "Logitech ASTRO A50 Gen 5",
        &[receiver(0x0b1c)],
        &GEN_5,
    ),
    headset(
        "astro-a50-x",
        "Logitech ASTRO A50 X",
        &[receiver(0x0b0b)],
        &GEN_5,
    ),
];

struct Headset(&'static Curve);

impl Driver for Headset {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        Channel::takes_long(collection)
    }

    fn read(&self, _: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        read_headset(&mut Channel::new(vec![handle]), self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::super::hidpp::tests::{LONG_COLLECTION, SHORT_COLLECTION};
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    fn read(measurement: [u8; 3]) -> Status {
        let headset = Fake::new(ANY, LONG_COLLECTION).responding(move |request, input| {
            let mut reply = request.to_vec();
            match request[..3] {
                [0x11, 0xff, 0] => {
                    assert_eq!(request[4..6], [0x1f, 0x20]);
                    reply[4] = 6;
                }
                [0x11, 0xff, 6] => reply[4..7].copy_from_slice(&measurement),
                _ => panic!("unknown request {request:x?}"),
            }
            input.push_back(reply);
            Ok(())
        });
        Headset(G533).read(receiver(0x0a66), &mut &headset, &AtomicBool::new(false))
    }

    #[test]
    fn reads_a_voltage_as_an_estimate() {
        let text = |status: Status| status.battery().map(|battery| battery.to_string());
        let [high, low] = 3850_u16.to_be_bytes();
        assert_eq!(
            text(read([high, low, 1])).as_deref(),
            Some("~50% · Not charging")
        );
        assert_eq!(
            text(read([high, low, 3])).as_deref(),
            Some("~50% · Charging")
        );
        assert_eq!(read([0, 0, 0]), Status::Off);
    }

    #[test]
    fn a_curve_goes_down() {
        for curve in [G533, G535, G733, G935, G_PRO, PRO_X] {
            assert!(curve.is_sorted_by(|a, b| a.0 > b.0 && a.1 > b.1));
            assert_eq!((curve[0].1, curve[curve.len() - 1].1), (100, 0));
        }
        assert!(!Headset(G533).supports(SHORT_COLLECTION));
    }
}
