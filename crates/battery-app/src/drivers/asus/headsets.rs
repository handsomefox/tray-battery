//! ASUS ROG Delta II and Pelta headsets.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::VENDOR;
use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::{Device, Driver, Kind, Source};
use crate::hid::{Access, Capabilities, Handle, HardwareId, Usage, wait_for};
use crate::reading::Status;

const INTERFACE: u8 = 3;

pub(in crate::drivers) const HEADSETS: &[Device] = &[
    Device {
        key: "rog-delta-ii",
        name: "ASUS ROG Delta II",
        kind: Kind::Headset,
        hardware: &[
            HardwareId::receiver(VENDOR, 0x1afa).on_interface(INTERFACE),
            HardwareId::receiver(VENDOR, 0x1e6b).on_interface(INTERFACE),
        ],
        source: Source::Hid(&Headset),
    },
    Device {
        key: "rog-pelta",
        name: "ASUS ROG Pelta",
        kind: Kind::Headset,
        hardware: &[
            HardwareId::usb(VENDOR, 0x1b82).on_interface(INTERFACE),
            HardwareId::receiver(VENDOR, 0x1b84).on_interface(INTERFACE),
        ],
        source: Source::Hid(&Headset),
    },
];

const COMMANDS: Usage = Usage {
    page: 0xff00,
    id: 1,
};
/// What a request and its reply start with.
const HEADER: [u8; 2] = [0xcc, 0x12];
/// Takes the place of other bytes in a reply while the headset is off.
const ASLEEP: [u8; 2] = [0xff, 0xaa];
/// The first answer after the headset connects takes up to a second.
const REPLY_TIMEOUT: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy)]
#[repr(u8)]
enum Query {
    Percent = 0x07,
    /// 1 while charging.
    Charging = 0x08,
}

impl Query {
    /// The offset of the answer.
    fn value(self) -> usize {
        match self {
            Self::Percent => 6,
            Self::Charging => 5,
        }
    }

    /// Returns the answer, or the status that explains why there is none.
    fn ask(self, handle: &mut dyn Handle) -> Result<u8, Status> {
        let mut request = vec![0; handle.capabilities().output_size];
        request[..HEADER.len()].copy_from_slice(&HEADER);
        request[HEADER.len()] = self as u8;
        handle.write(&request).map_err(|_| Status::Unavailable)?;
        wait_for(handle, REPLY_TIMEOUT, |report| self.parse(report))
            .unwrap_or(Err(Status::Unavailable))
    }

    fn parse(self, report: &[u8]) -> Option<Result<u8, Status>> {
        if report.first() != HEADER.first() {
            return None;
        }
        if report.get(1..3)? == ASLEEP || report.get(5..7)? == ASLEEP {
            return Some(Err(Status::Off));
        }
        let is_ours = report[1] == HEADER[1] && report[2] == self as u8;
        report
            .get(self.value())
            .filter(|_| is_ours)
            .copied()
            .map(Ok)
    }
}

struct Headset;

impl Driver for Headset {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        const SMALLEST_REPORT: usize = 8;
        collection.usage == COMMANDS
            && collection.input_size >= SMALLEST_REPORT
            && collection.output_size >= SMALLEST_REPORT
    }

    fn read(&self, _: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        /// The receiver has not heard from the headset yet.
        const UNKNOWN: u8 = 0xfe;
        let percent = match Query::Percent.ask(handle) {
            Ok(UNKNOWN) => return Status::Off,
            Ok(percent) => percent,
            Err(reason) => return reason,
        };
        let power = match Query::Charging.ask(handle) {
            Ok(0) => Some(Power::NotCharging),
            Ok(1) => Some(Power::Charging),
            _ => None,
        };
        Percentage::new(percent)
            .map(|percent| Battery {
                charge: Charge::Exact(percent),
                power,
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    const COLLECTION: Capabilities = Capabilities {
        usage: COMMANDS,
        input_size: 64,
        output_size: 64,
        feature_size: 0,
    };

    fn read(percent: [u8; 2], charging: u8) -> Status {
        let headset = Fake::new(ANY, COLLECTION).responding(move |request, input| {
            let mut reply = request.to_vec();
            match request[..3] {
                [0xcc, 0x12, 7] => reply[5..7].copy_from_slice(&percent),
                [0xcc, 0x12, 8] => reply[5] = charging,
                _ => panic!("unknown request {request:x?}"),
            }
            input.extend([vec![0; 64], reply]);
            Ok(())
        });
        assert!(Headset.supports(COLLECTION));
        let hardware = HardwareId::receiver(VENDOR, 0x1b84);
        Headset.read(hardware, &mut &headset, &AtomicBool::new(false))
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        let text = |status: Status| status.battery().map(|battery| battery.to_string());
        // The byte before the level is the time until the headset turns off.
        assert_eq!(text(read([15, 64], 1)).as_deref(), Some("64% · Charging"));
        assert_eq!(
            text(read([15, 64], 0)).as_deref(),
            Some("64% · Not charging")
        );
    }

    #[test]
    fn a_headset_out_of_reach_is_off() {
        assert_eq!(read([0xff, 0xaa], 0), Status::Off);
        assert_eq!(read([15, 0xfe], 0), Status::Off);
        assert_eq!(read([15, 101], 0), Status::Unavailable);
    }
}
