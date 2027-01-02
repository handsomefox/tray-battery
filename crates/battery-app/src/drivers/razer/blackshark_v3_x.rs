//! Razer `BlackShark` V3 X `HyperSpeed`, through its USB receiver or a cable.
//!
//! The commands are those of Razer mice, in a smaller report. Like the other V3
//! headsets, this one is asked rarely.

use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use super::VENDOR;
use crate::drivers::request::{Protocol, Rarely, charging, exact, xor};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device::hid(
    Kind::Headset,
    "blackshark-v3-x-hyperspeed",
    "Razer BlackShark V3 X HyperSpeed",
    &[
        HardwareId::usb(VENDOR, 0x057c).on_interface(INTERFACE),
        receiver(0x057d),
        // The models for Xbox and for PlayStation.
        receiver(0x0a5b),
        receiver(0x1021),
    ],
    &Rarely(Protocol {
        access: Access::FeatureReports,
        supports: |collection| collection.feature_size >= REPORT_SIZE,
        read: |_, handle| match (ask(handle, PERCENT), ask(handle, CHARGING)) {
            (Ok(percent), power) => exact(percent, power.ok().map(|power| charging(power == 1))),
            (Err(status), _) => Some(status),
        },
    }),
);

const INTERFACE: u8 = 0;

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product).on_interface(INTERFACE)
}

const REPORT_SIZE: usize = 64;
const REPORT_ID: u8 = 0x07;

/// Offsets in a request and in its reply.
mod field {
    use std::ops::RangeInclusive;

    pub(super) const STATUS: usize = 1;
    pub(super) const TRANSACTION: usize = 2;
    pub(super) const PAYLOAD_SIZE: usize = 6;
    pub(super) const CLASS: usize = 7;
    pub(super) const COMMAND: usize = 8;
    pub(super) const VALUE: usize = 10;
    pub(super) const SUMMED: RangeInclusive<usize> = 3..=60;
    pub(super) const CHECKSUM: usize = 62;
}

const STATUS_BUSY: u8 = 1;
const STATUS_DONE: u8 = 2;

const CLASS: u8 = 0x07;
const PAYLOAD_SIZE: u8 = 2;
const PERCENT: u8 = 0x80;
const CHARGING: u8 = 0x84;

const TRIES: usize = 4;
const REPLY_DELAY: Duration = Duration::from_millis(60);

/// Returns the status instead if there is no value.
fn ask(handle: &mut dyn Handle, command: u8) -> Result<u8, Status> {
    /// Changes with each request, so that an old reply does not count.
    static TRANSACTION: AtomicU8 = AtomicU8::new(0x40);
    for _ in 0..TRIES {
        let transaction = TRANSACTION.fetch_add(1, Ordering::Relaxed);
        let mut report = [0; REPORT_SIZE];
        report[0] = REPORT_ID;
        report[field::TRANSACTION] = transaction;
        report[field::PAYLOAD_SIZE] = PAYLOAD_SIZE;
        report[field::CLASS] = CLASS;
        report[field::COMMAND] = command;
        report[field::CHECKSUM] = xor(&report[field::SUMMED]);
        handle
            .exchange_feature(&mut report, REPLY_DELAY)
            .map_err(|_| Status::Unavailable)?;
        let is_answer = report[field::TRANSACTION] == transaction
            && report[field::CLASS] == CLASS
            && report[field::COMMAND] == command;
        match report[field::STATUS] {
            _ if !is_answer => {}
            STATUS_DONE | STATUS_BUSY => return Ok(report[field::VALUE]),
            // The receiver did not reach the headset.
            _ => return Err(Status::Off),
        }
    }
    Err(Status::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::request::tests::{collection, read_from};
    use crate::hid::fake::{ANY, Fake};

    fn headset(entry: usize, status: u8) -> String {
        let fake =
            Fake::new(ANY, collection(0xff00, 1, REPORT_SIZE)).responding(move |report, _| {
                assert_eq!((report[0], report[6], report[7]), (7, 2, 7));
                assert_eq!(report[62], 2 ^ 7 ^ report[8]);
                report[1] = status;
                report[10] = if report[8] == 0x80 { 76 } else { 1 };
                Ok(())
            });
        read_from("blackshark-v3-x-hyperspeed", entry, &fake)
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(0, 2), "76% · Charging");
        assert_eq!(headset(1, 4), "Off");
    }
}
