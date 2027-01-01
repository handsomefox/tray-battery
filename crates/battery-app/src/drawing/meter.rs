//! The tray icon: one row of four segments for each model on it.
//!
//! When a row has a power mark, every row leaves space for one at the left.

use super::symbol::BOLT;
use super::{Image, Rect, Shape, Theme, to_float};
use crate::battery::{Battery, Level, Power};

/// A 16-pixel icon still shows five rows apart from each other.
pub(crate) const MAX_ROWS: usize = 5;

const SEGMENTS: usize = 4;
const EMPTY_OPACITY: f32 = 0.28;

/// A plus sign, for a cable that may not charge.
const PLUS: &[(f32, f32)] = &[
    (0.36, 0.2),
    (0.64, 0.2),
    (0.64, 0.42),
    (1.0, 0.42),
    (1.0, 0.58),
    (0.64, 0.58),
    (0.64, 0.8),
    (0.36, 0.8),
    (0.36, 0.58),
    (0.0, 0.58),
    (0.0, 0.42),
    (0.36, 0.42),
];

/// A step of the charging animation, in which a highlight moves over the filled
/// segments. The first step has no highlight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Frame(usize);

impl Frame {
    pub(crate) fn next(self) -> Self {
        Self((self.0 + 1) % (SEGMENTS + 1))
    }

    fn highlights(self, segment: usize) -> bool {
        self.0 == segment + 1
    }
}

/// Draws the meter. A row without a battery keeps its place, so that the other
/// rows do not move. Returns `None` if there is nothing to show in any row.
pub(crate) fn draw(
    rows: &[Option<Battery>],
    frame: Frame,
    side: usize,
    theme: Theme,
) -> Option<Image> {
    if rows.iter().all(Option::is_none) {
        return None;
    }
    let layout = Layout::new(rows, side);
    let mut shapes = Vec::new();
    for (row, battery) in rows.iter().enumerate() {
        let filled = battery.map_or(0, |battery| filled_segments(battery.charge.level()));
        for segment in 0..SEGMENTS {
            let color = match battery {
                Some(battery) if segment < filled => {
                    let color = theme.level(battery.charge.level());
                    if battery.is_filling() && frame.highlights(segment) {
                        color.mix(theme.ink(), 0.65)
                    } else {
                        color
                    }
                }
                _ => theme.ink().faded(EMPTY_OPACITY),
            };
            let cell = layout.segment(row, segment);
            let radius = cell.width.min(cell.height) / 4.0;
            shapes.push(Shape::rounded(cell, radius, color));
        }
        if let Some(corners) = battery.and_then(mark) {
            shapes.push(Shape::polygon(layout.mark(row), corners, theme.ink()));
        }
    }
    Some(Image::draw(side, &shapes))
}

/// The positions in whole pixels, which keeps every edge sharp.
struct Layout {
    /// Zero when no row has a power mark.
    mark_width: usize,
    segment_width: usize,
    segment_gap: usize,
    left: usize,
    row_height: usize,
    row_gap: usize,
    top: usize,
}

impl Layout {
    fn new(rows: &[Option<Battery>], side: usize) -> Self {
        // One pixel of a 16-pixel icon.
        let unit = (side / 16).max(1);
        let has_mark = rows
            .iter()
            .flatten()
            .any(|battery| mark(*battery).is_some());
        let gaps = unit * (SEGMENTS - 1);
        let reserved = if has_mark { side / 5 + unit } else { 0 };
        let segment_width = (side - reserved - gaps) / SEGMENTS;
        let spare = side - segment_width * SEGMENTS - gaps;
        // With a mark, the segments line up with the right edge.
        let (left, mark_width) = if has_mark {
            (spare, (spare - unit).min(side / 4))
        } else {
            (spare / 2, 0)
        };

        let row_gap = if rows.len() <= 3 { 2 * unit } else { unit };
        let row_gaps = row_gap * (rows.len() - 1);
        // One or two rows would otherwise be taller than they are wide.
        let row_height = ((side - row_gaps) / rows.len()).min(side / 2);
        Self {
            mark_width,
            segment_width,
            segment_gap: unit,
            left,
            row_height,
            row_gap,
            top: (side - row_height * rows.len() - row_gaps) / 2,
        }
    }

