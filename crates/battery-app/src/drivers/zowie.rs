//! ZOWIE wireless mice, through their USB receivers.
//!
//! The mice report the voltage of their battery, so the percentage is an
//! estimate. Send nothing but these two requests: others restart the receiver or
//! make it forget its mouse. The requests come from
//! [zowie-battery](https://github.com/yleshchuk/zowie-battery) and
//! [zowie-battery-tray](https://github.com/IgnacioBarb/zowie-battery-tray).

use std::ops::RangeInclusive;
use std::time::Duration;

use super::request::{Protocol, next, send};
use super::{Device, Kind, Source};
use crate::battery::{Battery, Charge, Curve, Power};
use crate::hid::{Access, Handle, HardwareId, Interface};
use crate::reading::{Connection, Status, Unit};

/// The vendor ID of `BenQ`.
const VENDOR: u16 = 0x04a5;

pub(super) const MICE: &[Device] = &[
    Device::hid(
        Kind::Mouse,
        "zowie-ec-cw",
        "ZOWIE EC-CW",
        &[
            HardwareId::usb(VENDOR, 0x8005),
            HardwareId::receiver(VENDOR, 0x8006),
        ],
        &EC_CW,
    ),
    two_collections(
        "zowie-dw",
        "ZOWIE DW",
        &[HardwareId::receiver(VENDOR, 0x800a)],
    ),
    two_collections(
        "zowie-u2",
        "ZOWIE U2",
        &[HardwareId::receiver(VENDOR, 0x8008)],
    ),
];

/// A mouse that [`scan`] finds.
const fn two_collections(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Mouse,
        hardware,
        source: Source::Receiver,
    }
}

/// The points at 50%, 25%, and 10% are where the light on the mouse changes.
const CURVE: &Curve = &[
    (4200, 100),
    (4000, 75),
    (3890, 50),
    (3760, 25),
    (3680, 10),
    (3500, 0),
];
/// Anything else is not a battery.
const MILLIVOLTS: RangeInclusive<u16> = 3000..=4500;

const REPLY_TIMEOUT: Duration = Duration::from_secs(1);

fn status(millivolts: u16, power: Option<Power>) -> Option<Status> {
    if millivolts == 0 {
        return Some(Status::Off);
    }
    MILLIVOLTS.contains(&millivolts).then(|| {
        Status::Battery(Battery {
            charge: Charge::from_voltage(millivolts, CURVE),
            power,
        })
    })
}

const EC_CW: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        /// Report ID zero, and then 64 bytes.
        const REPORT_SIZE: usize = 65;
        /// The Enhanced Receiver has this page in place of a vendor page.
        const ENHANCED: u16 = 0x00ff;
        (collection.usage.is_vendor_defined() || collection.usage.page == ENHANCED)
            && collection.output_size == REPORT_SIZE
    },
    read: |hardware, handle| {
        send(handle, &[0x00, 0xa5, 0x03])?;
        let [_, low, high, ..] = next(handle, REPLY_TIMEOUT, |_| true)?;
        let power = (hardware.connection == Connection::Usb).then_some(Power::CableConnected);
        status(u16::from_le_bytes([low, high]), power)
    },
};

/// Reads the mice that take the request on one collection and answer on another.
pub(super) fn scan(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let mut found = Vec::new();
    for device in MICE {
        if matches!(device.source, Source::Hid(_)) || is_off(device) {
            continue;
        }
        let mut handles: Vec<_> = interfaces
            .iter()
            .filter(|interface| {
                let ids = interface.ids();
                device.hardware.iter().any(|hardware| hardware.matches(ids))
            })
            .filter_map(|interface| interface.open(Access::ReadWrite).ok())
            .collect();
        if handles.is_empty() {
            continue;
        }
        let unit = Unit {
            player: None,
            connection: Connection::Wireless,
            status: query(&mut handles).unwrap_or(Status::Unavailable),
        };
        found.push((device, unit));
    }
    found
}

fn query(handles: &mut [Box<dyn Handle + '_>]) -> Option<Status> {
    const REQUESTS: u16 = 0xff03;
    const REPLIES: u16 = 0xff04;
    const REQUEST: [u8; 3] = [0x08, 0xb4, 0x15];
    const REPLY_ID: u8 = 0x09;
    const IS_BATTERY: u8 = 0xc8;
    const NO_VALUE: u8 = 0xe6;
    /// The unit of the voltage.
    const TEN_MILLIVOLTS: u16 = 10;
    let on_page = |page| {
        handles
            .iter()
            .position(|handle| handle.capabilities().usage.page == page)
    };
    let (requests, replies) = (on_page(REQUESTS)?, on_page(REPLIES)?);
    send(&mut *handles[requests], &REQUEST)?;
    let reply = next(&mut *handles[replies], REPLY_TIMEOUT, |reply| {
        reply[0] == REPLY_ID
    })?;
    let [_, high, low, _, kind, ..] = reply;
    if kind != IS_BATTERY || high == NO_VALUE {
        return None;
    }
    status(
        u16::from_be_bytes([high, low]).checked_mul(TEN_MILLIVOLTS)?,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read};
    use super::*;
    use crate::hid::fake::Fake;

    #[test]
    fn an_ec_answers_with_its_voltage() {
        let mouse = |entry, millivolts: u16| {
            read(
                "zowie-ec-cw",
                entry,
                collection(0xff00, 1, 65),
                move |request| {
                    assert_eq!(request[..3], [0, 0xa5, 3]);
                    let [low, high] = millivolts.to_le_bytes();
                    vec![vec![0, low, high, 99]]
                },
            )
        };
        assert_eq!(mouse(1, 3890), "~50%");
        assert_eq!(mouse(0, 4000), "~75% · Cable connected");
        assert_eq!(mouse(1, 0), "Off");
        assert_eq!(mouse(1, 500), "Unavailable");
    }

    #[test]
    fn a_dw_answers_on_another_collection() {
        let receiver = |page, reply: Vec<u8>| {
            Fake::new("hid#vid_04a5&pid_800a&mi_01", collection(page, 1, 16))
                .sending([reply])
                .responding(|request, _| {
                    assert_eq!(request[..3], [8, 0xb4, 0x15]);
                    Ok(())
                })
        };
        let texts = |reply| -> Vec<_> {
            let interfaces = [receiver(0xff03, vec![]), receiver(0xff04, reply)];
            scan(&interfaces, &|_| false)
                .into_iter()
                .map(|(device, unit)| (device.key, unit.status.battery()))
                .map(|(key, battery)| (key, battery.map(|battery| battery.to_string())))
                .collect()
        };
        let [high, low] = 376_u16.to_be_bytes();
        assert_eq!(
            texts(vec![9, high, low, 0, 0xc8]),
            [("zowie-dw", Some("~25%".to_owned()))]
        );
        assert_eq!(texts(vec![9, 0xe6, 0, 0, 0xc8]), [("zowie-dw", None)]);
    }
}
