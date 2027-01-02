//! What the lines of the panel look like.

use super::super::meter::{LEVELS, filled_levels};
use super::super::{BOLT, Color, Image, Rect, Shape, Theme, to_float};
use super::{Align, Area, Attention, Entrance, Face, Item, Layout, SIDE, Scale, Target};
use crate::battery::Charge;
use crate::labels::{Row, Tone};
use crate::pages::{End, Entry, Line, Page, Start};

// In units of 1/96 inch.
const ICON: i32 = 20;
const TEXT_LEFT: i32 = 60;
const NAME_HEIGHT: i32 = 20;
const DETAIL_HEIGHT: i32 = 16;
const READING_TOP: i32 = 9;
const BAR_TOP: i32 = 52;
const BAR_HEIGHT: i32 = 3;
const LINE: i32 = 1;
/// The widest charge, with its bolt.
const CHARGE_WIDTH: i32 = 90;
const SWITCH_WIDTH: i32 = 40;
const SWITCH_HEIGHT: i32 = 20;
const RADIO: i32 = 18;
const KNOB: i32 = 12;
const CHEVRON_WIDTH: i32 = 18;
/// The widest text in front of a chevron.
const VALUE_WIDTH: i32 = 70;
const CORNER: i32 = 4;
const FOCUS_BORDER: i32 = 2;
const THUMB_WIDTH: i32 = 2;

const INFO: char = '\u{e946}';
const GEAR: char = '\u{e713}';
const ARROW_BACK: char = '\u{e72b}';
const CHEVRON: char = '\u{e76c}';

impl Layout {
    /// Lists what to draw. `fills` has the share of the bar of each entry that
    /// is filled, which can be on its way to the charge.
    pub(crate) fn draw(
        &self,
        page: &Page,
        fills: &[f32],
        attention: Attention,
        palette: &Palette,
        entrance: Entrance,
    ) -> Vec<Item> {
        let shift = entrance.shift;
        let faded = palette.faded(entrance.share);
        let whole = Area {
            left: 0,
            top: 0,
            width: self.width,
            height: self.height,
        };
        let mut painter = Painter {
            scale: self.scale,
            palette: &faded,
            items: vec![Item::Fill(whole, palette.background)],
        };
        for (((index, entry), fill), area) in (0..).zip(&page.entries).zip(fills).zip(&self.entries)
        {
            if area.bottom() <= self.view.top || area.top >= self.view.bottom() {
                continue;
            }
            let area = Area {
                left: area.left + shift,
                ..*area
            };
            if entry.takes_focus() {
                let border = self.scale.pixels(CORNER);
                let inner = Area {
                    left: area.left + border,
                    width: area.width - 2 * border,
                    height: area.height - self.scale.pixels(LINE),
                    ..area
                };
                painter.highlight(inner, Target::Entry(index), attention);
            }
            painter.entry(area, entry, *fill);
        }
        // These cover the lines that are only partly in the view.
        for (top, bottom) in [(0, self.view.top), (self.view.bottom(), self.height)] {
            let area = Area {
                top,
                height: bottom - top,
                ..whole
            };
            painter.items.push(Item::Fill(area, palette.background));
        }
        if let (Some(title), Some(back)) = (page.title, self.back()) {
            let left = self.scale.pixels(TEXT_LEFT);
            let area = Area {
                left: left + shift,
                width: whole.width - left - self.scale.pixels(SIDE),
                ..back
            };
            painter.text(area, Face::Title, Align::Left, faded.text, title);
        }
        // The rest does not come in with the page.
        painter.palette = palette;
        if let Some(footer) = self.footer() {
            painter.footer(footer);
        }
        for (target, symbol) in [
            (Target::Back, ARROW_BACK),
            (Target::Info, INFO),
            (Target::Gear, GEAR),
        ] {
            if let Some(area) = self.area(target) {
                painter.highlight(area, target, attention);
                painter.symbol(area, Face::Symbol, palette.text, symbol);
            }
        }
        if self.length > self.view.height {
            painter.thumb(self);
        }
        painter.items
    }
}

struct Painter<'a> {
    scale: Scale,
    palette: &'a Palette,
    items: Vec<Item>,
}

