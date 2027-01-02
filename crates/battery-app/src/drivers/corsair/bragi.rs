//! The protocol of newer Corsair devices. Corsair calls it Bragi.
//!
//! Every device has numbered properties. A request names a target: the USB
//! device itself, or one of the seven devices behind a receiver. Only ever read
//! properties. A write can turn off what the device stores.

use std::ops::RangeInclusive;
use std::time::Duration;

use crate::battery::Power;
use crate::drivers::request::{Protocol, Reply, exact, next, send};
use crate::hid::{Access, Capabilities, Handle};
use crate::reading::Status;

/// A device on a cable, or one that has its receiver to itself.
pub(super) const BRAGI: Protocol = Protocol {
    access: Access::ReadWrite,
    supports,
    read: |_, handle| Bragi::connect(handle)?.battery(Target::SELF),
};

pub(super) fn supports(collection: Capabilities) -> bool {
    const SIZES: RangeInclusive<usize> = 64..=65;
    collection.usage.is_vendor_defined()
        && SIZES.contains(&collection.input_size)
        && SIZES.contains(&collection.output_size)
}

const REPLY_TIMEOUT: Duration = Duration::from_millis(300);

/// The command that reads a property.
const READ: u8 = 0x02;
const DONE: u8 = 0x00;

#[derive(Clone, Copy)]
pub(super) enum Property {
    /// Tenths of a percent.
    Battery = 0x0f,
    Charger = 0x10,
    Product = 0x12,
    /// A bit for each device behind a receiver. The lowest one is the receiver.
    Children = 0x36,
}

/// Who a request is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Target(u8);

impl Target {
    pub(super) const SELF: Self = Self(0x08);
    const COUNT: u8 = 7;

    /// The devices in an answer to [`Property::Children`].
    pub(super) fn children(mask: u32) -> impl Iterator<Item = Self> {
        (1..=Self::COUNT)
            .filter(move |child| mask & (1 << child) != 0)
            .map(|child| Self(Self::SELF.0 | child))
    }

    /// Replies name their sender without the highest bit.
    fn sender(self) -> u8 {
        self.0 & !Self::SELF.0
    }
}

/// Where a message starts in a report.
#[derive(Clone, Copy)]
struct Framing {
    /// What comes before the target in a request.
    header: &'static [u8],
    /// Where the sender is in a reply.
    sender: usize,
}

impl Framing {
    /// For a collection that numbers its reports.
    const NUMBERED: Self = Self {
        header: &[0x02],
        sender: 1,
    };
    const PREFIXED: Self = Self {
        header: &[0x00, 0x02],
        sender: 2,
    };
    /// What the newest receivers use.
    const PLAIN: Self = Self {
        header: &[0x00],
        sender: 1,
    };
}

/// An open connection to a device that answered.
pub(super) struct Bragi<'a> {
    handle: &'a mut dyn Handle,
    framing: Framing,
}

impl<'a> Bragi<'a> {
    /// Finds the framing that the device answers to.
    pub(super) fn connect(handle: &'a mut dyn Handle) -> Option<Self> {
        const NUMBERED_SIZE: usize = 64;
        let first = if handle.capabilities().output_size == NUMBERED_SIZE {
            Framing::NUMBERED
        } else {
            Framing::PREFIXED
        };
        // A refusal is an answer as well.
        let framing = [first, Framing::PLAIN]
            .into_iter()
            .find(|framing| ask(handle, *framing, Target::SELF, Property::Product).is_some())?;
        Some(Self { handle, framing })
    }

    /// Returns `None` when the device does not answer or does not have the
    /// property.
    pub(super) fn get(&mut self, target: Target, property: Property) -> Option<u32> {
        let reply = ask(self.handle, self.framing, target, property)?;
        match reply[self.framing.sender + 2..] {
            [DONE, a, b, c, d, ..] => Some(u32::from_le_bytes([a, b, c, d])),
            _ => None,
        }
    }

    pub(super) fn battery(&mut self, target: Target) -> Option<Status> {
        const TRIES: usize = 3;
        const FULL: u32 = 1000;
        // A reply does not say which property it is for. So another program's
        // answer can come first, and it is rarely a valid level.
        let level = (0..TRIES)
            .filter_map(|_| self.get(target, Property::Battery))
            .find(|level| (1..=FULL).contains(level))?;
        let power = match self.get(target, Property::Charger) {
            Some(1) => Some(Power::Charging),
            Some(2) => Some(Power::NotCharging),
            Some(3) => Some(Power::Full),
            _ => None,
        };
        exact(u8::try_from((level + 5) / 10).ok()?, power)
    }
}

/// Returns the reply, which can be a refusal.
fn ask(
    handle: &mut dyn Handle,
    framing: Framing,
    target: Target,
    property: Property,
) -> Option<Reply> {
    let request = [framing.header, &[target.0, READ, property as u8]].concat();
    send(handle, &request)?;
    let start = framing.sender;
    next(handle, REPLY_TIMEOUT, |reply| {
        reply[start..].starts_with(&[target.sender(), READ])
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::drivers::request::tests::{collection, read};

    pub(in super::super) const COLLECTION: Capabilities = collection(0xff42, 1, 65);

    /// The answer of a device with the newest framing. `property` returns the
    /// value for a sender and a property.
    pub(in super::super) fn answer(
        request: &[u8],
        property: impl Fn(u8, u8) -> Option<u16>,
    ) -> Vec<Vec<u8>> {
        let &[0, target @ (8..), 2, id, ..] = request else {
            return Vec::new();
        };
        let [low, high] = property(target & 7, id).unwrap_or_default().to_le_bytes();
        let status = if property(target & 7, id).is_some() {
            0
        } else {
            5
        };
        vec![vec![0, target & 7, 2, status, low, high, 0, 0]]
    }

    #[test]
    fn a_device_on_a_cable_answers_for_itself() {
        let mouse = |charger| {
            read("corsair-m75-wireless", 0, COLLECTION, move |request| {
                answer(request, |sender, property| match (sender, property) {
                    (0, 0x0f) => Some(734),
                    (0, 0x10) => Some(charger),
                    _ => None,
                })
            })
        };
        assert_eq!(mouse(1), "73% · Charging");
        assert_eq!(mouse(2), "73% · Not charging");
        assert_eq!(mouse(3), "73% · Full");
        assert_eq!(mouse(0), "73%");
    }

    #[test]
    fn older_devices_repeat_the_report_id() {
        let text = read(
            "corsair-virtuoso-rgb-wireless",
            0,
            collection(0xff42, 1, 64),
            |request| {
                assert_eq!(request[..3], [2, 8, 2]);
                let value: [u8; 2] = match request[3] {
                    0x0f => [0xe8, 0x03],
                    0x10 => [3, 0],
                    _ => [0, 0],
                };
                // A message about something else comes first.
                vec![vec![3, 1, 1], vec![2, 0, 2, 0, value[0], value[1], 0, 0]]
            },
        );
        assert_eq!(text, "100% · Full");
    }
}
