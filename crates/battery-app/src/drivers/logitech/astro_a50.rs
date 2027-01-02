//! Logitech ASTRO A50 headsets, through their base stations.

use std::time::Duration;

use crate::battery::Percentage;
use crate::drivers::request::{Protocol, Reply, ask_for, charging, exact, next, send};
use crate::hid::{Access, Capabilities, Handle};
use crate::reading::Status;

const REPORT_SIZE: usize = 64;

fn takes_reports(collection: Capabilities) -> bool {
    collection.usage.is_vendor_defined()
        && collection.input_size >= REPORT_SIZE
        && collection.output_size >= REPORT_SIZE
}

/// The fourth generation, which still has an ID of ASTRO Gaming.
pub(super) const GEN_4: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: takes_reports,
    read: |_, handle| query_gen_4(handle),
};

fn query_gen_4(handle: &mut dyn Handle) -> Option<Status> {
    const REPORT_ID: u8 = 0x02;
    const DONE: u8 = 0x02;
    const REFUSED: u8 = 0x01;
    const LINK: u8 = 0x54;
    const IS_DOCKED: u8 = 1 << 0;
    const IS_ON: u8 = 1 << 1;
    const BATTERY: u8 = 0x7c;
    const IS_CHARGING: u8 = 1 << 7;
    let mut ask = |command| {
        let reply = ask_for(handle, &[REPORT_ID, command], |reply| {
            reply[0] == REPORT_ID && matches!(reply[1], DONE | REFUSED)
        })?;
        (reply[1] == DONE).then_some(reply[3])
    };
    let link = ask(LINK)?;
    if link & (IS_DOCKED | IS_ON) == 0 {
        return Some(Status::Off);
    }
    let battery = ask(BATTERY)?;
    let percent = battery & !IS_CHARGING;
    let is_docked = link & IS_DOCKED != 0 && percent < Percentage::FULL.get();
    exact(percent, charging(battery & IS_CHARGING != 0 || is_docked))
}

/// The fifth generation and the A50 X.
pub(super) const GEN_5: Protocol = Protocol {
    access: Access::ReadWrite,
    supports: |collection| {
        takes_reports(collection)
            && (collection.usage.page, collection.usage.id) == (0xff32, 0x0074)
    },
    read: |_, handle| query_gen_5(handle),
};

fn query_gen_5(handle: &mut dyn Handle) -> Option<Status> {
    const BATTERY: [u8; 6] = [0x02, 0x0c, 0x03, 0x00, 0x06, 0x0c];
    const SMALLEST_ANSWER: u8 = 6;
    const REPLY_TIMEOUT: Duration = Duration::from_secs(1);
    // The size and the last byte differ in the reply.
    let is_answer = |reply: &Reply| {
        matches!(
            reply,
            [0x02, 0x0c, size, 0x00, 0x06, 0x00 | 0x0c, ..] if *size >= SMALLEST_ANSWER
        )
    };
    send(handle, &BATTERY)?;
    let [_, _, _, _, _, _, percent, _, power, ..] = next(handle, REPLY_TIMEOUT, is_answer)?;
    exact(percent, charging(power != 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::request::tests::{collection, read};

    const BASE: Capabilities = collection(0xff32, 0x0074, REPORT_SIZE);

    fn gen_4(link: u8, battery: u8) -> String {
        read("astro-a50-gen-4", 0, BASE, move |request| {
            let value = match request[..2] {
                [2, 0x54] => link,
                [2, 0x7c] => battery,
                _ => panic!("unknown request {request:x?}"),
            };
            vec![vec![2, 2, 1, value]]
        })
    }

    #[test]
    fn gen_4_says_first_where_the_headset_is() {
        assert_eq!(gen_4(0b10, 60), "60% · Not charging");
        assert_eq!(gen_4(0b01, 0x80 + 60), "60% · Charging");
        assert_eq!(gen_4(0b01, 100), "100% · Not charging");
        assert_eq!(gen_4(0, 60), "Off");
    }

    #[test]
    fn gen_5_answers_in_one_reply() {
        let text = read("astro-a50-gen-5", 0, BASE, |request| {
            assert_eq!(request[..6], [2, 12, 3, 0, 6, 12]);
            let event = vec![2, 12, 4, 0, 7, 0, 1];
            vec![event, vec![2, 12, 6, 0, 6, 0, 83, 0, 1]]
        });
        assert_eq!(text, "83% · Charging");
    }
}
