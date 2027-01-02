//! The battery request of the Void and HS70 headsets.
//!
//! What the bytes mean comes from the Linux driver `hid-corsair-void`.

use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::request::{Protocol, ask};
use crate::hid::{Access, Handle};
use crate::reading::Status;

pub(super) const VOID: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        matches!(collection.usage.page, 0xffc5 | 0xff00)
            && collection.output_size >= REQUEST.len()
            && collection.input_size > 0
    },
    read: |_, handle| query(handle),
};

/// Asks for the report with the ID in the second byte.
const REQUEST: [u8; 2] = [0xc9, REPORT_ID];
const REPORT_ID: u8 = 0x64;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    const IS_MICROPHONE_UP: u8 = 1 << 7;
    /// How much too high the level is while the headset charges. It stops at
    /// 100, so above 46% the real level is higher than the estimate.
    const EXCESS: u8 = 54;
    let [_, _, level, _, state, ..] = ask(handle, &REQUEST, &[REPORT_ID])?;
    let level = level & !IS_MICROPHONE_UP;
    let (charge, power) = match state {
        0 => return Some(Status::Off),
        // Normal, low, and critical.
        1..=3 => (Charge::Exact(Percentage::new(level)?), Power::NotCharging),
        4 => (Charge::Exact(Percentage::FULL), Power::Full),
        5 => {
            let level = Percentage::new(level.saturating_sub(EXCESS))?;
            (Charge::Estimate(level), Power::Charging)
        }
        _ => return None,
    };
    Some(Status::Battery(Battery {
        charge,
        power: Some(power),
    }))
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn headset(level: u8, state: u8) -> String {
        read(
            "corsair-void-pro",
            0,
            collection(0xffc5, 1, 20),
            move |request| {
                assert_eq!(request[..2], [0xc9, 0x64]);
                vec![vec![0x64, 0, level, 177, state]]
            },
        )
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(65, 1), "65% · Not charging");
        // The microphone is up.
        assert_eq!(headset(0x80 + 12, 2), "12% · Not charging");
        assert_eq!(headset(84, 5), "~30% · Charging");
        assert_eq!(headset(100, 4), "100% · Full");
        assert_eq!(headset(0, 0), "Off");
    }
}
