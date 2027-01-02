//! HID++, the protocol that Logitech devices speak next to their usual reports.
//!
//! A device of version 2 or later has numbered features, such as its name or
//! its battery. An older device, and every receiver, has registers instead. The
//! facts here are those that [Solaar](https://github.com/pwr-Solaar/Solaar)
//! documents.

use std::time::{Duration, Instant};

use crate::hid::{Capabilities, Handle, wait_for};

/// Who a request is for: a slot of a receiver, or the device or the receiver
/// that the handle belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Target(u8);

impl Target {
    pub(super) const DIRECT: Self = Self(0xff);

    /// Receivers have up to six slots, and count them from 1.
    pub(super) const fn slot(number: u8) -> Self {
        Self(number)
    }
}

/// A message holds its ID, the target, two bytes that say what it is about, and
/// parameters. The size and the ID depend on each other.
const SHORT: (u8, usize) = (0x10, 7);
const LONG: (u8, usize) = (0x11, 20);
const HEADER: usize = 4;
pub(super) type Parameters = [u8; LONG.1 - HEADER];

/// The device answers requests from other programs on the same handle. This
/// number in a request tells the replies apart.
const SOFTWARE_ID: u8 = 0x07;

/// A mouse that sleeps can take most of a second to answer.
const REPLY_TIMEOUT: Duration = Duration::from_secs(1);

/// Why a request has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Failure {
    /// The target has registers and no features.
    NoFeatures,
    /// The device or its receiver refused. A receiver does that for a device
    /// that is off or asleep.
    Refused,
    /// Nothing came back.
    Silent,
}

/// A feature number, as Logitech assigns them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Feature(pub(super) u16);

impl Feature {
    /// Finds the other features.
    const ROOT: u8 = 0;
    pub(super) const DEVICE_INFORMATION: Self = Self(0x0003);
    pub(super) const NAME: Self = Self(0x0005);
}

/// A register and how to read it.
#[derive(Clone, Copy)]
pub(super) struct Register {
    read: u8,
    number: u8,
}

impl Register {
    pub(super) const fn short(number: u8) -> Self {
        Self { read: 0x81, number }
    }

    pub(super) const fn long(number: u8) -> Self {
        Self { read: 0x83, number }
    }
}

/// The open collections of one device. Short and long messages can have a
/// collection each, and a reply can arrive on either.
pub(super) struct Channel<'a> {
    handles: Vec<&'a mut dyn Handle>,
}

impl<'a> Channel<'a> {
    pub(super) fn new(handles: Vec<&'a mut dyn Handle>) -> Self {
        Self { handles }
    }

    /// Whether a collection takes HID++ messages.
    pub(super) fn supports(collection: Capabilities) -> bool {
        collection.usage.is_vendor_defined() && [SHORT.1, LONG.1].contains(&collection.output_size)
    }

    /// Whether a collection takes long messages, which every device with
    /// features understands.
    pub(super) fn takes_long(collection: Capabilities) -> bool {
        Self::supports(collection) && collection.output_size == LONG.1
    }

    /// Returns where the target keeps a feature, or `None` if it has none.
    pub(super) fn find(&mut self, target: Target, feature: Feature) -> Result<Option<u8>, Failure> {
        let [index, ..] = self.call(target, Feature::ROOT, 0, &feature.0.to_be_bytes())?;
        Ok((index != Feature::ROOT).then_some(index))
    }

    /// Calls a function of the feature at `index`.
    pub(super) fn call(
        &mut self,
        target: Target,
        index: u8,
        function: u8,
        parameters: &[u8],
    ) -> Result<Parameters, Failure> {
        let size = if self.takes(LONG) { LONG } else { SHORT };
        let request = [index, function << 4 | SOFTWARE_ID];
        self.send(size, target, request, parameters, |_| true)
    }

    /// Reads a register. A long one has several entries, and repeats in the
    /// reply which one it is.
    pub(super) fn read(
        &mut self,
        target: Target,
        register: Register,
        parameters: &[u8],
    ) -> Result<Parameters, Failure> {
        let request = [register.read, register.number];
        let is_long = register.read == Register::long(0).read;
        self.send(SHORT, target, request, parameters, |reply| {
            !is_long || reply.first() == parameters.first()
        })
    }

    fn takes(&self, (_, size): (u8, usize)) -> bool {
        self.handles
            .iter()
            .any(|handle| handle.capabilities().output_size == size)
    }

    fn send(
        &mut self,
        (id, size): (u8, usize),
        target: Target,
        request: [u8; 2],
        parameters: &[u8],
        is_ours: impl Fn(&Parameters) -> bool,
    ) -> Result<Parameters, Failure> {
        let mut message = vec![id, target.0, request[0], request[1]];
        message.extend(parameters);
        message.resize(size, 0);
        self.handles
            .iter_mut()
            .find(|handle| handle.capabilities().output_size == size)
            .and_then(|handle| handle.write(&message).ok())
            .ok_or(Failure::Silent)?;
        self.wait(|reply| {
            parse(reply, target, request).filter(|answer| answer.as_ref().map_or(true, &is_ours))
        })
    }