impl Painter<'_> {
    fn pixels(&self, units: i32) -> i32 {
        self.scale.pixels(units)
    }

    fn text(&mut self, area: Area, face: Face, align: Align, color: Color, text: &str) {
        self.items.push(Item::Text {
            area,
            face,
            align,
            color,
            text: text.to_owned(),
            mark: None,
        });
    }

    fn symbol(&mut self, area: Area, face: Face, color: Color, symbol: char) {
        self.text(area, face, Align::Center, color, &symbol.to_string());
    }

    fn picture(&mut self, left: i32, top: i32, image: Image) {
        self.items.push(Item::Picture { left, top, image });
    }

    fn footer(&mut self, area: Area) {
        self.items.push(Item::Fill(area, self.palette.footer));
        let line = Area {
            height: self.pixels(LINE),
            ..area
        };
        self.items.push(Item::Fill(line, self.palette.line));
    }

    /// Shows that a target is under the pointer, or that the Enter key would
    /// activate it.
    fn highlight(&mut self, area: Area, target: Target, attention: Attention) {
        let inside = if attention.hovered == Some(target) {
            self.palette.hover
        } else if matches!(target, Target::Info | Target::Gear) {
            self.palette.footer
        } else {
            self.palette.background
        };
        if attention.focused == Some(target) {
            let border = self.pixels(FOCUS_BORDER);
            self.rounded(area, self.palette.text);
            let inner = Area {
                left: area.left + border,
                top: area.top + border,
                width: area.width - 2 * border,
                height: area.height - 2 * border,
            };
            self.rounded(inner, inside);
        } else if attention.hovered == Some(target) {
            self.rounded(area, inside);
        }
    }

    /// Fills a rectangle with rounded corners. Only the corners are pictures,
    /// because drawing those pixel by pixel takes long.
    fn rounded(&mut self, area: Area, color: Color) {
        let radius = self.pixels(CORNER);
        let middle = Area {
            left: area.left + radius,
            width: area.width - 2 * radius,
            ..area
        };
        self.items.push(Item::Fill(middle, color));
        for (left, x) in [(area.left, 0), (area.right() - radius, radius)] {
            let side = Area {
                left,
                top: area.top + radius,
                width: radius,
                height: area.height - 2 * radius,
            };
            self.items.push(Item::Fill(side, color));
            for (top, y) in [(area.top, 0), (area.bottom() - radius, radius)] {
                // A quarter of a circle.
                let circle = Rect {
                    left: -to_f32(x),
                    top: -to_f32(y),
                    width: to_f32(2 * radius),
                    height: to_f32(2 * radius),
                };
                let shape = Shape::rounded(circle, to_f32(radius), color);
                self.picture(left, top, draw(radius, radius, &[shape]));
            }
        }
    }

    /// Shows which part of a long page is visible.
    fn thumb(&mut self, layout: &Layout) {
        let share = |pixels: i32| pixels * layout.view.height / layout.length;
        let width = self.pixels(THUMB_WIDTH);
        let area = Area {
            left: layout.view.right() - 2 * width,
            top: layout.view.top + share(layout.scroll),
            width,
            height: share(layout.view.height),
        };
        self.items.push(Item::Fill(area, self.palette.old));
    }

    fn entry(&mut self, area: Area, entry: &Entry, fill: f32) {
        match &entry.line {
            Line::Reading(row) => self.reading(area, row, fill),
            Line::Heading(text) => {
                let area = self.inside(area, SIDE);
                let low = Area {
                    top: area.top + self.pixels(CORNER),
                    ..area
                };
                self.text(low, Face::Title, Align::Left, self.palette.text, text);
            }
            Line::Message(text) => {
                let area = self.inside(area, SIDE);
                self.text(area, Face::Name, Align::Center, self.palette.detail, text);
            }
            Line::Supported(kind, name, detail) => {
                let color = self.palette.text;
                let column = self.icon_column(area);
                self.symbol(column, Face::Symbol, color, kind.picture());
                let text = self.inside(area, TEXT_LEFT);
                self.name_and_detail(text, name, color, detail, true);
            }
            Line::Choice {
                start,
                name,
                detail,
                end,
            } => {
                let is_enabled = entry.action.is_some();
                let color = if is_enabled {
                    self.palette.text
                } else {
                    self.palette.old
                };
                let column = self.icon_column(area);
                match start {
                    Start::Picture(symbol) => {
                        self.symbol(column, Face::Symbol, color, *symbol);
                    }
                    Start::Radio(is_chosen) => self.radio(column, *is_chosen, is_enabled),
                }
                let mut text = self.inside(area, TEXT_LEFT);
                text.width -= self.end(text, *end);
                self.name_and_detail(text, name, color, detail, is_enabled);
            }
        }
    }

    /// The part of an area from `left` to the space at the right.
    fn inside(&self, area: Area, left: i32) -> Area {
        let left = self.pixels(left);
        Area {
            left: area.left + left,
            width: area.width - left - self.pixels(SIDE),
            ..area
        }
    }

    fn icon_column(&self, area: Area) -> Area {
        Area {
            left: area.left + self.pixels(SIDE),
            width: self.pixels(ICON),
            ..area
        }
    }

    /// Centers both lines, or the name if there is no detail.
    fn name_and_detail(
        &mut self,
        area: Area,
        name: &str,
        color: Color,
        detail: &str,
        is_enabled: bool,
    ) {
        if detail.is_empty() {
            self.text(area, Face::Name, Align::Left, color, name);
            return;
        }
        let first = self.pixels(NAME_HEIGHT);
        let second = self.pixels(DETAIL_HEIGHT);
        let top = Area {
            top: area.top + (area.height - first - second) / 2,
            height: first,
            ..area
        };
        let bottom = Area {
            top: top.bottom(),
            height: second,
            ..area
        };
        let detail_color = if is_enabled {
            self.palette.detail
        } else {
            self.palette.old_detail
        };
        self.text(top, Face::Name, Align::Left, color, name);
        self.text(bottom, Face::Detail, Align::Left, detail_color, detail);
    }

    /// Draws what is at the right edge of an area. Returns the width that it
    /// needs.
    fn end(&mut self, area: Area, end: End) -> i32 {
        match end {
            End::Nothing => 0,
            End::Switch(is_on) => {
                let (width, height) = (self.pixels(SWITCH_WIDTH), self.pixels(SWITCH_HEIGHT));
                let knob = self.pixels(KNOB);
                let space = (height - knob) / 2;
                let knob_left = if is_on { width - space - knob } else { space };
                let image = self.control(width, height, is_on, true, (knob_left, knob));
                let top = area.top + (area.height - height) / 2;
                self.picture(area.right() - width, top, image);
                width + self.pixels(KNOB)
            }
            End::Page(visibility) => {
                let chevron = self.pixels(CHEVRON_WIDTH);
                let value = self.pixels(VALUE_WIDTH);
                let detail = self.palette.detail;
                let at = |right: i32, width: i32| Area {
                    left: right - width,
                    width,
                    ..area
                };
                // The symbol is centered, so its right edge needs to go out.
                let overhang = (chevron - self.pixels(Face::Chevron.size())) / 2;
                let symbol = at(area.right() + overhang, chevron);
                self.symbol(symbol, Face::Chevron, detail, CHEVRON);
                let Some(visibility) = visibility else {
                    return area.right() - symbol.left;
                };
                let value = at(symbol.left, value);
                let text = visibility.to_string();
                self.text(value, Face::Detail, Align::Right, detail, &text);
                area.right() - value.left
            }
        }
    }

    fn radio(&mut self, column: Area, is_chosen: bool, is_enabled: bool) {
        let side = self.pixels(RADIO);
        let knob = if is_chosen {
            self.pixels(KNOB) - 2 * self.pixels(LINE)
        } else {
            0
        };
        let image = self.control(side, side, is_chosen, is_enabled, ((side - knob) / 2, knob));
        self.picture(
            column.left + (column.width - side) / 2,
            column.top + (column.height - side) / 2,
            image,
        );
    }

    /// Draws a switch or a round button with a knob in it.
    fn control(
        &self,
        width: i32,
        height: i32,
        is_on: bool,
        is_enabled: bool,
        (knob_left, knob): (i32, i32),
    ) -> Image {
        let palette = self.palette;
        let bounds = Rect {
            left: 0.0,
            top: 0.0,
            width: to_f32(width),
            height: to_f32(height),
        };
        let round = |bounds: Rect, color| Shape::rounded(bounds, bounds.height / 2.0, color);
        let border = if is_enabled {
            palette.detail
        } else {
            palette.old
        };
        let mut shapes = if is_on {
            vec![round(bounds, palette.accent)]
        } else {
            let inner = bounds.inset(to_f32(self.pixels(LINE)));
            vec![round(bounds, border), round(inner, Color::CLEAR)]
        };
        let knob_bounds = Rect {
            left: to_f32(knob_left),
            top: to_f32(height - knob) / 2.0,
            width: to_f32(knob),
            height: to_f32(knob),
        };
        if knob > 0 {
            let color = if is_on { palette.on_accent } else { border };
            shapes.push(round(knob_bounds, color));
        }
        draw(width, height, &shapes)
    }

    fn reading(&mut self, area: Area, row: &Row, fill: f32) {
        let palette = self.palette;
        let is_old = row.tone == Tone::Old;
        let (color, detail_color) = if is_old {
            (palette.old, palette.old_detail)
        } else {
            (palette.text, palette.detail)
        };
        let inside = self.inside(area, TEXT_LEFT);
        let name = Area {
            top: area.top + self.pixels(READING_TOP),
            width: inside.width - self.pixels(CHARGE_WIDTH),
            height: self.pixels(NAME_HEIGHT),
            ..inside
        };
        let detail = Area {
            top: name.bottom(),
            height: self.pixels(DETAIL_HEIGHT),
            ..name
        };
        // The picture and the charge are centered on the two lines.
        let both = Area {
            height: detail.bottom() - name.top,
            ..name
        };
        let column = self.icon_column(Area {
            left: area.left,
            ..both
        });
        self.symbol(column, Face::Device, color, row.kind.picture());
        self.text(name, Face::Name, Align::Left, color, &row.name);
        self.text(detail, Face::Detail, Align::Left, detail_color, &row.detail);
        if let Some(charge) = row.charge {
            // A word in the size of a number would be too loud.
            let face = match charge {
                Charge::Coarse(_) => Face::Name,
                Charge::Exact(_) | Charge::Estimate(_) => Face::Value,
            };
            let mark = (row.tone == Tone::Charging).then(|| self.bolt(palette.text));
            self.items.push(Item::Text {
                area: Area {
                    left: name.right(),
                    width: inside.right() - name.right(),
                    ..both
                },
                face,
                align: Align::Right,
                color,
                text: charge.to_string(),
                mark,
            });
        }
        let bar = self.bar(inside.width, row, fill);
        self.picture(inside.left, area.top + self.pixels(BAR_TOP), bar);
    }

    fn bolt(&self, color: Color) -> Image {
        let (width, height) = (self.pixels(9), self.pixels(14));
        let bounds = Rect {
            left: 0.0,
            top: 0.0,
            width: to_f32(width),
            height: to_f32(height),
        };
        draw(width, height, &[Shape::polygon(bounds, BOLT, color)])
    }

    /// Draws a thin line with a thicker one on it, as far as the battery is
    /// full. A device that reports only levels gets one piece for each level.
    fn bar(&self, width: i32, row: &Row, fill: f32) -> Image {
        let palette = self.palette;
        let height = self.pixels(BAR_HEIGHT);
        let thin = self.pixels(LINE);
        let track = |left: f32, width: f32| {
            let bounds = Rect {
                left,
                top: to_f32((height - thin) / 2),
                width,
                height: to_f32(thin),
            };
            Shape::rounded(bounds, 0.0, palette.track)
        };
        let color = match row.tone {
            Tone::Normal => palette.fill,
            Tone::Charging => palette.charging,
            Tone::Low => palette.low,
            Tone::Old => palette.old_fill,
        };
        let filled = |left: f32, width: f32| {
            let bounds = Rect {
                left,
                top: 0.0,
                width: width.max(to_f32(height)),
                height: to_f32(height),
            };
            Shape::rounded(bounds, to_f32(height) / 2.0, color)
        };
        let whole = to_f32(width);
        let shapes: Vec<Shape> = match row.charge {
            None => vec![track(0.0, whole)],
            Some(Charge::Exact(_) | Charge::Estimate(_)) => {
                vec![track(0.0, whole), filled(0.0, whole * fill)]
            }
            Some(Charge::Coarse(level)) => {
                let gap = to_f32(self.pixels(BAR_HEIGHT));
                let step = (whole + gap) / to_float(LEVELS);
                (0..LEVELS)
                    .map(|segment| {
                        let left = step * to_float(segment);
                        if segment < filled_levels(level) {
                            filled(left, step - gap)
                        } else {
                            track(left, step - gap)
                        }
                    })
                    .collect()
            }
        };
        draw(width, height, &shapes)
    }
}

