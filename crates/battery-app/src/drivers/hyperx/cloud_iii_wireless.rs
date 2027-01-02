//! `HyperX` Cloud III Wireless, through its USB receiver. Two other headsets
//! answer the same queries.

use std::ops::RangeInclusive;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::VENDOR;
use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::{Device, Driver, Kind, Source};
use crate::hid::{Access, Capabilities, Handle, HardwareId, wait_for};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device {
    key: "cloud-iii-wireless",
    name: "HyperX Cloud III Wireless",
    kind: Kind::Headset,
    hardware: &[
        HardwareId::receiver(VENDOR, 0x05b7).on_interface(3),
        // The interface number of these is not known, so the size of the
        // reports finds the right one.
        HardwareId::receiver(VENDOR, 0x0c9d),
        HardwareId::receiver(VENDOR, 0x0fcc),
    ],
    source: Source::Hid(&Cloud {
        report_sizes: 62..=62,
    }),
};

const REPORT_ID: u8 = 0x66;
const REPLY_TIMEOUT: Duration = Duration::from_millis(600);

/// The receiver sends this on its own when the headset turns on or off. It can
/// arrive in place of the answer to [`Query::Connected`], with the same value.
const CONNECTION_EVENT: u8 = 0x0d;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Query {
    /// 1 while the headset is on.
    Connected = 0x82,
    Percent = 0x89,
    /// 1 while a cable is in. The headset does not say whether it charges.
    Cable = 0x8a,
}

impl Query {
    fn ask(self, handle: &mut dyn Handle) -> Option<u8> {
        let mut request = vec![0; handle.capabilities().output_size];
        request[0] = REPORT_ID;
        request[1] = self as u8;
        handle.write(&request).ok()?;
        wait_for(handle, REPLY_TIMEOUT, |report| self.parse(report))
    }

    fn parse(self, report: &[u8]) -> Option<u8> {
        let &[REPORT_ID, command, ..] = report else {
            return None;
        };
        let is_answer =
            command == self as u8 || (self == Self::Connected && command == CONNECTION_EVENT);
        let value = match self {
            Self::Connected | Self::Cable => 2,
            Self::Percent => 4,
        };
        report.get(value).copied().filter(|_| is_answer)
    }
}

/// A headset with this protocol, by the size of its reports.
pub(super) struct Cloud {
    pub(super) report_sizes: RangeInclusive<usize>,
}

impl Driver for Cloud {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        self.report_sizes.contains(&collection.output_size) && collection.input_size > 0
    }

    fn read(&self, _: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        query(handle).unwrap_or(Status::Unavailable)
    }
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    if Query::Connected.ask(handle)? != 1 {
        return Some(Status::Off);
    }
    let percent = Percentage::new(Query::Percent.ask(handle)?)?;
    let power = match Query::Cable.ask(handle) {
        Some(0) => Some(Power::OnBattery),
        Some(1) => Some(Power::CableConnected),
        _ => None,
    };
    Some(Status::Battery(Battery {
        charge: Charge::Exact(percent),
        power,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    const REPORT_SIZE: usize = 62;
    const COLLECTION: Capabilities = Capabilities {
        usage: crate::hid::Usage { page: 0, id: 0 },
        input_size: REPORT_SIZE,
        output_size: REPORT_SIZE,
        feature_size: 0,
    };

    fn headset(connected: u8, percent: u8, cable: Option<u8>) -> Option<Status> {
        let headset = Fake::new(ANY, COLLECTION).responding(move |request, input| {
            assert_eq!(request.len(), REPORT_SIZE);
            assert_eq!(request[0], 0x66);
            input.extend(match request[1] {
                0x82 => Some(vec![0x66, 0x82, connected]),
                0x89 => Some(vec![0x66, 0x89, 0, 0, percent]),
                0x8a => cable.map(|cable| vec![0x66, 0x8a, cable]),
                query => panic!("unknown query {query:#x}"),
            });
            Ok(())
        });
        query(&mut &headset)
    }

    fn text(status: Option<Status>) -> String {
        status.and_then(Status::battery).unwrap().to_string()
    }

    #[test]
    fn reads_the_level_and_the_cable() {
        assert_eq!(text(headset(1, 77, Some(0))), "77% · On battery");
        assert_eq!(text(headset(1, 77, Some(1))), "77% · Cable connected");
        assert_eq!(text(headset(1, 77, None)), "77%");
    }

    #[test]
    fn a_headset_that_is_off_has_no_reading() {
        assert_eq!(headset(0, 77, Some(0)), Some(Status::Off));
        assert_eq!(headset(1, 101, Some(0)), None);
    }

    #[test]
    fn answers_match_their_query() {
        assert_eq!(Query::Percent.parse(&[0x66, 0x89, 0, 0, 77]), Some(77));
        assert_eq!(Query::Percent.parse(&[0x66, 0x89]), None);
        assert_eq!(Query::Percent.parse(&[0x66, 0x8a, 1, 0, 77]), None);
        assert_eq!(Query::Percent.parse(&[0x65, 0x89, 0, 0, 77]), None);
        assert_eq!(Query::Connected.parse(&[0x66, 0x0d, 1]), Some(1));
        assert_eq!(Query::Cable.parse(&[0x66, 0x0d, 1]), None);
    }
}
