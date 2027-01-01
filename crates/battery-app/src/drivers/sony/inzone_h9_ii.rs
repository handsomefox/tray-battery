//! Sony INZONE H9 II, through its USB receiver in PC mode.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::VENDOR;
use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::{Device, Driver, Kind, Source};
use crate::hid::{Access, Capabilities, Handle, HardwareId, wait_for};
use crate::reading::{Connection, Status};

pub(super) const DEVICE: Device = Device {
    key: "inzone-h9-ii",
    name: "Sony INZONE H9 II",
    kind: Kind::Headset,
    source: Source::Hid(&Inzone),
};

const HARDWARE: &[HardwareId] = &[HardwareId::receiver(VENDOR, 0x0fa8)];

const REPORT_SIZE: usize = 64;
/// The headset answers over its radio link, which takes up to a second.
const REPLY_TIMEOUT: Duration = Duration::from_millis(1200);

/// The command byte of the audio status, in both the request and the reply.
const AUDIO_STATUS: u8 = 0x06;

/// Asks for the audio status. INZONE Hub sends the same bytes, and the last one
/// is a checksum. Zeros fill the rest of the report.
const REQUEST: [u8; 14] = [
    0x02,
    0x0c,
    0x01,
    0x00,
    0xfc,
    0x08,
    0x96,
    0xc3,
    0x41,
    AUDIO_STATUS,
    0x01,
    0x01,
    0x00,
    0xa2,
];

/// Offsets in the reply.
mod reply {
    pub(super) const COMMAND: usize = 9;
    pub(super) const CHARGING: usize = 14;
    pub(super) const PERCENT: usize = 15;
}

/// The receiver sends this in place of the percentage while the headset is off.
const NO_HEADSET: u8 = 0xff;

struct Inzone;

impl Driver for Inzone {
    fn hardware(&self) -> &'static [HardwareId] {
        HARDWARE
    }

    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        collection.input_size == REPORT_SIZE && collection.output_size == REPORT_SIZE
    }

    fn read(&self, _: Connection, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        query(handle).unwrap_or(Status::Unavailable)
    }
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut request = [0; REPORT_SIZE];
    request[..REQUEST.len()].copy_from_slice(&REQUEST);
    handle.write(&request).ok()?;
    wait_for(handle, REPLY_TIMEOUT, parse)
}

fn parse(report: &[u8]) -> Option<Status> {
    let report: &[u8; REPORT_SIZE] = report.try_into().ok()?;
    if report[reply::COMMAND] != AUDIO_STATUS {
        return None;
    }
    if report[reply::PERCENT] == NO_HEADSET {
        return Some(Status::Off);
    }
    let power = match report[reply::CHARGING] {
        0 => Power::NotCharging,
        1 => Power::Charging,
        _ => return None,
    };
    Some(Status::Battery(Battery {
        charge: Charge::Exact(Percentage::new(report[reply::PERCENT])?),
        power: Some(power),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    fn status(charging: u8, percent: u8) -> Vec<u8> {
        let mut report = vec![0; REPORT_SIZE];
        report[9] = 6;
        report[14] = charging;
        report[15] = percent;
        report
    }

    fn text(status: Option<Status>) -> String {
        status.and_then(Status::battery).unwrap().to_string()
    }

    #[test]
    fn asks_for_the_status_and_skips_other_reports() {
        let capabilities = Capabilities {
            input_size: REPORT_SIZE,
            output_size: REPORT_SIZE,
            ..Capabilities::default()
        };
        assert!(Inzone.supports(capabilities));
        let headset = Fake::new(ANY, capabilities).responding(|request, input| {
            // Captured from the request that the probe script sends.
            let expected = [2, 12, 1, 0, 252, 8, 150, 195, 65, 6, 1, 1, 0, 162];
            assert_eq!(request[..14], expected);
            assert_eq!(request[14..], [0; 50]);
            input.extend([vec![0; REPORT_SIZE], status(1, 86)]);
            Ok(())
        });
        assert_eq!(text(query(&mut &headset)), "86% · Charging");
    }

    #[test]
    fn rejects_reports_that_mean_something_else() {
        assert_eq!(text(parse(&status(0, 40))), "40% · Not charging");
        assert_eq!(parse(&status(0, 0xff)), Some(Status::Off));
        assert_eq!(parse(&status(2, 40)), None);
        assert_eq!(parse(&status(0, 101)), None);
        assert_eq!(parse(&status(0, 40)[..63]), None);
        let mut other_command = status(0, 40);
        other_command[9] = 7;
        assert_eq!(parse(&other_command), None);
    }
}