/// The share of a bar that a row fills.
pub(crate) fn fill_share(row: &Row) -> f32 {
    row.charge
        .and_then(Charge::percentage)
        .map_or(0.0, |percent| f32::from(percent.get()) / 100.0)
}

fn draw(width: i32, height: i32, shapes: &[Shape]) -> Image {
    let pixels = |length: i32| usize::try_from(length).unwrap_or(0);
    Image::draw(pixels(width), pixels(height), shapes)
}

#[expect(clippy::cast_precision_loss, reason = "the panel is small")]
fn to_f32(pixels: i32) -> f32 {
    pixels as f32
}

/// The neutral colors are shares of the text color on the background, as in
/// Windows.
#[derive(Clone)]
pub(crate) struct Palette {
    background: Color,
    footer: Color,
    line: Color,
    hover: Color,
    text: Color,
    detail: Color,
    old: Color,
    old_detail: Color,
    track: Color,
    fill: Color,
    old_fill: Color,
    low: Color,
    charging: Color,
    accent: Color,
    /// On top of the accent color.
    on_accent: Color,
}

impl Palette {
    /// `accent` is the color that the user chose in Windows.
    pub(crate) fn new(theme: Theme, accent: Color) -> Self {
        let black = Color::rgb(0);
        let (background, ink) = match theme {
            Theme::Dark => (Color::rgb(0x24_2424), Color::rgb(0xff_ffff)),
            Theme::Light => (Color::rgb(0xf2_f2f2), black),
        };
        let share = |dark: f32, light: f32| {
            let share = match theme {
                Theme::Dark => dark,
                Theme::Light => light,
            };
            background.mix(ink, share)
        };
        let footer = match theme {
            Theme::Dark => background.mix(black, 0.16),
            Theme::Light => background.mix(black, 0.022),
        };
        Self {
            background,
            footer,
            line: share(0.07, 0.07),
            hover: share(0.08, 0.07),
            text: share(1.0, 0.896),
            detail: share(0.786, 0.606),
            old: share(0.45, 0.42),
            old_detail: share(0.545, 0.447),
            track: share(0.24, 0.2),
            fill: share(0.78, 0.6),
            old_fill: share(0.3, 0.27),
            low: theme.low(),
            charging: theme.charging(),
            accent,
            on_accent: match theme {
                Theme::Dark => black,
                Theme::Light => Color::rgb(0xff_ffff),
            },
        }
    }

