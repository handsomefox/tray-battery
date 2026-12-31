//! INZONE audio status over the receiver's 64-byte input/output collection.
use super::{Battery, Power};

const REPORT_SIZE: usize = 64;
const AUDIO_STATUS: u8 = 0x06;
const COMMAND: usize = 9;
const CHARGE_FLAG: usize = 14;
const LEVEL: usize = 15;

// Fixed PC-mode status frame, including the receiver's trailing check byte.
const STATUS_FRAME: &[u8] = &[
    0x02,
    0x0c,
    0x01,
    0x00,
    0xfc,
    0x08,
    0x96,
    0xc3,
    0x41,
    AUDIO_STATUS,
    0x01,
    0x01,
    0x00,
    0xa2,
];

fn sony_request() -> [u8; REPORT_SIZE] {
    let mut report = [0; REPORT_SIZE];
    report[..STATUS_FRAME.len()].copy_from_slice(STATUS_FRAME);
    report
}

fn sony_reply(report: &[u8]) -> Option<Battery> {
    let report: &[u8; REPORT_SIZE] = report.try_into().ok()?;
    if report[COMMAND] != AUDIO_STATUS {
        return None;
    }
    Battery::new(report[LEVEL], Power::from_flag(report[CHARGE_FLAG])?)
}

pub(super) const DEVICE: super::Device = super::Device {
    model: super::Model::Inzone,
    key: "inzone-h9-ii",
    name: "Sony INZONE H9 II",
    short: "INZONE",
    default_enabled: true,
    #[cfg(windows)]
    source: super::Source::Hid(&[super::Target {
        id: "vid_054c&pid_0fa8",
        connection: super::Connection::Wireless,
        probe: super::Probe::Reports(|io| {
            const TIMEOUT: std::time::Duration = std::time::Duration::from_millis(1200);
            if io.input_size() != REPORT_SIZE {
                return None;
            }
            io.query(sony_request(), TIMEOUT, sony_reply)
        }),
    }]),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headset_status() {
        let mut report = sony_request();
        assert_eq!(
            &report[..14],
            &[2, 12, 1, 0, 252, 8, 150, 195, 65, 6, 1, 1, 0, 162]
        );
        assert!(report[14..].iter().all(|&b| b == 0));
        report[14..16].copy_from_slice(&[1, 86]);
        assert_eq!(sony_reply(&report).unwrap().to_string(), "86% · Charging");
        assert_eq!(sony_reply(&report[..63]), None);
        for (offset, value) in [(9, 7), (14, 2), (15, 101)] {
            let mut bad = report;
            bad[offset] = value;
            assert_eq!(sony_reply(&bad), None);
        }
    }
}