    fn cell(&self, row: usize, left: usize, width: usize) -> Rect {
        Rect {
            left: to_float(left),
            top: to_float(self.top + row * (self.row_height + self.row_gap)),
            width: to_float(width),
            height: to_float(self.row_height),
        }
    }

    fn segment(&self, row: usize, segment: usize) -> Rect {
        let left = self.left + segment * (self.segment_width + self.segment_gap);
        self.cell(row, left, self.segment_width)
    }

    /// Centers a mark in its cell, at most as wide as the cell is tall and at
    /// most 1.75 times as tall as it is wide.
    fn mark(&self, row: usize) -> Rect {
        let cell = self.cell(row, 0, self.mark_width);
        let width = cell.width.min(cell.height);
        let height = cell.height.min(width * 1.75);
        Rect {
            left: cell.left + (cell.width - width) / 2.0,
            top: cell.top + (cell.height - height) / 2.0,
            width,
            height,
        }
    }
}

/// The corners of the power mark.
fn mark(battery: Battery) -> Option<&'static [(f32, f32)]> {
    match battery.power? {
        Power::Charging => Some(BOLT),
        Power::CableConnected => Some(PLUS),
        Power::OnBattery | Power::NotCharging | Power::Full => None,
    }
}

fn filled_segments(level: Level) -> usize {
    match level {
        Level::Empty => 1,
        Level::Low => 2,
        Level::Medium => 3,
        Level::Full => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::{Charge, Percentage};

    fn battery(percent: u8, power: Power) -> Battery {
        Battery {
            charge: Charge::Exact(Percentage::new(percent).unwrap()),
            power: Some(power),
        }
    }

    fn dark(rows: &[Option<Battery>], frame: Frame) -> Option<Image> {
        draw(rows, frame, 16, Theme::Dark)
    }

    #[test]
    fn a_row_without_a_reading_keeps_its_place() {
        let low = Some(battery(10, Power::OnBattery));
        let image = dark(&[low, None, low], Frame::default()).unwrap();
        let bytes = image.to_icon_bytes();
        // The middle of the first segment of each row.
        let colors = [2, 8, 13].map(|y| bytes[(y * image.side + 2) * 4..][..4].to_vec());
        let red = vec![0x66, 0x5c, 0xff, 255];
        assert_eq!(colors, [red.clone(), vec![255, 255, 255, 71], red]);
        assert_eq!(dark(&[None, None], Frame::default()), None);
        assert_eq!(dark(&[], Frame::default()), None);
    }

    #[test]
    fn every_row_count_fits_every_icon_size() {
        for side in [16, 20, 24, 28, 32, 40, 48, 64] {
            for count in 1..=MAX_ROWS {
                for power in [Power::OnBattery, Power::Charging] {
                    let layout = Layout::new(&vec![Some(battery(90, power)); count], side);
                    let last = layout.segment(count - 1, SEGMENTS - 1);
                    assert!(last.left + last.width <= to_float(side));
                    assert!(last.top + last.height <= to_float(side));
                    assert!(last.width >= 2.0 && last.height >= 2.0);
                    let mark = layout.mark(0);
                    assert!(mark.width == 0.0 || mark.left + mark.width < to_float(layout.left));
                }
            }
        }
    }

    #[test]
    fn only_a_filling_battery_is_animated() {
        let first = Frame::default();
        let moves = |battery| dark(&[Some(battery)], first) != dark(&[Some(battery)], first.next());
        assert!(moves(battery(86, Power::Charging)));
        assert!(!moves(battery(86, Power::CableConnected)));
        assert!(!moves(battery(100, Power::Charging)));
    }
}
