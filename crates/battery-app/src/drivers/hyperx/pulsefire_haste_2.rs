//! `HyperX` Pulsefire Haste 2 mice, through their USB receivers or a cable.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use super::VENDOR;
use super::cloud_alpha_2_wireless::{BATTERY, BATTERY_REPLY, LINK, LINK_REPLY};
use crate::drivers::request::{Protocol, ask, ask_for, charging, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::{Connection, Status};

pub(super) const DEVICE: Device = mouse(
    "pulsefire-haste-2-wireless",
    "HyperX Pulsefire Haste 2 Wireless",
    &[
        HardwareId::usb(VENDOR, 0x0d97),
        HardwareId::receiver(VENDOR, 0x0f98),
    ],
);
pub(super) const MINI: Device = mouse(
    "pulsefire-haste-2-mini",
    "HyperX Pulsefire Haste 2 Mini Wireless",
    &[HardwareId::receiver(VENDOR, 0x0da0)],
);
pub(super) const CORE: Device = mouse(
    "pulsefire-haste-2-core-wireless",
    "HyperX Pulsefire Haste 2 Core Wireless",
    &[HardwareId::receiver(VENDOR, 0x0ab5)],
);

const fn mouse(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(
        Kind::Mouse,
        key,
        name,
        hardware,
        &Protocol {
            access: Access::ReadWrite,
            supports: |collection| {
                collection.usage.is_vendor_defined()
                    && collection.output_size >= BATTERY.len()
                    && collection.input_size >= SMALLEST_REPLY
            },
            read: |hardware, handle| match hardware.connection {
                Connection::Wireless => query_receiver(handle),
                _ => query(handle),
            },
        },
    )
}

const SMALLEST_REPLY: usize = 8;

/// The receiver starts a report with this while it wakes the mouse.
const WAKING: u8 = 0xff;
const WAKING_TRIES: usize = 4;
const WAKING_DELAY: Duration = Duration::from_millis(30);

fn query_receiver(handle: &mut dyn Handle) -> Option<Status> {
    /// A mouse says 40% for the first seconds after it turns on. So the first
    /// answer after the mouse was off does not count.
    static WAS_OFF: AtomicBool = AtomicBool::new(false);
    // The answer can get lost between other reports. Then the battery decides.
    let link = ask(handle, &LINK, &LINK_REPLY).map(|reply| reply[2]);
    if link == Some(0) {
        WAS_OFF.store(true, Ordering::Relaxed);
        return Some(Status::Off);
    }
    let status = query(handle)?;
    if WAS_OFF.swap(false, Ordering::Relaxed) {
        return Some(Status::Off);
    }
    Some(status)
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    for _ in 0..WAKING_TRIES {
        let reply = ask_for(handle, &BATTERY, |reply| {
            reply[0] == WAKING || reply.starts_with(&BATTERY_REPLY)
        })?;
        if let [BATTERY_REPLY_ID, _, percent, power, ..] = reply {
            return exact(percent, charging(matches!(power, 1 | 2)));
        }
        thread::sleep(WAKING_DELAY);
    }
    None
}

const BATTERY_REPLY_ID: u8 = BATTERY_REPLY[0];

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use crate::drivers::request::tests::{collection, read};

    fn mouse(key: &str, entry: usize, link: u8) -> String {
        let asked = Cell::new(false);
        read(key, entry, collection(0xff00, 1, 64), move |request| {
            vec![match request[..2] {
                [0x52, 1] => vec![0x53, 1, link],
                [0x50, 2] if !asked.replace(true) => vec![0xff, 1, 1, 1],
                [0x50, 2] => vec![0x51, 2, 66, 0],
                _ => panic!("unknown request {request:x?}"),
            }]
        })
    }

    #[test]
    fn skips_the_first_level_after_the_mouse_was_off() {
        let receiver = |link| mouse("pulsefire-haste-2-wireless", 1, link);
        assert_eq!(receiver(1), "66% · Not charging");
        assert_eq!(receiver(0), "Off");
        assert_eq!(receiver(1), "Off");
        assert_eq!(receiver(1), "66% · Not charging");
    }

    #[test]
    fn the_cable_has_no_link() {
        let text = mouse("pulsefire-haste-2-wireless", 0, 0);
        assert_eq!(text, "66% · Not charging");
    }
}
