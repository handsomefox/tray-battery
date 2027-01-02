//! `8BitDo` controllers.
//!
//! In the mode for Xbox games, the receiver has a collection of its own for
//! questions about the controller. In the other modes, the battery is in the
//! input reports, as `SDL` reads them. Over Bluetooth Low Energy, Windows reads
//! the battery.
//!
//! Some models put the battery in their input reports only after a program
//! reads feature report 6, as `SDL` does. That changes what the controller
//! sends to every program, so never read it here.

use std::time::Duration;

use super::request::{Protocol, Reply, ask_for, charging, exact, next};
use super::{Device, Kind};
use crate::battery::{Percentage, Power};
use crate::hid::{Access, Handle, HardwareId, Usage};
use crate::reading::Status;

const VENDOR: u16 = 0x2dc8;

const fn controller(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
) -> Device {
    Device::hid(Kind::Controller, key, name, hardware, &CONTROLLER)
}

const fn usb(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

const fn bluetooth(product: u16) -> HardwareId {
    HardwareId::bluetooth(VENDOR, product)
}

pub(super) const DEVICES: &[Device] = &[
    controller(
        "8bitdo-ultimate",
        "8BitDo Ultimate",
        &[
            receiver(0x3012),
            receiver(0x3013),
            receiver(0x3109),
            // The model with three ways to connect.
            receiver(0x202f),
            receiver(0x202e),
        ],
    ),
    controller(
        "8bitdo-ultimate-2",
        "8BitDo Ultimate 2 Wireless",
        &[receiver(0x310b), receiver(0x6012)],
    ),
    controller(
        "8bitdo-ultimate-2c",
        "8BitDo Ultimate 2C Wireless",
        &[receiver(0x310a)],
    ),
    controller(
        "8bitdo-pro-2",
        "8BitDo Pro 2",
        &[usb(0x6003), usb(0x6006), bluetooth(0x6006)],
    ),
    controller(
        "8bitdo-pro-3",
        "8BitDo Pro 3",
        &[usb(0x6009), bluetooth(0x6009)],
    ),
    controller(
        "8bitdo-sn30-pro",
        "8BitDo SN30 Pro",
        &[usb(0x6001), bluetooth(0x6101)],
    ),
];

const CONTROLLER: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        if collection.usage == Usage::GAMEPAD {
            // In the mode for Xbox games, this collection has shorter reports
            // without the battery.
            const XBOX_REPORT: usize = 16;
            return collection.input_size > XBOX_REPORT;
        }
        matches!(
            (collection.usage.page, collection.usage.id),
            (0xff7a | 0xffa0, 1)
        ) && collection.input_size >= QUERY_SIZE
            && collection.output_size >= QUERY_SIZE
    },
    read: |_, handle| {
        if handle.capabilities().usage == Usage::GAMEPAD {
            listen(handle)
        } else {
            query(handle)
        }
    },
};

/// The size of the reports for questions.
const QUERY_SIZE: usize = 64;

/// Asks the receiver.
fn query(handle: &mut dyn Handle) -> Option<Status> {
    const LINK: [u8; 4] = [0x81, 0x04, 0x20, 0x01];
    const BATTERY: [u8; 7] = [0x81, 0x04, 0x21, 0x01, 0x00, 0x00, 0x06];
    const REPLY: [u8; 2] = [0x02, 0x04];
    const VALUE: usize = 18;
    let mut ask = |request: &[u8]| {
        let is_answer = |reply: &Reply| reply.starts_with(&REPLY) && reply[4..6] == request[2..4];
        ask_for(handle, request, is_answer).map(|reply| reply[VALUE])
    };
    if ask(&LINK)? == 0 {
        return Some(Status::Off);
    }
    battery(ask(&BATTERY)?)
}

/// Waits for an input report with the battery.
fn listen(handle: &mut dyn Handle) -> Option<Status> {
    const TIMEOUT: Duration = Duration::from_millis(600);
    /// Full reports over Bluetooth, and over USB.
    const FULL: [u8; 2] = [0x01, 0x04];
    /// A report without the battery.
    const BASIC: u8 = 0x03;
    const BATTERY: usize = 14;
    let reply = next(handle, TIMEOUT, |reply| {
        FULL.contains(&reply[0]) || reply[0] == BASIC
    })?;
    match (reply[0], reply[BATTERY]) {
        // Only a report without a battery field has a zero there.
        (BASIC, _) | (_, 0) => Some(Status::BasicReports),
        (_, value) => battery(value),
    }
}

/// Both ways end in the same byte.
fn battery(value: u8) -> Option<Status> {
    const IS_CHARGING: u8 = 1 << 7;
    let percent = value & !IS_CHARGING;
    let power = match value & IS_CHARGING != 0 {
        true if percent == Percentage::FULL.get() => Power::Full,
        is_charging => charging(is_charging),
    };
    exact(percent, power).filter(|_| percent > 0)
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read, read_from};
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    #[test]
    fn the_receiver_answers_for_the_controller() {
        let receiver = |link, value| {
            let vendor = collection(0xff7a, 1, QUERY_SIZE);
            read("8bitdo-ultimate-2", 0, vendor, move |request| {
                let mut reply = vec![2, 4, 4, 0, request[2], request[3]];
                reply.resize(QUERY_SIZE, 0);
                reply[18] = match request[2] {
                    0x20 => link,
                    0x21 => value,
                    other => panic!("unknown request {other:#x}"),
                };
                vec![reply]
            })
        };
        assert_eq!(receiver(1, 70), "70% · Not charging");
        assert_eq!(receiver(1, 0x80 + 70), "70% · Charging");
        assert_eq!(receiver(1, 0x80 + 100), "100% · Full");
        assert_eq!(receiver(0, 0), "Off");
    }

    #[test]
    fn a_gamepad_has_its_battery_in_full_reports() {
        let gamepad = |id, value| {
            let mut report = vec![0; 34];
            (report[0], report[14]) = (id, value);
            let fake = Fake::new(ANY, collection(1, 5, 34)).sending([report]);
            read_from("8bitdo-pro-2", 0, &fake)
        };
        assert_eq!(gamepad(4, 45), "45% · Not charging");
        assert_eq!(gamepad(1, 0x80 + 45), "45% · Charging");
        assert_eq!(gamepad(1, 0), "BasicReports");
        assert_eq!(gamepad(3, 45), "BasicReports");
        assert!(!(CONTROLLER.supports)(collection(1, 5, 16)));
    }
}