    /// Takes turns between the collections until one has the reply.
    fn wait(
        &mut self,
        parse: impl Fn(&[u8]) -> Option<Result<Parameters, Failure>>,
    ) -> Result<Parameters, Failure> {
        const TURN: Duration = Duration::from_millis(10);
        let deadline = Instant::now() + REPLY_TIMEOUT;
        while Instant::now() < deadline {
            for handle in &mut self.handles {
                if let Some(answer) = wait_for(&mut **handle, TURN, &parse) {
                    return answer;
                }
            }
        }
        Err(Failure::Silent)
    }
}

/// Returns `None` for a message that answers something else.
fn parse(reply: &[u8], target: Target, request: [u8; 2]) -> Option<Result<Parameters, Failure>> {
    /// Takes the place of the first byte of the request in an error.
    const REGISTER_ERROR: u8 = 0x8f;
    const FEATURE_ERROR: u8 = 0xff;
    /// The error for a request that only a newer device understands.
    const UNKNOWN_REQUEST: u8 = 0x01;

    let &[id, from, first, second, ref rest @ ..] = reply else {
        return None;
    };
    if ![SHORT.0, LONG.0].contains(&id) || from != target.0 {
        return None;
    }
    if [first, second] == request {
        let mut parameters = Parameters::default();
        let length = rest.len().min(parameters.len());
        parameters[..length].copy_from_slice(&rest[..length]);
        return Some(Ok(parameters));
    }
    let &[error_second, code, ..] = rest else {
        return None;
    };
    if [second, error_second] != request {
        return None;
    }
    match (first, code) {
        (REGISTER_ERROR, UNKNOWN_REQUEST) => Some(Err(Failure::NoFeatures)),
        (REGISTER_ERROR | FEATURE_ERROR, _) => Some(Err(Failure::Refused)),
        _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::hid::Usage;
    use crate::hid::fake::{ANY, Fake};

    pub(in crate::drivers::logitech) const fn collection((_, size): (u8, usize)) -> Capabilities {
        Capabilities {
            usage: Usage {
                page: 0xff00,
                id: 1,
            },
            input_size: size,
            output_size: size,
            feature_size: 0,
        }
    }

    pub(in crate::drivers::logitech) const LONG_COLLECTION: Capabilities = collection(LONG);
    pub(in crate::drivers::logitech) const SHORT_COLLECTION: Capabilities = collection(SHORT);

    #[test]
    fn a_reply_matches_its_request() {
        let slot = Target::slot(2);
        let parse = |reply: &[u8]| parse(reply, slot, [0x08, 0x17]);
        let mut expected = Parameters::default();
        expected[..3].copy_from_slice(&[55, 4, 1]);
        assert_eq!(parse(&[0x11, 2, 0x08, 0x17, 55, 4, 1]), Some(Ok(expected)));
        // Another slot, and a reply to another program.
        assert_eq!(parse(&[0x11, 3, 0x08, 0x17, 55, 4, 1]), None);
        assert_eq!(parse(&[0x11, 2, 0x08, 0x12, 55, 4, 1]), None);
        for (reply, expected) in [
            ([0x10, 2, 0x8f, 0x08, 0x17, 0x01, 0], Failure::NoFeatures),
            ([0x10, 2, 0x8f, 0x08, 0x17, 0x09, 0], Failure::Refused),
            ([0x11, 2, 0xff, 0x08, 0x17, 0x01, 0], Failure::Refused),
        ] {
            assert_eq!(parse(&reply), Some(Err(expected)));
        }
    }

    #[test]
    fn replies_can_arrive_on_the_other_collection() {
        // A receiver takes short messages and answers with long ones.
        let long = Fake::new(ANY, LONG_COLLECTION)
            .sending([vec![0x11, 0xff, 0x83, 0xb5, 0x40, 2, b'M', b'X']]);
        let short = Fake::new(ANY, SHORT_COLLECTION).responding(|request, input| {
            assert_eq!(*request, [0x10, 0xff, 0x83, 0xb5, 0x41, 0, 0]);
            // The long message above is about the slot before this one.
            input.push_back(vec![0x10, 0xff, 0x8f, 0x83, 0xb5, 0x03, 0]);
            Ok(())
        });
        let (mut long, mut short) = (&long, &short);
        let mut channel = Channel::new(vec![&mut long, &mut short]);
        let reply = channel.read(Target::DIRECT, Register::long(0xb5), &[0x41]);
        assert_eq!(reply, Err(Failure::Refused));
    }
}
