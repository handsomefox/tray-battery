//! Shared by the drivers of devices that answer one short request with one
//! short reply.

use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::Driver;
use crate::battery::{Battery, Charge, Percentage, Power};
use crate::hid::{Access, Capabilities, Handle, HardwareId, wait_for};
use crate::reading::Status;

const REPLY_TIMEOUT: Duration = Duration::from_millis(800);

/// A protocol without variants: how to find the collection that takes its
/// requests, and how to read the battery there.
pub(super) struct Protocol {
    pub(super) access: Access,
    pub(super) supports: fn(Capabilities) -> bool,
    /// Returns `None` when the device gives no answer that makes sense.
    pub(super) read: fn(HardwareId, &mut dyn Handle) -> Option<Status>,
}

impl Driver for Protocol {
    fn access(&self) -> Access {
        self.access
    }

    fn supports(&self, collection: Capabilities) -> bool {
        (self.supports)(collection)
    }

    fn read(&self, hardware: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        (self.read)(hardware, handle).unwrap_or(Status::Unavailable)
    }
}

/// A reply, with the report ID first. Zeros follow a shorter report.
pub(super) type Reply = [u8; 64];

/// Writes a request and returns the next report that starts with `start`.
pub(super) fn ask(handle: &mut dyn Handle, request: &[u8], start: &[u8]) -> Option<Reply> {
    ask_for(handle, request, |reply| reply.starts_with(start))
}

/// Writes a request and returns the next report that `accept` takes.
pub(super) fn ask_for(
    handle: &mut dyn Handle,
    request: &[u8],
    accept: impl Fn(&Reply) -> bool,
) -> Option<Reply> {
    send(handle, request)?;
    next(handle, REPLY_TIMEOUT, accept)
}

/// Writes a request, and fills the rest of the output report with zeros.
pub(super) fn send(handle: &mut dyn Handle, request: &[u8]) -> Option<()> {
    let mut report = vec![0; handle.capabilities().output_size];
    report.get_mut(..request.len())?.copy_from_slice(request);
    handle.write(&report).ok()
}

/// Waits for a report that `accept` takes.
pub(super) fn next(
    handle: &mut dyn Handle,
    timeout: Duration,
    accept: impl Fn(&Reply) -> bool,
) -> Option<Reply> {
    wait_for(handle, timeout, |report| {
        Some(reply(report)).filter(&accept)
    })
}

fn reply(report: &[u8]) -> Reply {
    let mut reply = [0; _];
    for (to, from) in reply.iter_mut().zip(report) {
        *to = *from;
    }
    reply
}

/// Asks for input report `id` every `interval`, at most `tries` times, until
/// `parse` accepts one. Devices with a chip from Airoha keep their answers there
/// and do not send them.
pub(super) fn fetch<T>(
    handle: &mut dyn Handle,
    id: u8,
    tries: usize,
    interval: Duration,
    mut parse: impl FnMut(&[u8]) -> Option<T>,
) -> Option<T> {
    let mut report = vec![0; handle.capabilities().input_size];
    (0..tries).find_map(|_| {
        thread::sleep(interval);
        *report.first_mut()? = id;
        handle.get_input(&mut report).ok()?;
        parse(&report)
    })
}

/// The status of a device that reports a percentage. Returns `None` above 100.
pub(super) fn exact(percent: u8, power: impl Into<Option<Power>>) -> Option<Status> {
    Some(Status::Battery(Battery {
        charge: Charge::Exact(Percentage::new(percent)?),
        power: power.into(),
    }))
}

/// The status of a device that reports a step from 0 to `highest`.
pub(super) fn step(step: u8, highest: u8, power: impl Into<Option<Power>>) -> Option<Status> {
    let percent = u16::from(step) * 100 / u16::from(highest);
    Some(Status::Battery(Battery {
        charge: Charge::Estimate(Percentage::new(u8::try_from(percent).ok()?)?),
        power: power.into(),
    }))
}

/// For a device that says only whether it charges.
pub(super) fn charging(is_charging: bool) -> Power {
    if is_charging {
        Power::Charging
    } else {
        Power::NotCharging
    }
}

/// XOR of every byte, which several protocols use as a checksum.
pub(super) fn xor(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |sum, byte| sum ^ byte)
}

