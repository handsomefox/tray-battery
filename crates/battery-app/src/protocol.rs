//! Status reports only. All offsets include the HID report ID.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Battery {
    percent: u8,
    charging: Option<bool>,
}

impl Battery {
    pub(super) fn label(&self) -> String {
        let state = match self.charging {
            Some(true) => "Charging",
            Some(false) => "Not charging",
            None => "Charge state unknown",
        };
        format!("{}% · {state}", self.percent)
    }
}

pub(super) fn sony_request() -> [u8; 64] {
    let mut report = [0; 64];
    report[..14].copy_from_slice(&[2, 12, 1, 0, 252, 8, 150, 195, 65, 6, 1, 1, 0, 162]);
    report
}

pub(super) fn sony_reply(report: &[u8]) -> Option<Battery> {
    (report.len() == 64 && report[9] == 6 && report[14] <= 1 && report[15] <= 100).then(|| {
        Battery {
            percent: report[15],
            charging: Some(report[14] == 1),
        }
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Query {
    Level = 0x80,
    Charging = 0x84,
}

impl Query {
    fn request(self, size: usize) -> Vec<u8> {
        let mut packet = vec![0; size];
        packet[2] = 0x1f;
        packet[6..9].copy_from_slice(&[2, 7, self as u8]);
        packet[89] = packet[3..=88].iter().fold(0, |sum, byte| sum ^ byte);
        packet
    }

    fn read(self, size: usize, exchange: &mut impl FnMut(&mut [u8], u64) -> bool) -> Option<u8> {
        let mut result = None;
        for delay in [80, 150, 250, 500] {
            let mut packet = self.request(size);
            if !exchange(&mut packet, delay) {
                continue;
            }
            if packet[1] == 5 {
                return None;
            }
            result = (packet[1] == 2
                && packet[7] == 7
                && packet[8] == self as u8
                && (self == Self::Level || packet[10] <= 1))
                .then_some(packet[10]);
            if result.is_some() && !(self == Self::Level && result == Some(0)) {
                break;
            }
        }
        result
    }
}

pub(super) fn razer(
    size: usize,
    wired: bool,
    mut exchange: impl FnMut(&mut [u8], u64) -> bool,
) -> Option<Battery> {
    if size < 91 {
        return None;
    }
    let raw = Query::Level.read(size, &mut exchange)?;
    // A sleeping wireless mouse can return zero even with a full battery.
    if raw == 0 && !wired {
        return None;
    }
    Some(Battery {
        percent: u8::try_from((u16::from(raw) * 100 + 127) / 255).ok()?,
        charging: Query::Charging
            .read(size, &mut exchange)
            .map(|flag| flag == 1),
    })
}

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
        assert_eq!(sony_reply(&report).unwrap().label(), "86% · Charging");
        assert_eq!(sony_reply(&report[..63]), None);
        for (offset, value) in [(9, 7), (14, 2), (15, 101)] {
            let mut bad = report;
            bad[offset] = value;
            assert_eq!(sony_reply(&bad), None);
        }
    }

    fn mouse(raw: u8, flag: u8, wired: bool) -> Option<Battery> {
        razer(93, wired, |packet, _| {
            assert_eq!(packet.len(), 93);
            assert_eq!(&packet[..8], &[0, 0, 31, 0, 0, 0, 2, 7]);
            assert_eq!(packet[89], if packet[8] == 128 { 0x85 } else { 0x81 });
            packet[1] = 2;
            packet[10] = match packet[8] {
                128 => raw,
                132 => flag,
                _ => unreachable!(),
            };
            true
        })
    }

    #[test]
    fn mouse_states() {
        assert_eq!(mouse(166, 0, false).unwrap().label(), "65% · Not charging");
        assert_eq!(mouse(255, 1, true).unwrap().label(), "100% · Charging");
        assert_eq!(mouse(0, 1, true).unwrap().percent, 0);
        assert_eq!(mouse(0, 0, false), None);
        assert_eq!(
            mouse(128, 2, false),
            Some(Battery {
                percent: 50,
                charging: None
            })
        );
        assert_eq!(razer(90, true, |_, _| unreachable!()), None);
    }

    #[test]
    fn retries_stale_and_zero_reports_but_stops_on_failure() {
        let mut delays = vec![];
        let reading = razer(91, false, |packet, delay| {
            delays.push(delay);
            packet[1] = 2;
            match delays.len() {
                1 => packet[8] = 132,
                2 => packet[10] = 0,
                3 => packet[10] = 200,
                _ => packet[1] = 5,
            }
            true
        });
        assert_eq!(delays, [80, 150, 250, 80]);
        assert_eq!(
            reading,
            Some(Battery {
                percent: 78,
                charging: None
            })
        );
    }
}
