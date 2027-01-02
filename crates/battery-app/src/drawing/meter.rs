//! The tray icon: one battery for each model on it, or plain bars when there
//! are too many for an outline.
//!
//! When a row has a power mark, every row leaves space for one at the left.

use super::{BOLT, Color, Image, Rect, Shape, Theme, to_float};
use crate::battery::{Battery, Charge, Level, Percentage, Power};

/// A 16-pixel icon still shows five rows apart from each other.
pub(crate) const MAX_ROWS: usize = 5;
/// An outline needs two pixels of the height of a row.
const MAX_OUTLINES: usize = 2;
/// A bright outline would draw the eye away from the color of the charge.
const OUTLINE_OPACITY: f32 = 0.45;

/// A device that reports only levels has this many.
pub(super) const LEVELS: usize = 4;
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

/// A step of the charging animation, in which a highlight moves over the
/// charge. The first step has no highlight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Frame(u8);

impl Frame {
    /// The highlight covers one of this many parts of the charge.
    const PARTS: u8 = 4;

    pub(crate) fn next(self) -> Self {
        Self((self.0 + 1) % (Self::PARTS + 1))
    }

    /// The part of the charge with the highlight.
    fn highlight(self, charge: Rect) -> Option<Rect> {
        let part = f32::from(self.0.checked_sub(1)?);
        let width = charge.width / f32::from(Self::PARTS);
        Some(Rect {
            left: charge.left + part * width,
            width,
            ..charge
        })
    }
}

/// Draws the meter. A row without a battery keeps its place, so that the other
/// rows do not move. A battery at `low_limit` or less is red. Returns `None` if
/// there is nothing to show in any row.
pub(crate) fn draw(
    rows: &[Option<Battery>],
    low_limit: Percentage,
    frame: Frame,
    side: usize,
    theme: Theme,
) -> Option<Image> {
    if rows.iter().all(Option::is_none) {
        return None;
    }
    let layout = Layout::new(rows, side);
    let mut shapes = Vec::new();
    for (index, battery) in rows.iter().enumerate() {
        let row = layout.row(index);
        // Without a reading, the outline is as faint as the empty part of a bar.
        let empty = theme.ink().faded(EMPTY_OPACITY);
        let space = if rows.len() <= MAX_OUTLINES {
            let ink = if battery.is_some() {
                theme.ink().faded(OUTLINE_OPACITY)
            } else {
                empty
            };
            layout.add_outline(row, ink, &mut shapes)
        } else {
            shapes.push(Shape::rounded(row, row.height / 3.0, empty));
            row
        };
        let Some(battery) = battery else {
            continue;
        };
        let charge = Rect {
            // Whole pixels keep the edge sharp. An empty battery shows one.
            width: (space.width * share(battery.charge))
                .round()
                .max(layout.unit),
            ..space
        };
        let radius = space.height / 3.0;
        let color = theme.level(battery.charge.level(low_limit));
        shapes.push(Shape::rounded(charge, radius.min(layout.unit), color));
        if battery.is_filling()
            && let Some(part) = frame.highlight(charge)
        {
            shapes.push(Shape::rounded(part, 0.0, color.mix(theme.ink(), 0.65)));
        }
        if let Some(corners) = mark(*battery) {
            shapes.push(Shape::polygon(layout.mark(row), corners, theme.ink()));
        }
    }
    Some(Image::draw(side, side, &shapes))
}

/// How full a battery is, from 0 to 1.
fn share(charge: Charge) -> f32 {
    match charge {
        Charge::Exact(percent) | Charge::Estimate(percent) => f32::from(percent.get()) / 100.0,
        Charge::Coarse(level) => to_float(filled_levels(level)) / to_float(LEVELS),
    }
}

/// The positions in whole pixels, which keeps every edge sharp.
struct Layout {
    side: usize,
    /// One pixel of a 16-pixel icon.
    unit: f32,
    /// The space for the power marks, or zero when no row has one.
    left: usize,
    row_height: usize,
    row_gap: usize,
    top: usize,
}

impl Layout {
    fn new(rows: &[Option<Battery>], side: usize) -> Self {
        let unit = (side / 16).max(1);
        let has_mark = rows
            .iter()
            .flatten()
            .any(|battery| mark(*battery).is_some());
        let row_gap = if rows.len() <= 3 { 2 * unit } else { unit };
        let row_gaps = row_gap * (rows.len() - 1);
        // One row would otherwise be as tall as it is wide.
        let row_height = ((side - row_gaps) / rows.len()).min(side / 2);
        Self {
            side,
            unit: to_float(unit),
            left: if has_mark { side / 5 + unit } else { 0 },
            row_height,
            row_gap,
            top: (side - row_height * rows.len() - row_gaps) / 2,
        }
    }

    fn row(&self, index: usize) -> Rect {
        Rect {
            left: to_float(self.left),
            top: to_float(self.top + index * (self.row_height + self.row_gap)),
            width: to_float(self.side - self.left),
            height: to_float(self.row_height),
        }
    }

