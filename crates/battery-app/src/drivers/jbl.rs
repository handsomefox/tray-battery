//! JBL Quantum headsets, through their USB receivers or a cable.
//!
//! The requests and the product IDs come from
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use std::time::Duration;

use super::request::{Protocol, charging, exact, next};
use super::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

const VENDOR: u16 = 0x0ecb;

const fn headset(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Protocol,
) -> Device {
    Device::hid(Kind::Headset, key, name, hardware, driver)
}

pub(super) const HEADSETS: &[Device] = &[
    headset(
        "jbl-quantum-350-wireless",
        "JBL Quantum 350 Wireless",
        &[HardwareId::receiver(VENDOR, 0x206b).on_interface(3)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-360-wireless",
        "JBL Quantum 360 Wireless",
        &[HardwareId::receiver(VENDOR, 0x2115).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-520-wireless",
        "JBL Quantum 520 Wireless",
        &[
            HardwareId::usb(VENDOR, 0x218e),
            HardwareId::receiver(VENDOR, 0x218d),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-520x-wireless",
        "JBL Quantum 520X Wireless",
        &[
            HardwareId::usb(VENDOR, 0x21a9),
            HardwareId::receiver(VENDOR, 0x21a7),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-600-wireless",
        "JBL Quantum 600 Wireless",
        &[HardwareId::receiver(VENDOR, 0x203c).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-610-wireless",
        "JBL Quantum 610 Wireless",
        &[HardwareId::receiver(VENDOR, 0x205c).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-650-wireless",
        "JBL Quantum 650 Wireless",
        &[
            HardwareId::usb(VENDOR, 0x2126),
            HardwareId::receiver(VENDOR, 0x2125),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-650x-wireless",
        "JBL Quantum 650X Wireless",
        &[
            HardwareId::usb(VENDOR, 0x213d),
            HardwareId::receiver(VENDOR, 0x213b),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-800-wireless",
        "JBL Quantum 800 Wireless",
        &[HardwareId::receiver(VENDOR, 0x203e).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-810-wireless",
        "JBL Quantum 810 Wireless",
        &[HardwareId::receiver(VENDOR, 0x2069).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-850-wireless",
        "JBL Quantum 850 Wireless",
        &[
            HardwareId::usb(VENDOR, 0x219b),
            HardwareId::receiver(VENDOR, 0x219a),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-910-wireless",
        "JBL Quantum 910 Wireless",
        &[HardwareId::receiver(VENDOR, 0x2088).on_interface(5)],
        &OLDER,
    ),
    headset(
        "jbl-quantum-950-wireless",
        "JBL Quantum 950 Wireless",
        &[
            HardwareId::usb(VENDOR, 0x2128),
            HardwareId::receiver(VENDOR, 0x2127),
        ],
        &NEWER,
    ),
    headset(
        "jbl-quantum-950x-wireless",
        "JBL Quantum 950X Wireless",
        &[
            HardwareId::usb(VENDOR, 0x2140),
            HardwareId::receiver(VENDOR, 0x213e),
        ],
        &NEWER,
    ),
];

/// The receiver keeps the state of the headset in feature reports of one byte.
const OLDER: Protocol = Protocol {
    access: Access::FeatureReports,
    supports: |collection| collection.feature_size > 1,
    read: |_, handle| {
        const IS_ON: u8 = 0x68;
        const PERCENT: u8 = 0x49;
        if state(handle, IS_ON)? != 1 {
            return Some(Status::Off);
        }
        exact(state(handle, PERCENT)?, None)
    },
};

/// For a report that it does not have, a receiver returns the one before.
fn state(handle: &mut dyn Handle, id: u8) -> Option<u8> {
    let mut report = vec![0; handle.capabilities().feature_size];
    *report.first_mut()? = id;
    handle.get_feature(&mut report).ok()?;
    match report[..] {
        [answered, value, ..] if answered == id => Some(value),
        _ => None,
    }
}

/// The request is a feature report, and the answer an input report.
const NEWER: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        collection.usage.page == 0xff12
            && collection.feature_size >= GET_BATTERY.len()
            && collection.input_size > VALUE
    },
    read: |_, handle| query(handle),
};

/// Asks the headset for its feature `0x000d`.
const GET_BATTERY: [u8; 11] = [
    0x88, 0x00, 0xdd, 0x01, 0x00, 0x01, 0x00, 0x02, 0x00, 0x0d, 0x00,
];
const REPLY: [u8; 6] = [0x86, 0x00, 0xdd, 0x01, 0x00, 0x01];
const REPLY_TIMEOUT: Duration = Duration::from_millis(800);
/// Offsets in the reply. The feature comes back as in the request.
const ERROR: usize = 10;
const FEATURE: usize = 11;
const VALUE: usize = 15;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    const IS_ERROR: u8 = 1 << 7;
    const IS_CHARGING: u8 = 1 << 7;
    let mut request = vec![0; handle.capabilities().feature_size];
    request
        .get_mut(..GET_BATTERY.len())?
        .copy_from_slice(&GET_BATTERY);
    handle.set_feature(&request).ok()?;
    let reply = next(handle, REPLY_TIMEOUT, |reply| {
        reply.starts_with(&REPLY) && reply[FEATURE..].starts_with(&GET_BATTERY[9..])
    });
    // The receiver does not answer while the headset is off.
    let Some(reply) = reply else {
        return Some(Status::Off);
    };
    if reply[ERROR] & IS_ERROR != 0 {
        return None;
    }
    let value = reply[VALUE];
    exact(value & !IS_CHARGING, charging(value & IS_CHARGING != 0))
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read, read_from};
    use crate::hid::fake::{ANY, Fake};

    #[test]
    fn older_headsets_have_feature_reports() {
        let headset = |link| {
            let fake = Fake::new(ANY, collection(0xff13, 1, 64)).responding(move |report, _| {
                report[1] = match report[0] {
                    0x68 => link,
                    0x49 => 75,
                    other => panic!("unknown report {other:#x}"),
                };
                Ok(())
            });
            read_from("jbl-quantum-810-wireless", 0, &fake)
        };
        assert_eq!(headset(1), "75%");
        assert_eq!(headset(0), "Off");
    }

    #[test]
    fn newer_headsets_answer_a_request() {
        let headset = |value: Option<u8>| {
            let receiver = collection(0xff12, 1, 64);
            read("jbl-quantum-950-wireless", 1, receiver, move |request| {
                assert_eq!(request[..3], [0x88, 0, 0xdd]);
                let answer =
                    |value| vec![0x86, 0, 0xdd, 1, 0, 1, 0, 6, 0, 0, 0, 0x0d, 0, 1, 0, value];
                value.map(answer).into_iter().collect()
            })
        };
        assert_eq!(headset(Some(58)), "58% · Not charging");
        assert_eq!(headset(Some(0x80 + 58)), "58% · Charging");
        assert_eq!(headset(None), "Off");
    }
}
