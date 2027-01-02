//! Mice with a chip from Compx, which many brands use.
//!
//! The protocol is the one in the Linux driver `hid-pulsar`.
//! The other product IDs come from
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).
//! Add a mouse only when its maker is known to use this protocol, because other
//! products have the same vendor IDs and take other requests.

use super::request::{Protocol, Reply, ask_for, charging, exact};
use super::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

const COMPX: u16 = 0x3554;
const ATK: u16 = 0x373b;
const CORSAIR: u16 = 0x1b1c;
const HITSCAN: u16 = 0x3770;
const PULSAR: u16 = 0x3710;

const fn mouse(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(Kind::Mouse, key, name, hardware, &MOUSE)
}

pub(super) const MICE: &[Device] = &[
    mouse(
        "corsair-sabre-v2-pro-wireless",
        "Corsair Sabre v2 Pro Wireless",
        &[
            HardwareId::usb(CORSAIR, 0x2b28),
            HardwareId::receiver(CORSAIR, 0x2b2a),
            // The versions in magnesium and in carbon fiber.
            HardwareId::usb(CORSAIR, 0x2b29),
            HardwareId::receiver(CORSAIR, 0x2b34),
            HardwareId::usb(CORSAIR, 0x2b25),
            HardwareId::receiver(CORSAIR, 0x2b35),
        ],
    ),
    mouse(
        "hitscan-hyperlight",
        "Hitscan Hyperlight",
        &[HardwareId::receiver(HITSCAN, 0x0200)],
    ),
    mouse(
        "kysona-m600",
        "Kysona M600",
        &[
            HardwareId::usb(COMPX, 0xf57d),
            HardwareId::receiver(COMPX, 0xf57c),
        ],
    ),
    // Both come with the same receiver.
    mouse(
        "kysona-m600-v2",
        "Kysona M600 V2 or Redragon G49",
        &[HardwareId::receiver(COMPX, 0xf5d5)],
    ),
    // The receiver does not say which of the CrazyLight mice it has.
    mouse(
        "pulsar-crazylight",
        "Pulsar CrazyLight",
        &[
            HardwareId::usb(PULSAR, 0x3510),
            HardwareId::receiver(PULSAR, 0x5406),
        ],
    ),
    mouse(
        "pulsar-x2-v2",
        "Pulsar X2 V2, X2H, X2A, or Xlite V3",
        &[
            HardwareId::usb(COMPX, 0xf507),
            HardwareId::receiver(COMPX, 0xf508),
            HardwareId::receiver(COMPX, 0xf509),
        ],
    ),
    mouse(
        "redragon-m916-pro",
        "Redragon M916 Pro",
        &[
            HardwareId::usb(COMPX, 0xf55e),
            HardwareId::receiver(COMPX, 0xf55d),
        ],
    ),
    mouse(
        "vxe-dragonfly-r1",
        "VXE Dragonfly R1",
        &[
            HardwareId::usb(COMPX, 0xf58c),
            HardwareId::usb(COMPX, 0xf506),
            HardwareId::usb(ATK, 0x1272),
            HardwareId::receiver(COMPX, 0xf58a),
            HardwareId::receiver(COMPX, 0xf58e),
            HardwareId::receiver(COMPX, 0xf505),
        ],
    ),
    mouse(
        "vxe-dragonfly-r1-se-plus",
        "VXE Dragonfly R1 SE+",
        &[
            HardwareId::usb(COMPX, 0xf58f),
            HardwareId::receiver(ATK, 0x1085),
        ],
    ),
    mouse(
        "vxe-mad-r",
        "VXE Mad R",
        &[
            HardwareId::usb(ATK, 0x103f),
            HardwareId::receiver(ATK, 0x104d),
        ],
    ),
];

const MOUSE: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        (collection.usage.page, collection.usage.id) == (0xff02, 2)
            && collection.input_size >= REPORT_SIZE
            && collection.output_size >= REPORT_SIZE
    },
    read: |_, handle| query(handle),
};

const REPORT_SIZE: usize = 17;
const CHECKSUM: usize = REPORT_SIZE - 1;
const REPORT_ID: u8 = 0x08;

/// 1 while the mouse is on.
const LINK: u8 = 0x03;
/// The percentage, and then whether the mouse charges.
const BATTERY: u8 = 0x04;
/// Where the answer starts.
const VALUE: usize = 6;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    // Some mice do not know this request. Then the battery decides.
    if ask(handle, LINK).is_some_and(|reply| reply[VALUE] == 0) {
        return Some(Status::Off);
    }
    let reply = ask(handle, BATTERY)?;
    exact(reply[VALUE], charging(reply[VALUE + 1] != 0))
}

fn ask(handle: &mut dyn Handle, command: u8) -> Option<Reply> {
    let mut request = [0; REPORT_SIZE];
    request[0] = REPORT_ID;
    request[1] = command;
    request[CHECKSUM] = checksum(&request);
    ask_for(handle, &request, |reply| {
        reply.starts_with(&[REPORT_ID, command]) && reply[CHECKSUM] == checksum(reply)
    })
}

/// Every byte of a report and its checksum add up to this.
fn checksum(report: &[u8]) -> u8 {
    const TOTAL: u8 = 0x55;
    report[..CHECKSUM]
        .iter()
        .fold(TOTAL, |rest, byte| rest.wrapping_sub(*byte))
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read};
    use super::*;

    fn mouse(link: Option<u8>, percent: u8, power: u8) -> String {
        let receiver = collection(0xff02, 2, REPORT_SIZE);
        read("vxe-dragonfly-r1", 3, receiver, move |request| {
            assert_eq!((request[0], request[16]), (8, 0x4d - request[1]));
            let mut reply = request.to_vec();
            match (request[1], link) {
                (3, None) => return vec![],
                (3, Some(link)) => reply[6] = link,
                _ => (reply[6], reply[7]) = (percent, power),
            }
            let broken = reply.clone();
            reply[16] = checksum(&reply);
            vec![broken, reply]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(mouse(Some(1), 82, 0), "82% · Not charging");
        assert_eq!(mouse(None, 82, 1), "82% · Charging");
        assert_eq!(mouse(Some(0), 82, 0), "Off");
        assert_eq!(mouse(Some(1), 101, 0), "Unavailable");
    }
}
