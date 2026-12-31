//! A top-down BGRA bitmap for `CreateIcon`. A missing device keeps its row
//! so a sleeping mouse never changes which meter represents the headset.
use crate::drivers::{Charge, Level, Power};

pub(crate) const MAX_ROWS: usize = 5;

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

fn level(charge: Charge) -> (usize, u32) {
    match charge {
        Charge::Coarse(Level::Empty) => (1, RED),
        Charge::Coarse(Level::Low) => (2, ORANGE),
        Charge::Coarse(Level::Medium) => (3, YELLOW),
        Charge::Coarse(Level::Full) => (4, GREEN),
        Charge::Numeric(battery) => match battery.percent.get() {
            0..=20 => (1, RED),
            21..=40 => (2, ORANGE),
            41..=65 => (3, YELLOW),
            _ => (4, GREEN),
        },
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

pub(crate) fn animates(rows: &[Option<Charge>]) -> bool {
    rows.iter()
        .flatten()
        .any(|b| matches!(b, Charge::Numeric(battery) if battery.power == Power::Charging && battery.percent.get() < 100))
}

pub(crate) fn pixels(rows: &[Option<Charge>], frame: Frame) -> Option<Face> {
    if rows.iter().all(Option::is_none) {
        return None;
    }
    let (height, gap) = match rows.len() {
        1 => (8, 0),
        2 => (6, 2),
        3 => (4, 1),
        4 => (3, 1),
        MAX_ROWS => (2, 1),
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

fn draw_row(row: &mut [[u32; SIDE]], reading: Option<Charge>, frame: Frame) {
    let (count, color) = reading.map_or((0, EMPTY), level);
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
    match reading.map(|b| match b {
        Charge::Numeric(battery) => battery.power,
        Charge::Coarse(_) => Power::Unknown,
    }) {
        None => row[mid][..MARKER_WIDTH].fill(WHITE),
        Some(Power::Charging | Power::CableConnected) => {
            row[mid][..MARKER_WIDTH].fill(WHITE);
            row[mid - 1][center] = WHITE;
            if let Some(bottom) = row.get_mut(mid + 1) {
                bottom[center] = WHITE;
            }
        }
        Some(Power::Unknown) => row[mid][center] = WHITE,
        Some(Power::NotCharging | Power::OnBattery | Power::Full) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reading(percent: u8, power: Power) -> Option<Charge> {
        crate::drivers::Battery::new(percent, power).map(Charge::Numeric)
    }

    #[test]
    fn controller_levels_and_all_five_rows() {
        for (level_name, expected) in [
            (Level::Empty, 1),
            (Level::Low, 2),
            (Level::Medium, 3),
            (Level::Full, 4),
        ] {
            assert_eq!(level(Charge::Coarse(level_name)).0, expected);
        }
        let row = reading(80, Power::Charging);
        for count in 1..=MAX_ROWS {
            assert!(pixels(&vec![row; count], Frame::default()).is_some());
        }
    }

    #[test]
    fn charge_thresholds() {
        for (low, high, steps, color) in [
            (0, 20, 1, RED),
            (21, 40, 2, ORANGE),
            (41, 65, 3, YELLOW),
            (66, 100, 4, GREEN),
        ] {
            for percent in low..=high {
                assert_eq!(
                    level(reading(percent, Power::OnBattery).unwrap()),
                    (steps, color)
                );
            }
        }
    }

    #[test]
    fn missing_low_and_full_are_distinct() {
        let full = reading(100, Power::CableConnected);
        let low = reading(0, Power::NotCharging);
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
        let charging = reading(86, Power::Charging);
        let cable = reading(70, Power::CableConnected);
        assert!(!animates(&[cable, reading(100, Power::Charging)]));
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
