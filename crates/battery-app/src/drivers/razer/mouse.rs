//! The protocol of Razer mice.
//!
//! A mouse answers vendor requests as feature reports on its mouse collection.
//! Windows lets a program send those without read or write access to the mouse.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::Driver;
use crate::hid::{Access, Capabilities, Handle, HardwareId, Usage};
use crate::reading::{Connection, Status};

/// Report ID zero, and then the 90 bytes of a Razer packet.
const REPORT_SIZE: usize = 91;

/// Offsets in a request and in its reply, including the report ID.
mod field {
    pub(super) const STATUS: usize = 1;
    pub(super) const TRANSACTION: usize = 2;
    pub(super) const PAYLOAD_SIZE: usize = 6;
    pub(super) const CLASS: usize = 7;
    pub(super) const COMMAND: usize = 8;
    /// The second byte of the payload. The first is always zero.
    pub(super) const VALUE: usize = 10;
    /// XOR of every byte from the one after `TRANSACTION` up to this one.
    pub(super) const CHECKSUM: usize = 89;
}

const POWER_CLASS: u8 = 0x07;
const PAYLOAD_SIZE: u8 = 2;

const STATUS_DONE: u8 = 2;
/// The receiver did not reach the mouse.
const STATUS_TIMEOUT: u8 = 4;
const STATUS_UNSUPPORTED: u8 = 5;

/// How long to wait for the answer, on each try. Waking the mouse takes longer.
const REPLY_DELAYS: [Duration; 4] = [
    Duration::from_millis(80),
    Duration::from_millis(150),
    Duration::from_millis(250),
    Duration::from_millis(500),
];

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Command {
    /// The charge from 0 to 255.
    Charge = 0x80,
    /// 1 while charging, otherwise 0.
    Charging = 0x84,
}

/// One mouse model, by where it differs from the others.
pub(super) struct Mouse {
    /// The cable first. A mouse on a cable keeps its receiver plugged in.
    pub(super) hardware: &'static [HardwareId],
    /// The transaction ID that the model answers to. `OpenRazer` lists them.
    pub(super) transaction: u8,
}

impl Driver for Mouse {
    fn hardware(&self) -> &'static [HardwareId] {
        self.hardware
    }

    fn access(&self) -> Access {
        Access::FeatureReports
    }

    fn supports(&self, collection: Capabilities) -> bool {
        collection.usage == Usage::MOUSE && collection.feature_size >= REPORT_SIZE
    }

    fn read(&self, connection: Connection, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        match self.query(connection, handle) {
            Ok(battery) => Status::Battery(battery),
            Err(reason) => reason,
        }
    }
}

impl Mouse {
    /// Returns the status instead if there is no battery level.
    fn query(&self, connection: Connection, handle: &mut dyn Handle) -> Result<Battery, Status> {
        // A sleeping mouse can answer zero through the receiver, so retry it, and
        // believe a zero that stays only over the cable.
        let raw = self.send(handle, Command::Charge, |raw| raw > 0)?;
        if raw == 0 && connection == Connection::Wireless {
            return Err(Status::Off);
        }
        let power = match self.send(handle, Command::Charging, |flag| flag <= 1) {
            Ok(0) => Some(Power::NotCharging),
            Ok(1) => Some(Power::Charging),
            _ => None,
        };
        Ok(Battery {
            charge: Charge::Exact(percentage(raw)),
            power,
        })
    }

    /// Sends a command until the mouse returns a value that `accept` takes. If it
    /// never does, returns the last answer, or the status that explains why
    /// there is none.
    fn send(
        &self,
        handle: &mut dyn Handle,
        command: Command,
        accept: impl Fn(u8) -> bool,
    ) -> Result<u8, Status> {
        let size = handle.capabilities().feature_size;
        let mut answer = Err(Status::Unavailable);
        for delay in REPLY_DELAYS {
            let mut report = self.request(command, size);
            if handle.exchange_feature(&mut report, delay).is_err() {
                continue;
            }
            // Another program's answer can still be in the buffer.
            let is_ours =
                report[field::CLASS] == POWER_CLASS && report[field::COMMAND] == command as u8;
            answer = match report[field::STATUS] {
                STATUS_UNSUPPORTED => return Err(Status::Unavailable),
                STATUS_DONE if is_ours => Ok(report[field::VALUE]),
                STATUS_TIMEOUT if is_ours => Err(Status::Off),
                _ => Err(Status::Unavailable),
            };
            if answer.is_ok_and(&accept) {
                break;
            }
        }
        answer
    }

