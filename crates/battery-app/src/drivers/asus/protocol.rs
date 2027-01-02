//! The protocol of ASUS ROG mice and keyboards.
//!
//! A newer receiver numbers its reports and has one collection for mice and
//! one for keyboards. The number of the report is the number of the collection.
//! Everything else sends reports without a number.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::Driver;
use crate::hid::{Access, Capabilities, Handle, HardwareId, wait_for};
use crate::reading::Status;

/// The interface of a receiver that numbers its reports.
pub(super) const NUMBERED_INTERFACE: u8 = 2;

const REPLY_TIMEOUT: Duration = Duration::from_millis(500);

/// The longest offset that a reply is read at, and one.
const SMALLEST_REPORT: usize = 12;

/// The command that asks for the state of a device.
const STATE: u8 = 0x12;

/// Takes the place of the command in a reply when the receiver cannot reach the
/// device.
const ASLEEP: [u8; 2] = [0xff, 0xaa];

/// Whose state to ask for.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum Topic {
    Keyboard = 0x01,
    Mouse = 0x07,
}

/// How a device counts its charge.
#[derive(Clone, Copy)]
pub(super) enum Scale {
    Percent,
    /// From 0 to 4.
    Quarters,
}

/// A device, by what its reply looks like. The offsets count the report ID.
pub(super) struct Rog {
    pub(super) topic: Topic,
    pub(super) charge: usize,
    pub(super) charging: usize,
    pub(super) scale: Scale,
}

pub(super) enum Reply {
    Answer(Vec<u8>),
    Asleep,
}

impl Driver for Rog {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        takes_requests(collection)
    }

    fn read(&self, hardware: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        let report_id = hardware.collection().unwrap_or(0);
        match ask(handle, [report_id, STATE, self.topic as u8]) {
            Some(Reply::Answer(report)) => self.parse(&report),
            Some(Reply::Asleep) => Status::Off,
            None => Status::Unavailable,
        }
    }
}

impl Rog {
    fn parse(&self, report: &[u8]) -> Status {
        let value = report[self.charge];
        if value == 0 {
            // The receiver has no reading yet, or lost the device.
            return Status::Off;
        }
        let charge = match self.scale {
            Scale::Percent => Percentage::new(value).map(Charge::Exact),
            Scale::Quarters => value
                .checked_mul(25)
                .and_then(Percentage::new)
                .map(Charge::Estimate),
        };
        let power = match report[self.charging] {
            0 => Power::NotCharging,
            _ => Power::Charging,
        };
        charge
            .map(|charge| Battery {
                charge,
                power: Some(power),
            })
            .into()
    }
}

pub(super) fn takes_requests(collection: Capabilities) -> bool {
    collection.usage.is_vendor_defined()
        && collection.output_size >= SMALLEST_REPORT
        && collection.input_size >= SMALLEST_REPORT
}

/// Sends a request, which is the ID of the report and two command bytes. The
/// reply repeats it.
pub(super) fn ask(handle: &mut dyn Handle, request: [u8; 3]) -> Option<Reply> {
    let mut report = vec![0; handle.capabilities().output_size];
    report[..request.len()].copy_from_slice(&request);
    handle.write(&report).ok()?;
    wait_for(handle, REPLY_TIMEOUT, |reply| {
        if reply.len() < SMALLEST_REPORT {
            None
        } else if reply[1..3] == ASLEEP {
            Some(Reply::Asleep)
        } else {
            (reply[1..3] == request[1..]).then(|| Reply::Answer(reply.to_vec()))
        }
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::{KEYBOARDS, MICE, VENDOR};
    use super::*;
    use crate::drivers::{Source, by_receiver};
    use crate::hid::Usage;
    use crate::hid::fake::{ANY, Fake};

    pub(in crate::drivers::asus) const COLLECTION: Capabilities = Capabilities {
        usage: Usage {
            page: 0xff00,
            id: 1,
        },
        input_size: 64,
        output_size: 64,
        feature_size: 0,
    };

    /// Reads the device with this receiver. Its reply has these bytes set.
    fn read(product: u16, expected: [u8; 3], values: &'static [(usize, u8)]) -> String {
        let device = by_receiver(&[MICE, KEYBOARDS], product).unwrap();
        let Source::Hid(driver) = device.source else {
            panic!("{device:?}");
        };
        let fake = Fake::new(ANY, COLLECTION).responding(move |request, input| {
            assert_eq!(request[..3], expected);
            let mut reply = request.to_vec();
            for (offset, value) in values {
                reply[*offset] = *value;
            }
            input.extend([vec![0; 64], reply]);
            Ok(())
        });
        let hardware = device
            .hardware
            .iter()
            .find(|hardware| hardware.product() == product)
            .unwrap();
        let status = driver.read(*hardware, &mut &fake, &AtomicBool::new(false));
        match status {
            Status::Battery(battery) => battery.to_string(),
            status => format!("{status:?}"),
        }
    }

    #[test]
    fn each_kind_of_device_has_its_own_offsets() {
        // A Spatha X, a Keris Wireless, and a Strix Carry.
        assert_eq!(
            read(0x1979, [0, 0x12, 7], &[(5, 80), (10, 1)]),
            "80% · Charging"
        );
        assert_eq!(read(0x1960, [0, 0x12, 7], &[(5, 3)]), "~75% · Not charging");
        assert_eq!(
            read(0x18b4, [0, 0x12, 7], &[(7, 4)]),
            "~100% · Not charging"
        );
        // An Azoth on a receiver with numbered reports, and a Falchion.
        assert_eq!(
            read(0x1a85, [2, 0x12, 1], &[(6, 55), (9, 1)]),
            "55% · Charging"
        );
        assert_eq!(
            read(0x193e, [0, 0x12, 1], &[(11, 60)]),
            "60% · Not charging"
        );
    }

    #[test]
    fn a_device_out_of_reach_is_off() {
        let asleep = &[(1, 0xff), (2, 0xaa)];
        assert_eq!(read(0x1979, [0, 0x12, 7], asleep), "Off");
        assert_eq!(read(0x1979, [0, 0x12, 7], &[(5, 0)]), "Off");
        assert_eq!(read(0x1979, [0, 0x12, 7], &[(5, 101)]), "Unavailable");
        assert!(!takes_requests(Capabilities {
            usage: Usage::MOUSE,
            ..COLLECTION
        }));
        assert!(HardwareId::receiver(VENDOR, 0x1979).collection().is_none());
    }
}
