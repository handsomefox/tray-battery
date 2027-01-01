//! What the app draws by itself: the [`meter`] in the tray and the [`panel`].
//! Pictures are drawn at the exact size that Windows asks for, so they stay
//! sharp at every display scale.
//!
//! In the panel, red is a low battery, green is one that charges, and everything
//! else is neutral. The icon has no space for numbers, so its colors show the
//! level.

pub(crate) mod meter;
pub(crate) mod panel;

use crate::battery::Level;

/// Whether the background is light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// The light theme needs darker colors to stand out.
    fn level(self, level: Level) -> Color {
        Color::rgb(match (self, level) {
            (Self::Dark, Level::Full) => 0x5f_df8c,
            (Self::Dark, Level::Medium) => 0xf7_cf46,
            (Self::Dark, Level::Low) => 0xff_9a3d,
            (Self::Dark, Level::Empty) => 0xff_5c66,
            (Self::Light, Level::Full) => 0x1b_9e4b,
            (Self::Light, Level::Medium) => 0xc9_9700,
            (Self::Light, Level::Low) => 0xd9_6a00,
            (Self::Light, Level::Empty) => 0xd1_2f3a,
        })
    }

    /// The colors that Windows uses for errors and for success.
    fn low(self) -> Color {
        Color::rgb(match self {
            Self::Dark => 0xff_99a4,
            Self::Light => 0xc4_2b1c,
        })
    }

    fn charging(self) -> Color {
        Color::rgb(match self {
            Self::Dark => 0x6c_cb5f,
            Self::Light => 0x0f_7b0f,
        })
    }

    /// For text, outlines, and everything that is neither low nor charging.
    fn ink(self) -> Color {
        Color::rgb(match self {
            Self::Dark => 0xff_ffff,
            Self::Light => 0x1a_1a1a,
        })
    }
}

/// A lightning bolt.
const BOLT: &[(f32, f32)] = &[
    (0.70, 0.0),
    (0.0, 0.58),
    (0.42, 0.58),
    (0.30, 1.0),
    (1.0, 0.40),
    (0.58, 0.40),
];

/// Red, green, blue, and alpha from 0 to 1, with the colors multiplied by
/// alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Color([f32; 4]);

impl Color {
    const CLEAR: Self = Self([0.0; 4]);

    /// Converts from `0xRRGGBB`.
    pub(crate) fn rgb(value: u32) -> Self {
        let [_, red, green, blue] = value.to_be_bytes();
        Self([red, green, blue, 255].map(|channel| f32::from(channel) / 255.0))
    }

    fn faded(self, opacity: f32) -> Self {
        Self(self.0.map(|channel| channel * opacity))
    }

    /// Moves this color toward `other`, by a `share` from 0 to 1.
    fn mix(self, other: Self, share: f32) -> Self {
        self.faded(1.0 - share).plus(other.faded(share))
    }

    fn plus(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] + other.0[index]))
    }

    /// The color as Windows wants it, `0x00BBGGRR`. It ignores alpha.
    pub(crate) fn to_colorref(self) -> u32 {
        let [blue, green, red, _] = to_bytes(self);
        u32::from_be_bytes([0, blue, green, red])
    }
}

/// A rectangle in pixels.
#[derive(Clone, Copy)]
struct Rect {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Rect {
    /// Shrinks the rectangle on every side.
    fn inset(self, by: f32) -> Self {
        Self {
            left: self.left + by,
            top: self.top + by,
            width: self.width - 2.0 * by,
            height: self.height - 2.0 * by,
        }
    }
}

enum Outline {
    /// A rectangle whose corners have this radius.
    Rounded(f32),
    /// Corners as shares of the width and height.
    Polygon(&'static [(f32, f32)]),
}

struct Shape {
    bounds: Rect,
    outline: Outline,
    color: Color,
}

impl Shape {
    fn rounded(bounds: Rect, radius: f32, color: Color) -> Self {
        Self {
            bounds,
            outline: Outline::Rounded(radius.min(bounds.width / 2.0).min(bounds.height / 2.0)),
            color,
        }
    }

