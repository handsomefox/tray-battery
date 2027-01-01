//! The battery next to a reading in the menu, and the marks that it shares with
//! the meter.

use super::{Color, Image, Rect, Shape, Theme, to_float};
use crate::battery::{Battery, Charge, Level, Power};

/// A lightning bolt.
pub(super) const BOLT: &[(f32, f32)] = &[
    (0.70, 0.0),
    (0.0, 0.58),
    (0.42, 0.58),
    (0.30, 1.0),
    (1.0, 0.40),
    (0.58, 0.40),
];

/// Draws a battery that is as full as the reading. Without a reading, it draws
/// a faint outline.
pub(crate) fn draw(battery: Option<Battery>, side: usize, theme: Theme) -> Image {
    // The measurements below are for 16 pixels.
    let scale = to_float(side) / 16.0;
    let rect = |left, top, width, height| Rect {
        left: left * scale,
        top: top * scale,
        width: width * scale,
        height: height * scale,
    };
    let ink = theme.ink();
    let outline = ink.faded(if battery.is_some() { 0.8 } else { 0.35 });
    let case = rect(0.0, 4.0, 14.0, 8.0);
    let mut shapes = vec![
        Shape::rounded(case, 2.0 * scale, outline),
        Shape::rounded(case.inset(scale), scale, Color::CLEAR),
        Shape::rounded(rect(14.5, 6.0, 1.0, 4.0), 0.5 * scale, outline),
    ];
    if let Some(battery) = battery {
        let inside = case.inset(2.0 * scale);
        let charge = Rect {
            // An empty battery still shows a sliver of its color.
            width: (inside.width * fill_share(battery.charge)).max(scale),
            ..inside
        };
        let color = theme.level(battery.charge.level());
        shapes.push(Shape::rounded(charge, 0.5 * scale, color));
        if battery.power == Some(Power::Charging) {
            // The gap around the bolt separates it from the charge.
            let gap = rect(2.5, 1.0, 9.0, 14.0);
            shapes.push(Shape::polygon(gap, BOLT, Color::CLEAR));
            shapes.push(Shape::polygon(rect(4.0, 2.5, 6.0, 11.0), BOLT, ink));
        }
    }
    Image::draw(side, &shapes)
}

fn fill_share(charge: Charge) -> f32 {
    match charge {
        Charge::Exact(percent) | Charge::Estimate(percent) => f32::from(percent.get()) / 100.0,
        Charge::Coarse(Level::Empty) => 0.1,
        Charge::Coarse(Level::Low) => 0.35,
        Charge::Coarse(Level::Medium) => 0.65,
        Charge::Coarse(Level::Full) => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::Percentage;

    #[test]
    fn the_battery_fills_with_the_charge() {
        /// Counts the pixels with the color of the charge.
        fn filled(battery: Option<Battery>) -> usize {
            let bytes = draw(battery, 64, Theme::Dark).to_icon_bytes();
            let (pixels, _) = bytes.as_chunks();
            let is_filled = |[blue, green, red, alpha]: &&[u8; 4]| {
                *alpha == 255 && [*blue, *green, *red] != [255; 3]
            };
            pixels.iter().filter(is_filled).count()
        }
        let widths = [0, 20, 50, 100].map(|percent| {
            filled(Some(Battery {
                charge: Charge::Exact(Percentage::new(percent).unwrap()),
                power: None,
            }))
        });
        assert_eq!(filled(None), 0);
        assert!(widths[0] > 0);
        assert!(widths.is_sorted_by(|a, b| a < b), "{widths:?}");
    }
}