    /// Lets everything but the surfaces show only by a `share` from 0 to 1.
    fn faded(&self, share: f32) -> Self {
        let mut faded = self.clone();
        for color in [
            &mut faded.text,
            &mut faded.detail,
            &mut faded.old,
            &mut faded.old_detail,
            &mut faded.track,
            &mut faded.fill,
            &mut faded.old_fill,
            &mut faded.low,
            &mut faded.charging,
            &mut faded.accent,
            &mut faded.on_accent,
        ] {
            *color = self.background.mix(*color, share);
        }
        faded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::{Level, Percentage};
    use crate::drivers::Kind;

    #[test]
    fn a_bar_is_filled_as_far_as_the_battery() {
        let palette = Palette::new(Theme::Dark, Color::rgb(0));
        let painter = Painter {
            scale: Scale { dpi: 96 },
            palette: &palette,
            items: Vec::new(),
        };
        let filled = |charge: Option<Charge>| {
            let row = Row {
                name: String::new(),
                kind: Kind::Mouse,
                tone: Tone::Normal,
                charge,
                detail: String::new(),
                brief: String::new(),
            };
            let bytes = painter.bar(100, &row, fill_share(&row)).to_icon_bytes();
            // The top line has only the thick part.
            bytes[..400]
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[3] > 0)
                .count()
        };
        let percent = |value| Percentage::new(value).map(Charge::Exact);
        assert_eq!(filled(percent(40)), 40);
        assert_eq!(filled(percent(0)), 3);
        assert_eq!(filled(None), 0);
        let medium = filled(Some(Charge::Coarse(Level::Medium)));
        assert!((68..=75).contains(&medium), "{medium}");
    }
}
