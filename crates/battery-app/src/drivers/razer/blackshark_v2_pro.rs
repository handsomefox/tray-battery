//! Razer `BlackShark` V2 Pro from 2020 and Barracuda X from 2021, through their
//! USB receivers.

use std::thread;
use std::time::Duration;

use super::VENDOR;
use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::request::Protocol;
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = headset(
    "blackshark-v2-pro-2020",
    "Razer BlackShark V2 Pro (2020)",
    &[receiver(0x0528)],
);
pub(super) const BARRACUDA_X: Device = headset(
    "barracuda-x-2021",
    "Razer Barracuda X (2021)",
    &[receiver(0x0536)],
);

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product).on_interface(3)
}

const fn headset(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(
        Kind::Headset,
        key,
        name,
        hardware,
        &Protocol {
            access: Access::FeatureReports,
            supports: |collection| {
                (collection.usage.page, collection.usage.id) == (0xff00, 1)
                    && collection.feature_size == REPORT_SIZE
            },
            read: |_, handle| query(handle),
        },
    )
}

const REPORT_SIZE: usize = 64;
const REQUEST: [u8; 9] = [0xff, 0x0a, 0x00, 0xfd, 0x04, 0x12, 0xf1, 0x02, 0x05];
const REPLY: [u8; 9] = [0xff, 0x0f, 0x05, 0xfe, 0x12, 0x04, 0x1f, 0x08, 0x05];
/// The receiver still waits for the headset, which may be off.
const WAITING: [u8; 9] = [0xff, 0x01, 0x00, 0xfe, 0x12, 0x04, 0x1f, 0x08, 0x05];

const TRIES: usize = 5;
const REPLY_DELAY: Duration = Duration::from_millis(100);

/// Offsets in the reply.
mod reply {
    use std::ops::Range;

    pub(super) const CHARGER: usize = 11;
    /// Zero while the headset is off.
    pub(super) const MILLIVOLTS: Range<usize> = 12..14;
    pub(super) const PERCENT: usize = 14;
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut report = [0; REPORT_SIZE];
    report[..REQUEST.len()].copy_from_slice(&REQUEST);
    handle.exchange_feature(&mut report, REPLY_DELAY).ok()?;
    for _ in 1..TRIES {
        if report.starts_with(&REPLY) {
            break;
        }
        thread::sleep(REPLY_DELAY);
        handle.get_feature(&mut report).ok()?;
    }
    if report.starts_with(&WAITING) {
        return Some(Status::Off);
    }
    report.starts_with(&REPLY).then(|| parse(&report)).flatten()
}

fn parse(report: &[u8; REPORT_SIZE]) -> Option<Status> {
    if report[reply::MILLIVOLTS] == [0, 0] {
        return Some(Status::Off);
    }
    let percent = Percentage::new(report[reply::PERCENT])?;
    let (charge, power) = match report[reply::CHARGER] {
        0x06 => (Charge::Exact(percent), Power::Full),
        // The headset can jump to 80% when it starts to charge.
        0x09 => (Charge::Estimate(percent), Power::Charging),
        _ => (Charge::Exact(percent), Power::NotCharging),
    };
    Some(Status::Battery(Battery {
        charge,
        power: Some(power),
    }))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::drivers::request::tests::{collection, read_from};
    use crate::hid::fake::{ANY, Fake};

    /// The fresh answer comes with the second try.
    fn headset(charger: u8, millivolts: u16, percent: u8) -> String {
        let tries = Cell::new(0);
        let fake =
            Fake::new(ANY, collection(0xff00, 1, REPORT_SIZE)).responding(move |report, _| {
                tries.set(tries.get() + 1);
                let fresh = tries.get() > 1;
                report[..9].copy_from_slice(if fresh { &REPLY } else { &WAITING });
                report[11] = charger;
                report[12..14].copy_from_slice(&millivolts.to_be_bytes());
                report[14] = percent;
                Ok(())
            });
        read_from("blackshark-v2-pro-2020", 0, &fake)
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(3, 3900, 70), "70% · Not charging");
        assert_eq!(headset(9, 4100, 80), "~80% · Charging");
        assert_eq!(headset(6, 4200, 100), "100% · Full");
        assert_eq!(headset(3, 0, 70), "Off");
    }
}