    fn polygon(bounds: Rect, corners: &'static [(f32, f32)], color: Color) -> Self {
        Self {
            bounds,
            outline: Outline::Polygon(corners),
            color,
        }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        let bounds = self.bounds;
        match self.outline {
            Outline::Rounded(radius) => {
                // The distance from the center, past the part with straight edges.
                let past = |position: f32, start: f32, length: f32| {
                    ((position - start - length / 2.0).abs() - (length / 2.0 - radius)).max(0.0)
                };
                let x = past(x, bounds.left, bounds.width);
                let y = past(y, bounds.top, bounds.height);
                x * x + y * y <= radius * radius
            }
            Outline::Polygon(corners) => {
                let x = (x - bounds.left) / bounds.width;
                let y = (y - bounds.top) / bounds.height;
                // Count the edges to the right. Inside, the count is odd.
                let next = corners.iter().cycle().skip(1);
                let crossed = corners.iter().zip(next).filter(|((x1, y1), (x2, y2))| {
                    (*y1 > y) != (*y2 > y) && x < x1 + (x2 - x1) * (y - y1) / (y2 - y1)
                });
                crossed.count() % 2 == 1
            }
        }
    }
}

/// A picture, by rows from the top.
#[derive(Debug, PartialEq)]
pub(crate) struct Image {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pixels: Vec<Color>,
}

impl Image {
    /// Draws shapes on a transparent background. Where they overlap, only the
    /// last one shows, so a clear shape cuts a hole into the ones before it.
    fn draw(width: usize, height: usize, shapes: &[Shape]) -> Self {
        // Take the average color of 8 x 8 points in each pixel, which smooths
        // the edges.
        const STEPS: u8 = 8;
        let offsets = || (0..STEPS).map(|step| (f32::from(step) + 0.5) / f32::from(STEPS));
        let pixels = (0..width * height).map(|index| {
            let (left, top) = (to_float(index % width), to_float(index / width));
            offsets()
                .flat_map(|dy| offsets().map(move |dx| (left + dx, top + dy)))
                .filter_map(|(x, y)| shapes.iter().rev().find(|shape| shape.contains(x, y)))
                .fold(Color::CLEAR, |sum, shape| sum.plus(shape.color))
                .faded(1.0 / f32::from(STEPS * STEPS))
        });
        Self {
            width,
            height,
            pixels: pixels.collect(),
        }
    }

    /// Four bytes per pixel in the order blue, green, red, alpha, as an icon
    /// needs them.
    pub(crate) fn to_icon_bytes(&self) -> Vec<u8> {
        // An icon wants the colors before the multiplication by alpha.
        let original = |Color([red, green, blue, alpha])| {
            let divisor = if alpha > 0.0 { alpha } else { 1.0 };
            Color([red / divisor, green / divisor, blue / divisor, alpha])
        };
        self.pixels
            .iter()
            .copied()
            .map(original)
            .flat_map(to_bytes)
            .collect()
    }

    /// Like [`to_icon_bytes`](Self::to_icon_bytes), with the colors multiplied
    /// by alpha, as `AlphaBlend` needs them.
    pub(crate) fn to_premultiplied_bytes(&self) -> Vec<u8> {
        self.pixels.iter().copied().flat_map(to_bytes).collect()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to a byte first"
)]
fn to_bytes(Color([red, green, blue, alpha]): Color) -> [u8; 4] {
    [blue, green, red, alpha].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Converts a pixel position. Pictures are far below the 24 bits that an `f32`
/// holds exactly.
#[expect(clippy::cast_precision_loss, reason = "pictures are small")]
fn to_float(value: usize) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(width: f32, height: f32) -> Rect {
        Rect {
            left: 0.0,
            top: 0.0,
            width,
            height,
        }
    }

    fn red() -> Color {
        Color::rgb(0xff_0000)
    }

    #[test]
    fn a_partly_covered_pixel_keeps_its_color_and_gets_transparent() {
        let image = Image::draw(1, 1, &[Shape::rounded(rect(0.5, 1.0), 0.0, red())]);
        assert_eq!(image.to_icon_bytes(), [0, 0, 255, 128]);
        assert_eq!(image.to_premultiplied_bytes(), [0, 0, 128, 128]);
    }

    #[test]
    fn later_shapes_replace_earlier_ones() {
        let shapes = [
            Shape::rounded(rect(2.0, 2.0), 0.0, red()),
            Shape::rounded(rect(1.0, 1.0), 0.0, Color::CLEAR),
            Shape::rounded(rect(2.0, 2.0), 1.0, Color::CLEAR),
        ];
        let alpha = |count| {
            let bytes = Image::draw(2, 2, &shapes[..count]).to_icon_bytes();
            [bytes[3], bytes[7]]
        };
        assert_eq!(alpha(1), [255, 255]);
        assert_eq!(alpha(2), [0, 255]);
        // Only the rounded-off corners are left.
        assert!((1..100).contains(&alpha(3)[1]));
    }

    #[test]
    fn windows_wants_the_channels_reversed() {
        assert_eq!(Color::rgb(0x12_3456).to_colorref(), 0x56_3412);
    }

    #[test]
    fn polygons_scale_with_their_bounds() {
        const TRIANGLE: &[(f32, f32)] = &[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let image = Image::draw(8, 8, &[Shape::polygon(rect(8.0, 8.0), TRIANGLE, red())]);
        let bytes = image.to_icon_bytes();
        let alpha = |x: usize, y: usize| bytes[(y * 8 + x) * 4 + 3];
        assert_eq!([alpha(0, 7), alpha(7, 0)], [255, 0]);
    }
}
