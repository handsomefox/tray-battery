//! The battery request of `SONiX` keyboard receivers.
//!
//! The receiver answers only while the keyboard uses it. On a cable or on
//! Bluetooth, the keyboard does not report its battery here.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::battery::{Battery, Charge, Percentage};
use crate::drivers::Driver;
use crate::hid::{Access, Capabilities, Handle, HardwareId, Usage, wait_for};
use crate::reading::Status;

/// The collection that takes the request. Keyboard firmware with `VIA` support
/// uses the same one for its settings.
const COMMANDS: Usage = Usage {
    page: 0xff60,
    id: 0x61,
};
/// Report ID zero, and then 32 bytes.
const REPORT_SIZE: usize = 33;
const REPLY_TIMEOUT: Duration = Duration::from_millis(500);

/// What a request and its reply start with, after the report ID.
const BATTERY_LEVEL: [u8; 3] = [0x20, 0x01, 0x00];

pub(super) struct Sonix;

impl Driver for Sonix {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        collection.usage == COMMANDS
            && collection.input_size == REPORT_SIZE
            && collection.output_size == REPORT_SIZE
    }

    fn read(&self, _: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        // The first request after a pause can go unanswered.
        query(handle)
            .or_else(|| query(handle))
            .unwrap_or(Status::Unavailable)
    }
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    handle.write(&request()).ok()?;
    wait_for(handle, REPLY_TIMEOUT, parse)
}

/// The last byte is the sum of the others.
fn request() -> [u8; REPORT_SIZE] {
    let mut report = [0; REPORT_SIZE];
    report[1..=BATTERY_LEVEL.len()].copy_from_slice(&BATTERY_LEVEL);
    report[REPORT_SIZE - 1] = BATTERY_LEVEL.iter().sum();
    report
}

fn parse(report: &[u8]) -> Option<Status> {
    let percent = match report.strip_prefix(&[0])?.strip_prefix(&BATTERY_LEVEL)? {
        // The keyboard is off, out of range, or in another mode.
        [0, ..] => return Some(Status::Off),
        [percent, ..] => Percentage::new(*percent)?,
        [] => return None,
    };
    Some(Status::Battery(Battery {
        charge: Charge::Exact(percent),
        power: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    const COLLECTION: Capabilities = Capabilities {
        usage: COMMANDS,
        input_size: REPORT_SIZE,
        output_size: REPORT_SIZE,
        feature_size: 0,
    };

    fn read(level: u8) -> Status {
        let receiver = Fake::new(ANY, COLLECTION).responding(move |request, input| {
            assert_eq!(request[..4], [0, 0x20, 1, 0]);
            assert_eq!(request[32], 0x21);
            let mut reply = request.to_vec();
            reply[4] = level;
            // Something else can arrive first.
            input.extend([vec![0; REPORT_SIZE], reply]);
            Ok(())
        });
        let hardware = HardwareId::receiver(0x362d, 0xd030);
        Sonix.read(hardware, &mut &receiver, &AtomicBool::new(false))
    }

    #[test]
    fn reads_the_level() {
        let level = |status: Status| status.battery().map(|battery| battery.to_string());
        assert_eq!(level(read(73)).as_deref(), Some("73%"));
        assert_eq!(read(0), Status::Off);
        assert_eq!(read(101), Status::Unavailable);
    }

    #[test]
    fn only_the_command_collection_takes_requests() {
        assert!(Sonix.supports(COLLECTION));
        assert!(!Sonix.supports(Capabilities {
            usage: Usage::MOUSE,
            ..COLLECTION
        }));
    }
}