    /// Draws an empty battery, with its contact at the right. Returns the space
    /// in it.
    fn add_outline(&self, row: Rect, ink: Color, shapes: &mut Vec<Shape>) -> Rect {
        let case = Rect {
            width: row.width - self.unit,
            ..row
        };
        let third = self.row_height / 3;
        // As many pixels above it as below it.
        let contact = third + (self.row_height - third) % 2;
        shapes.push(Shape::rounded(
            Rect {
                left: case.left + case.width,
                top: row.top + (row.height - to_float(contact)) / 2.0,
                width: self.unit,
                height: to_float(contact),
            },
            0.0,
            ink,
        ));
        let space = case.inset(self.unit);
        shapes.push(Shape::rounded(case, 1.5 * self.unit, ink));
        shapes.push(Shape::rounded(space, self.unit / 2.0, Color::CLEAR));
        space
    }

    /// Centers a mark in the space at the left, at most as wide as the row is
    /// tall and at most 1.75 times as tall as it is wide.
    fn mark(&self, row: Rect) -> Rect {
        let space = row.left - self.unit;
        let width = space.min(row.height);
        let height = row.height.min(width * 1.75);
        Rect {
            left: (space - width) / 2.0,
            top: row.top + (row.height - height) / 2.0,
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

pub(super) fn filled_levels(level: Level) -> usize {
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

    fn battery(percent: u8, power: Power) -> Battery {
        Battery {
            charge: Charge::Exact(Percentage::new(percent).unwrap()),
            power: Some(power),
        }
    }

    fn dark(rows: &[Option<Battery>], frame: Frame) -> Option<Image> {
        draw(rows, Percentage::DEFAULT_LOW_LIMIT, frame, 16, Theme::Dark)
    }

    /// The color of a pixel, as red, green, blue, and alpha.
    fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
        let bytes = image.to_icon_bytes();
        let start = (y * image.width + x) * 4;
        let [blue, green, red, alpha] = bytes[start..start + 4].try_into().unwrap();
        [red, green, blue, alpha]
    }

    const OUTLINE: [u8; 4] = [255, 255, 255, 115];
    const FAINT: [u8; 4] = [255, 255, 255, 71];
    const CLEAR: [u8; 4] = [0; 4];
    const RED: [u8; 4] = [0xff, 0x5c, 0x66, 255];
    const GREEN: [u8; 4] = [0x5f, 0xdf, 0x8c, 255];

    #[test]
    fn two_models_are_two_batteries() {
        let full = Some(battery(100, Power::OnBattery));
        let low = Some(battery(10, Power::OnBattery));
        let image = dark(&[full, low], Frame::default()).unwrap();
        let line = |y| [0, 2, 7, 13, 14, 15].map(|x| pixel(&image, x, y));
        assert_eq!(line(3), [OUTLINE, GREEN, GREEN, GREEN, OUTLINE, OUTLINE]);
        assert_eq!(line(12), [OUTLINE, CLEAR, CLEAR, CLEAR, OUTLINE, OUTLINE]);
        assert_eq!(pixel(&image, 1, 12), RED);
        // Nothing is between them.
        assert_eq!(pixel(&image, 7, 7), CLEAR);
    }

    #[test]
    fn a_row_without_a_reading_keeps_its_place() {
        let low = Some(battery(10, Power::OnBattery));
        let image = dark(&[low, None, low], Frame::default()).unwrap();
        // The middle of each row, at the left.
        assert_eq!([2, 8, 13].map(|y| pixel(&image, 1, y)), [RED, FAINT, RED]);
        let image = dark(&[low, None], Frame::default()).unwrap();
        assert_eq!([3, 12].map(|y| pixel(&image, 0, y)), [OUTLINE, FAINT]);
        assert_eq!(dark(&[None, None], Frame::default()), None);
        assert_eq!(dark(&[], Frame::default()), None);
    }

    #[test]
    fn the_user_decides_when_a_battery_is_red() {
        let colors = Percentage::LOW_LIMITS.map(|limit| {
            let rows = [Some(battery(18, Power::OnBattery))];
            let image = draw(&rows, limit, Frame::default(), 16, Theme::Dark).unwrap();
            pixel(&image, 1, 8)
        });
        assert_ne!(colors[0], RED);
        assert_eq!(colors[1..], [RED, RED]);
    }

    #[test]
    fn a_level_fills_as_much_as_it_says() {
        let level = |level| Battery {
            charge: Charge::Coarse(level),
            power: None,
        };
        let shares = [Level::Empty, Level::Low, Level::Medium, Level::Full]
            .map(|name| share(level(name).charge));
        assert_eq!(shares, [0.25, 0.5, 0.75, 1.0]);
    }

    #[test]
    fn every_row_count_fits_every_icon_size() {
        for side in [16, 20, 24, 28, 32, 40, 48, 64] {
            for count in 1..=MAX_ROWS {
                for power in [Power::OnBattery, Power::Charging] {
                    let rows = vec![Some(battery(90, power)); count];
                    let layout = Layout::new(&rows, side);
                    let last = layout.row(count - 1);
                    assert!(last.left + last.width <= to_float(side));
                    assert!(last.top + last.height <= to_float(side));
                    assert!(last.width >= 11.0 && last.height >= 2.0);
                    let mut shapes = Vec::new();
                    let space = layout.add_outline(last, Color::CLEAR, &mut shapes);
                    assert!(count > MAX_OUTLINES || space.height >= 5.0);
                    if power == Power::Charging {
                        let mark = layout.mark(last);
                        assert!(mark.width >= 2.0 && mark.left + mark.width < last.left);
                    }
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
