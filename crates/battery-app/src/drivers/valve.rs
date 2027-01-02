//! Valve's Steam Controllers, through a USB receiver or a cable. Over Bluetooth,
//! Windows reads the battery.
//!
//! A controller sends its battery level by itself every few seconds, so this
//! only listens. The layouts come from `SDL` and the Linux driver `hid-steam`.

use std::time::Duration;

use super::request::{Protocol, Reply, exact, next};
use super::{Device, Kind};
use crate::battery::Power;
use crate::hid::{Access, Handle, HardwareId};

const VENDOR: u16 = 0x28de;

pub(super) const DEVICES: &[Device] = &[
    Device::hid(
        Kind::Controller,
        "steam-controller-2015",
        "Valve Steam Controller (2015)",
        &[HardwareId::receiver(VENDOR, 0x1142)],
        &Protocol {
            access: Access::Read,
            supports: |collection| {
                collection.usage.page == PAGE && collection.input_size >= SMALLEST_REPORT
            },
            read: |_, handle| {
                let reply = listen(handle, |reply| reply.starts_with(&[0x01, 0x00, 0x04, 0x0b]))?;
                exact(reply[14], None)
            },
        },
    ),
    Device::hid(
        Kind::Controller,
        "steam-controller-2026",
        "Valve Steam Controller (2026)",
        &[
            HardwareId::usb(VENDOR, 0x1302),
            // The puck, and a receiver inside another device.
            HardwareId::receiver(VENDOR, 0x1304),
            HardwareId::receiver(VENDOR, 0x1305),
        ],
        &Protocol {
            access: Access::Read,
            // The puck has another collection, for its charging contacts.
            supports: |collection| {
                (collection.usage.page, collection.usage.id) == (PAGE, 1)
                    && collection.input_size >= SMALLEST_REPORT
            },
            read: |_, handle| {
                let [_, state, percent, ..] = listen(handle, |reply| reply[0] == 0x43)?;
                let power = match state {
                    1 => Some(Power::NotCharging),
                    2 => Some(Power::Charging),
                    4 => Some(Power::Full),
                    _ => None,
                };
                exact(percent, power)
            },
        },
    ),
];

const PAGE: u16 = 0xff00;
const SMALLEST_REPORT: usize = 15;

/// Waits for a battery report. A receiver has a collection for each of the
/// controllers that it can take, and most of them stay silent.
fn listen(handle: &mut dyn Handle, is_battery: impl Fn(&Reply) -> bool) -> Option<Reply> {
    const ANY_REPORT: Duration = Duration::from_millis(250);
    const BATTERY_REPORT: Duration = Duration::from_secs(5);
    let first = next(handle, ANY_REPORT, |_| true)?;
    if is_battery(&first) {
        return Some(first);
    }
    next(handle, BATTERY_REPORT, is_battery)
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read_from};
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    #[test]
    fn reads_the_battery_between_the_input_reports() {
        let text = |key, battery: &[u8]| {
            let mut battery = battery.to_vec();
            battery.resize(64, 0);
            let input = [vec![0x42; 64], vec![0x42; 64], battery];
            let fake = Fake::new(ANY, collection(PAGE, 1, 64)).sending(input);
            read_from(key, 0, &fake)
        };
        let older = [1, 0, 4, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 88];
        assert_eq!(text("steam-controller-2015", &older), "88%");
        assert_eq!(
            text("steam-controller-2026", &[0x43, 2, 51]),
            "51% · Charging"
        );
        assert_eq!(
            text("steam-controller-2026", &[0x43, 1, 51]),
            "51% · Not charging"
        );
    }
}
