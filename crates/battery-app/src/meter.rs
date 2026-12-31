//! A top-down BGRA bitmap for `CreateIcon`. A missing device keeps its row
//! so a sleeping mouse never changes which meter represents the headset.
use crate::drivers::{Battery, Power};

pub(crate) const SIDE: usize = 16;
pub(crate) type Face = [[u32; SIDE]; SIDE];
const MARKER_WIDTH: usize = 3;
const SEGMENTS: usize = 4;
const SEGMENT_WIDTH: usize = 2;
const GUTTER: usize = 1;
const BACKGROUND: u32 = 0xff10_1b28;
const EMPTY: u32 = 0xff40_5164;
const GREEN: u32 = 0xff64_ed99;
const YELLOW: u32 = 0xffff_dc50;
const ORANGE: u32 = 0xffff_9238;
const RED: u32 = 0xffff_515b;
const WHITE: u32 = 0xfffa_fcff;

fn level(percent: u8) -> (usize, u32) {
    match percent {
        0..=20 => (1, RED),
        21..=40 => (2, ORANGE),
        41..=65 => (3, YELLOW),
        _ => (4, GREEN),
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Frame(usize);

impl Frame {
    pub(crate) fn advance(&mut self) {
        // One resting frame before the highlight starts over.
        self.0 = (self.0 + 1) % (SEGMENTS + 1);
    }
}

pub(crate) fn animates(rows: &[Option<Battery>]) -> bool {
    rows.iter()
        .flatten()
        .any(|b| b.power == Power::Charging && b.percent() < 100)
}

pub(crate) fn pixels(rows: &[Option<Battery>], frame: Frame) -> Option<Face> {
    if rows.iter().all(Option::is_none) {
        return None;
    }
    let (height, gap) = match rows.len() {
        1 => (8, 0),
        2 => (6, 2),
        3 => (4, 1),
        _ => return None,
    };
    let used = height * rows.len() + gap * (rows.len() - 1);
    let mut data = [[BACKGROUND; SIDE]; SIDE];
    for (index, &reading) in rows.iter().enumerate() {
        let top = (SIDE - used) / 2 + index * (height + gap);
        draw_row(&mut data[top..top + height], reading, frame);
    }
    Some(data)
}

fn draw_row(row: &mut [[u32; SIDE]], reading: Option<Battery>, frame: Frame) {
    let (count, color) = reading.map_or((0, EMPTY), |b| level(b.percent()));
    for cell in 0..SEGMENTS {
        let x = MARKER_WIDTH + GUTTER + cell * (SEGMENT_WIDTH + GUTTER);
        let ink = if cell >= count {
            EMPTY
        } else if frame.0 == cell + 1 && animates(&[reading]) {
            WHITE
        } else {
            color
        };
        for line in row.iter_mut() {
            line[x..x + SEGMENT_WIDTH].fill(ink);
        }
    }
    let mid = row.len() / 2;
    let center = MARKER_WIDTH / 2;
    match reading.map(|b| b.power) {
        None => row[mid][..MARKER_WIDTH].fill(WHITE),
        Some(Power::Charging | Power::CableConnected) => {
            row[mid][..MARKER_WIDTH].fill(WHITE);
            row[mid - 1][center] = WHITE;
            row[mid + 1][center] = WHITE;
        }
        Some(Power::Unknown) => row[mid][center] = WHITE,
        Some(Power::NotCharging | Power::OnBattery) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_thresholds() {
        for (low, high, steps, color) in [
            (0, 20, 1, RED),
            (21, 40, 2, ORANGE),
            (41, 65, 3, YELLOW),
            (66, 100, 4, GREEN),
        ] {
            for percent in low..=high {
                assert_eq!(level(percent), (steps, color));
            }
        }
    }

    #[test]
    fn missing_low_and_full_are_distinct() {
        let full = Battery::new(100, Power::CableConnected);
        let low = Battery::new(0, Power::NotCharging);
        let face = pixels(&[full, None, low], Frame::default()).unwrap();
        assert_eq!(face[1][13], GREEN);
        assert_eq!(face[2][1], WHITE);
        assert_eq!(face[8][4], EMPTY);
        assert_eq!(face[8][0], WHITE);
        assert_eq!(face[13][4], RED);
        assert_eq!(face[13][7], EMPTY);
        assert!(pixels(&[None, None], Frame::default()).is_none());
    }

    #[test]
    fn only_confirmed_charging_animates_and_the_marker_stays_visible() {
        let charging = Battery::new(86, Power::Charging);
        let cable = Battery::new(70, Power::CableConnected);
        assert!(!animates(&[cable, Battery::new(100, Power::Charging)]));
        let mut frame = Frame::default();
        let rows = [charging, cable];
        let initial = pixels(&rows, frame).unwrap();
        frame.advance();
        let next = pixels(&rows, frame).unwrap();
        assert_ne!(next[1], initial[1]);
        assert_eq!(next[4][1], WHITE);
        assert_eq!(&next[9..], &initial[9..]);
        for _ in 0..SEGMENTS {
            frame.advance();
        }
        assert_eq!(pixels(&rows, frame).unwrap(), initial);
    }
}