/// A protocol whose device loses its radio link when it is asked too often.
/// Returns the last answer until the next request may go out.
pub(super) struct Rarely(pub(super) Protocol);

/// The answers of the devices that are asked rarely. Two units of one model
/// share an answer.
static ANSWERS: Mutex<Vec<(HardwareId, Instant, Status)>> = Mutex::new(Vec::new());

impl Rarely {
    const INTERVAL: Duration = Duration::from_mins(5);
}

impl Driver for Rarely {
    fn access(&self) -> Access {
        self.0.access()
    }

    fn supports(&self, collection: Capabilities) -> bool {
        self.0.supports(collection)
    }

    fn read(
        &self,
        hardware: HardwareId,
        handle: &mut dyn Handle,
        permission: &AtomicBool,
    ) -> Status {
        let mut answers = ANSWERS.lock().unwrap_or_else(PoisonError::into_inner);
        answers.retain(|(_, time, _)| time.elapsed() < Self::INTERVAL);
        if let Some((.., status)) = answers.iter().find(|(asked, ..)| *asked == hardware) {
            return *status;
        }
        let status = self.0.read(hardware, handle, permission);
        // A device that is off has no radio link to lose.
        if status != Status::Off {
            answers.push((hardware, Instant::now(), status));
        }
        status
    }
}

/// What the tests of the drivers share.
#[cfg(test)]
pub(super) mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::drivers::{Source, by_key};
    use crate::hid::Usage;
    use crate::hid::fake::{ANY, Fake};

    pub(in crate::drivers) const fn collection(page: u16, id: u16, size: usize) -> Capabilities {
        Capabilities {
            usage: Usage { page, id },
            input_size: size,
            output_size: size,
            feature_size: size,
        }
    }

    /// Reads the model `key` on its hardware entry number `entry`. `respond`
    /// gets every request and returns the reports that answer it.
    pub(in crate::drivers) fn read(
        key: &str,
        entry: usize,
        collection: Capabilities,
        respond: impl Fn(&[u8]) -> Vec<Vec<u8>> + 'static,
    ) -> String {
        let fake = Fake::new(ANY, collection).responding(move |report, input: &mut VecDeque<_>| {
            input.extend(respond(report));
            Ok(())
        });
        read_from(key, entry, &fake)
    }

    pub(in crate::drivers) fn read_from(key: &str, entry: usize, fake: &Fake) -> String {
        let device = by_key(key).expect("a model in the catalog");
        let Source::Hid(driver) = device.source else {
            panic!("{key} has no HID driver");
        };
        assert!(driver.supports(fake.capabilities), "{key}");
        let permission = AtomicBool::new(false);
        match driver.read(device.hardware[entry], &mut &*fake, &permission) {
            Status::Battery(battery) => battery.to_string(),
            status => format!("{status:?}"),
        }
    }

    #[test]
    fn a_step_becomes_an_estimate() {
        let text = |value| {
            step(value, 8, None)?
                .battery()
                .map(|battery| battery.to_string())
        };
        assert_eq!(text(8).as_deref(), Some("~100%"));
        assert_eq!(text(3).as_deref(), Some("~37%"));
        assert_eq!(text(9), None);
    }

    #[test]
    fn a_request_must_fit() {
        let fake = Fake::new(ANY, collection(0xff00, 1, 2)).responding(|_, _| Ok(()));
        assert_eq!(send(&mut &fake, &[1, 2]), Some(()));
        assert_eq!(send(&mut &fake, &[1, 2, 3]), None);
    }

    #[test]
    fn a_device_that_is_asked_rarely_keeps_its_answer() {
        static ASKED: AtomicBool = AtomicBool::new(false);
        let driver = Rarely(Protocol {
            access: Access::ReadWrite,
            supports: |_| true,
            read: |_, _| {
                assert!(!ASKED.swap(true, std::sync::atomic::Ordering::Relaxed));
                exact(70, None)
            },
        });
        let fake = Fake::new(ANY, Capabilities::default());
        let hardware = HardwareId::receiver(0, 0);
        let read = || driver.read(hardware, &mut &fake, &AtomicBool::new(false));
        assert!(read().battery().is_some());
        assert!(read().battery().is_some());
    }
}