    fn request(&self, command: Command, size: usize) -> Vec<u8> {
        let mut report = vec![0; size];
        report[field::TRANSACTION] = self.transaction;
        report[field::PAYLOAD_SIZE] = PAYLOAD_SIZE;
        report[field::CLASS] = POWER_CLASS;
        report[field::COMMAND] = command as u8;
        report[field::CHECKSUM] = report[field::TRANSACTION + 1..field::CHECKSUM]
            .iter()
            .fold(0, |checksum, byte| checksum ^ byte);
        report
    }
}

/// Converts a charge from 0 to 255 to the nearest percent.
fn percentage(raw: u8) -> Percentage {
    const FULL: u16 = 255;
    let percent = (u16::from(raw) * 100 + FULL / 2) / FULL;
    u8::try_from(percent)
        .ok()
        .and_then(Percentage::new)
        .unwrap_or(Percentage::FULL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    const VIPER: Mouse = Mouse {
        hardware: &[],
        transaction: 0x1f,
    };

    const MOUSE: Capabilities = Capabilities {
        usage: Usage::MOUSE,
        input_size: 0,
        output_size: 0,
        feature_size: REPORT_SIZE,
    };

    /// A mouse that answers every request.
    fn mouse(charge: u8, charging: u8) -> Fake {
        Fake::new(ANY, MOUSE).responding(move |report, _| {
            assert_eq!(report[..8], [0, 0, 0x1f, 0, 0, 0, 2, 7]);
            let (value, checksum) = match report[8] {
                0x80 => (charge, 0x85),
                0x84 => (charging, 0x81),
                command => panic!("unknown command {command:#x}"),
            };
            assert_eq!(report[89], checksum);
            report[1] = STATUS_DONE;
            report[10] = value;
            Ok(())
        })
    }

    fn text(connection: Connection, mouse: &Fake) -> Result<String, Status> {
        VIPER
            .query(connection, &mut &*mouse)
            .map(|battery| battery.to_string())
    }

    #[test]
    fn reads_the_charge_and_the_power_state() {
        use Connection::{Usb, Wireless};
        for (connection, charge, charging, expected) in [
            // 166 is the value that the probe script read at 65%.
            (Wireless, 166, 0, Ok("65% · Not charging")),
            (Usb, 255, 1, Ok("100% · Charging")),
            (Usb, 0, 1, Ok("0% · Charging")),
            (Wireless, 0, 0, Err(Status::Off)),
            (Wireless, 128, 2, Ok("50%")),
        ] {
            let mouse = mouse(charge, charging);
            assert_eq!(text(connection, &mouse), expected.map(str::to_owned));
        }
    }

    #[test]
    fn retries_a_sleeping_mouse_and_stops_when_unsupported() {
        let mut answers = [
            // An answer to another program's request.
            (STATUS_DONE, 0x84, 1),
            (STATUS_TIMEOUT, 0x80, 0),
            (STATUS_DONE, 0x80, 200),
            (STATUS_UNSUPPORTED, 0x84, 0),
        ]
        .into_iter();
        let mouse = Fake::new(ANY, MOUSE).responding(move |report, _| {
            (report[1], report[8], report[10]) = answers.next().expect("no more requests");
            Ok(())
        });
        assert_eq!(text(Connection::Wireless, &mouse), Ok("78%".to_owned()));
        let delays = mouse
            .state
            .borrow()
            .delays
            .iter()
            .map(Duration::as_millis)
            .collect::<Vec<_>>();
        assert_eq!(delays, [80, 150, 250, 80]);
    }

    #[test]
    fn says_why_there_is_no_level() {
        let answering = |status: u8| {
            Fake::new(ANY, MOUSE).responding(move |report, _| {
                report[1] = status;
                Ok(())
            })
        };
        for (status, expected) in [
            (STATUS_TIMEOUT, Status::Off),
            (STATUS_UNSUPPORTED, Status::Unavailable),
            (1, Status::Unavailable),
        ] {
            let mouse = answering(status);
            assert_eq!(text(Connection::Wireless, &mouse), Err(expected));
        }
    }

    #[test]
    fn only_the_mouse_collection_takes_requests() {
        assert!(VIPER.supports(MOUSE));
        assert!(!VIPER.supports(Capabilities {
            usage: Usage::GAMEPAD,
            ..MOUSE
        }));
        assert!(!VIPER.supports(Capabilities {
            feature_size: REPORT_SIZE - 1,
            ..MOUSE
        }));
    }
}
