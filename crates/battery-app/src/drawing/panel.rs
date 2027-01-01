//! The panel that a click on the tray icon opens, without the Windows calls
//! that draw it: where the lines of a [`Page`] go, and what is at a point. The
//! measurements follow the quick settings of Windows 11.

pub(crate) mod lines;

use super::{Color, Image};
use crate::pages::{Line, Page};

// In units of 1/96 inch, which are pixels at a scale of 100%.
const WIDTH: i32 = 360;
const PADDING: i32 = 8;
const READING: i32 = 65;
const CHOICE: i32 = 48;
const HEADING: i32 = 36;
/// A model that the user does not have.
const MODEL: i32 = 36;
const HEADER: i32 = 52;
const FOOTER: i32 = 48;
/// The panel has space for this many choices, which is what the settings need.
/// With more devices than fit, it is larger.
const CHOICES: i32 = 5;
/// The space left and right of everything in the panel.
const SIDE: i32 = 24;
const SYMBOL: i32 = 16;
/// A button has only a symbol in it.
const BUTTON: i32 = 32;
const BUTTON_GAP: i32 = 4;
/// Between the panel and the edges of the screen.
const MARGIN: i32 = 12;

/// A rectangle in whole pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Area {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
}

impl Area {
    pub(crate) fn right(self) -> i32 {
        self.left + self.width
    }

    pub(crate) fn bottom(self) -> i32 {
        self.top + self.height
    }

    pub(crate) fn contains(self, x: i32, y: i32) -> bool {
        (self.left..self.right()).contains(&x) && (self.top..self.bottom()).contains(&y)
    }

    /// Cuts off the edge that the taskbar covers. Windows does this by itself,
    /// except for a taskbar that hides automatically.
    pub(crate) fn without_taskbar(self, taskbar: Self) -> Self {
        let overlaps = self.left < taskbar.right()
            && taskbar.left < self.right()
            && self.top < taskbar.bottom()
            && taskbar.top < self.bottom();
        if !overlaps {
            return self;
        }
        let (mut left, mut top) = (self.left, self.top);
        let (mut right, mut bottom) = (self.right(), self.bottom());
        if taskbar.width > taskbar.height {
            if taskbar.top > self.top {
                bottom = taskbar.top;
            } else {
                top = taskbar.bottom();
            }
        } else if taskbar.left > self.left {
            right = taskbar.left;
        } else {
            left = taskbar.right();
        }
        Self {
            left,
            top,
            width: right - left,
            height: bottom - top,
        }
    }
}

/// The fonts of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Face {
    Name,
    /// The name of a page or of a group of lines.
    Title,
    Detail,
    Value,
    /// Pictures of the devices, from the icon font of Windows.
    Device,
    /// Smaller pictures from the same font.
    Symbol,
    Chevron,
}

impl Face {
    pub(crate) const ALL: [Self; 7] = [
        Self::Name,
        Self::Title,
        Self::Detail,
        Self::Value,
        Self::Device,
        Self::Symbol,
        Self::Chevron,
    ];

    /// The height of an em, in units.
    pub(crate) fn size(self) -> i32 {
        match self {
            Self::Name | Self::Title => 14,
            Self::Detail => 12,
            Self::Value | Self::Device => 20,
            Self::Symbol => SYMBOL,
            Self::Chevron => 10,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

/// A step of drawing the panel. Later ones cover earlier ones.
#[derive(Debug)]
pub(crate) enum Item {
    Fill(Area, Color),
    Picture {
        left: i32,
        top: i32,
        image: Image,
    },
    /// One line, centered from top to bottom.
    Text {
        area: Area,
        face: Face,
        align: Align,
        color: Color,
        text: String,
        /// A picture in front of the text.
        mark: Option<Image>,
    },
}

/// Something that a click or the Enter key activates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// Goes back to the page before.
    Back,
    /// The entry at this position.
    Entry(usize),
    /// Opens the page about the app.
    Info,
    /// Opens the settings.
    Gear,
}

/// The targets that stand out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Attention {
    pub(crate) hovered: Option<Target>,
    /// Chosen with the keyboard.
    pub(crate) focused: Option<Target>,
}

/// A page that comes in from the side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entrance {
    /// How far the page still is from its place.
    pub(crate) shift: i32,
    /// How visible it is, from 0 to 1.
    pub(crate) share: f32,
}

/// Converts units to pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scale {
    pub(crate) dpi: i32,
}

impl Scale {
    /// Never less than one pixel.
    pub(crate) fn pixels(self, units: i32) -> i32 {
        ((units * self.dpi + 48) / 96).max(1)
    }

    /// How far one step of the mouse wheel scrolls.
    pub(crate) fn wheel_step(self) -> i32 {
        self.pixels(CHOICE)
    }

    fn height(self, line: &Line) -> i32 {
        self.pixels(match line {
            Line::Reading(_) | Line::Message(_) => READING,
            Line::Choice { .. } => CHOICE,
            Line::Model(_) => MODEL,
            Line::Heading(_) => HEADING,
        })
    }
}

/// Where the panel goes on the screen: in the corner at the lower right, like
/// the flyouts of Windows, or centered on an icon that is not there. Every page
/// gets the same size, so that nothing jumps when the user opens another one.
/// `readings` is the first page.
pub(crate) fn place(readings: &Page, scale: Scale, icon: Area, screen: Area) -> Area {
    let margin = scale.pixels(MARGIN);
    let lines: i32 = readings
        .entries
        .iter()
        .map(|entry| scale.height(&entry.line))
        .sum();
    let readings = 2 * scale.pixels(PADDING) + lines + scale.pixels(FOOTER);
    let settings = scale.pixels(HEADER) + CHOICES * scale.pixels(CHOICE) + scale.pixels(PADDING);
    // At a large scale, the screen can be narrower than the panel.
    let width = scale.pixels(WIDTH).min(screen.width - 2 * margin);
    let height = readings.max(settings).min(screen.height - 2 * margin);
    let fit = |center: i32, length: i32, start: i32, end: i32| {
        let corner = end - margin - length;
        if center >= corner {
            corner
        } else {
            (center - length / 2).max(start + margin)
        }
    };
    let x = icon.left + icon.width / 2;
    let y = icon.top + icon.height / 2;
    Area {
        left: fit(x, width, screen.left, screen.right()),
        top: fit(y, height, screen.top, screen.bottom()),
        width,
        height,
    }
}

/// Where everything goes, for one page and one display scale. If the page is
/// longer than the panel, it scrolls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Layout {
    scale: Scale,
    has_title: bool,
    width: i32,
    height: i32,
    /// The space for the entries.
    view: Area,
    /// Every entry, including those outside the view.
    entries: Vec<Area>,
    /// The height of all entries.
    length: i32,
    scroll: i32,
}

impl Layout {
    /// `panel` has the size of the panel, and `scroll` is how many pixels of
    /// the page are above the view.
    pub(crate) fn new(page: &Page, scale: Scale, panel: Area, scroll: i32) -> Self {
        let has_title = page.title.is_some();
        let (top, below) = if has_title {
            (scale.pixels(HEADER), scale.pixels(PADDING))
        } else {
            (
                scale.pixels(PADDING),
                scale.pixels(PADDING) + scale.pixels(FOOTER),
            )
        };
        let view = Area {
            left: 0,
            top,
            width: panel.width,
            height: panel.height - top - below,
        };
        let heights = page.entries.iter().map(|entry| match entry.line {
            // It is alone on its page, so it goes to the middle.
            Line::Message(_) => view.height,
            _ => scale.height(&entry.line),
        });
        let length: i32 = heights.clone().sum();
        let scroll = scroll.clamp(0, (length - view.height).max(0));
        let mut next = top - scroll;
        let entries = heights
            .map(|height| {
                let area = Area {
                    top: next,
                    height,
                    ..view
                };
                next = area.bottom();
                area
            })
            .collect();
        Self {
            scale,
            has_title,
            width: panel.width,
            height: panel.height,
            view,
            entries,
            length,
            scroll,
        }
    }

    /// How far the page can scroll.
    pub(crate) fn scroll_end(&self) -> i32 {
        (self.length - self.view.height).max(0)
    }

    /// The nearest place to scroll to that shows all of a target.
    pub(crate) fn scroll_to(&self, target: Target) -> i32 {
        let Target::Entry(index) = target else {
            return self.scroll;
        };
        let Some(entry) = self.entries.get(index) else {
            return self.scroll;
        };
        let above = (self.view.top - entry.top).max(0);
        let below = (entry.bottom() - self.view.bottom()).max(0);
        self.scroll + below - above
    }

    /// The button that goes back. Its symbol lines up with the pictures below.
    fn back(&self) -> Option<Area> {
        let side = self.scale.pixels(BUTTON);
        self.has_title.then(|| Area {
            left: self.scale.pixels(SIDE - (BUTTON - SYMBOL) / 2),
            top: (self.scale.pixels(HEADER) - side) / 2,
            width: side,
            height: side,
        })
    }

    fn footer(&self) -> Option<Area> {
        (!self.has_title).then(|| Area {
            top: self.height - self.scale.pixels(FOOTER),
            height: self.scale.pixels(FOOTER),
            ..self.view
        })
    }

    /// One of the buttons at the lower right. The last one is at `position` 0,
    /// and its symbol lines up with the charges.
    fn button(&self, position: i32) -> Option<Area> {
        let footer = self.footer()?;
        let side = self.scale.pixels(BUTTON);
        let space = self.scale.pixels(SIDE - (BUTTON - SYMBOL) / 2);
        let step = side + self.scale.pixels(BUTTON_GAP);
        Some(Area {
            left: footer.right() - space - side - position * step,
            top: footer.top + (footer.height - side) / 2,
            width: side,
            height: side,
        })
    }

    /// Everything on the page that can have the focus, in the order of the Tab
    /// key.
    pub(crate) fn targets(&self, page: &Page) -> Vec<Target> {
        let entries = (0..)
            .zip(&page.entries)
            .filter(|(_, entry)| entry.takes_focus())
            .map(|(index, _)| Target::Entry(index));
        self.back()
            .map(|_| Target::Back)
            .into_iter()
            .chain(entries)
            .chain(
                self.footer()
                    .map(|_| [Target::Info, Target::Gear])
                    .into_iter()
                    .flatten(),
            )
            .collect()
    }

    /// What a click at a point of the panel activates.
    pub(crate) fn target_at(&self, page: &Page, x: i32, y: i32) -> Option<Target> {
        self.targets(page).into_iter().find(|target| {
            let can_click = match target {
                Target::Entry(index) => {
                    self.view.contains(x, y) && page.entries[*index].action.is_some()
                }
                Target::Back | Target::Info | Target::Gear => true,
            };
            can_click && self.area(*target).is_some_and(|area| area.contains(x, y))
        })
    }

    /// Where a target is, even if it is outside the view.
    fn area(&self, target: Target) -> Option<Area> {
        match target {
            Target::Back => self.back(),
            Target::Info => self.button(1),
            Target::Gear => self.button(0),
            Target::Entry(index) => self.entries.get(index).copied(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::lines::Palette;
    use super::*;
    use crate::battery::{Charge, Percentage};
    use crate::drawing::Theme;
    use crate::drivers::{Device, by_key, catalog};
    use crate::labels::{Row, Tone};
    use crate::pages::Update;
    use crate::settings::Settings;

    const SCREEN: Area = Area {
        left: 0,
        top: 0,
        width: 1920,
        height: 1032,
    };
    const SCALE: Scale = Scale { dpi: 96 };

    fn icon(left: i32, top: i32) -> Area {
        Area {
            left,
            top,
            width: 24,
            height: 40,
        }
    }

    fn mouse() -> &'static Device {
        by_key("viper-v3-pro").unwrap()
    }

    fn row(charge: Option<Charge>, tone: Tone) -> Row {
        Row {
            name: "Mouse".into(),
            kind: mouse().kind,
            tone,
            charge,
            detail: "Wireless".into(),
            brief: String::new(),
        }
    }

    fn panel(page: &Page) -> Area {
        place(page, SCALE, icon(1700, 1036), SCREEN)
    }

    fn readings(rows: impl IntoIterator<Item = Row>) -> Page {
        Page::readings(rows.into_iter().map(|row| (mouse(), row)).collect())
    }

    fn many(count: usize) -> Page {
        readings((0..count).map(|_| row(None, Tone::Old)))
    }

    /// Every supported device in every place.
    fn full_settings() -> Settings {
        let keys: Vec<_> = catalog().map(|device| device.key).collect();
        Settings::parse(&keys.join("\n"))
    }

    #[test]
    fn the_panel_stays_next_to_the_icon_and_on_the_screen() {
        let page = many(2);
        let corner = |icon| {
            let area = place(&page, SCALE, icon, SCREEN);
            (area.right(), area.bottom())
        };
        // The taskbar is at the bottom, and then at the left and at the top.
        assert_eq!(corner(icon(1700, 1036)), (1908, 1020));
        assert_eq!(corner(icon(1200, 1036)), (1392, 1020));
        assert_eq!(corner(icon(-40, 900)).0, 12 + WIDTH);
        assert_eq!(place(&page, SCALE, icon(1700, -44), SCREEN).top, 12);
    }

    #[test]
    fn a_taskbar_that_hides_is_not_covered() {
        let taskbar = |left, top, width, height| Area {
            left,
            top,
            width,
            height,
        };
        let cut = |bar| {
            let area = SCREEN.without_taskbar(bar);
            (area.left, area.top, area.right(), area.bottom())
        };
        assert_eq!(cut(taskbar(0, 984, 1920, 48)), (0, 0, 1920, 984));
        assert_eq!(cut(taskbar(0, 0, 1920, 48)), (0, 48, 1920, 1032));
        assert_eq!(cut(taskbar(0, 0, 60, 1032)), (60, 0, 1920, 1032));
        assert_eq!(cut(taskbar(1860, 0, 60, 1032)), (0, 0, 1860, 1032));
        // Outside, because it always shows or is hidden right now.
        assert_eq!(cut(taskbar(0, 1032, 1920, 48)), (0, 0, 1920, 1032));
    }

    #[test]
    fn everything_is_inside_the_panel_at_every_scale() {
        let percent = |value| Percentage::new(value).map(Charge::Exact);
        let settings = full_settings();
        let pages = [
            readings([
                row(percent(18), Tone::Low),
                row(percent(86), Tone::Charging),
                row(Charge::parse("Medium"), Tone::Normal),
                row(None, Tone::Old),
            ]),
            many(0),
            many(30),
            Page::settings(&settings, true),
            Page::about(&Update::NotChecked),
            Page::devices(&Settings::default()),
            Page::device(&settings, catalog().last().unwrap(), true),
        ];
        let palette = Palette::new(Theme::Dark, Color::rgb(0));
        // At 300%, the panel would be as wide as this screen.
        let upright = Area {
            width: 1080,
            height: 1872,
            ..SCREEN
        };
        let displays = [96, 120, 144, 168, 192, 288]
            .map(|dpi| (SCREEN, dpi))
            .into_iter()
            .chain([(upright, 288)]);
        for (page, (screen, dpi)) in
            displays.flat_map(|display| pages.each_ref().map(|page| (page, display)))
        {
            let scale = Scale { dpi };
            let size = place(&many(4), scale, icon(screen.width, screen.height), screen);
            assert!(size.left >= 0 && size.top >= 0, "{dpi}: {size:?}");
            let layout = Layout::new(page, scale, size, 0);
            let fills = vec![0.5; page.entries.len()];
            let entrance = Entrance {
                shift: 0,
                share: 1.0,
            };
            for target in layout.targets(page) {
                let attention = Attention {
                    hovered: Some(target),
                    focused: Some(target),
                };
                for item in layout.draw(page, &fills, attention, &palette, entrance) {
                    let area = match item {
                        Item::Fill(area, _) | Item::Text { area, .. } => area,
                        Item::Picture { left, top, image } => Area {
                            left,
                            top,
                            width: image.width.try_into().unwrap(),
                            height: image.height.try_into().unwrap(),
                        },
                    };
                    // The window cuts off a line that is only partly visible.
                    let fits = layout.length > layout.view.height || area.bottom() <= size.height;
                    assert!(
                        area.left >= 0
                            && area.top >= 0
                            && area.width > 0
                            && area.right() <= size.width
                            && fits,
                        "{dpi}: {area:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_click_finds_its_target() {
        let page = many(2);
        let layout = Layout::new(&page, SCALE, panel(&page), 0);
        let found = [0, PADDING, PADDING + READING, PADDING + 2 * READING]
            .map(|y| layout.target_at(&page, 100, y));
        let entry = |index| Some(Target::Entry(index));
        assert_eq!(found, [None, entry(0), entry(1), None]);
        let gear = layout.area(Target::Gear).unwrap();
        assert_eq!(
            layout.target_at(&page, gear.left, gear.top),
            Some(Target::Gear)
        );
        assert_eq!(layout.target_at(&page, gear.left - 1, gear.top), None);

        // A heading does nothing, and neither does a model that is not there.
        let page = Page::devices(&Settings::parse("xinput"));
        let layout = Layout::new(&page, SCALE, panel(&many(2)), 0);
        assert_eq!(layout.target_at(&page, 100, HEADER + HEADING), entry(1));
        let model = layout.entries[3];
        assert_eq!(layout.target_at(&page, 100, model.top), None);
        // The keyboard still goes there, so that a screen reader can read it.
        assert!(layout.targets(&page).contains(&Target::Entry(3)));
        assert!(!layout.targets(&page).contains(&Target::Entry(2)));
        assert_eq!(layout.target_at(&page, 20, 20), Some(Target::Back));
    }

    #[test]
    fn the_settings_fit_without_scrolling() {
        let page = Page::settings(&full_settings(), true);
        for dpi in [96, 120, 144, 168, 192] {
            let scale = Scale { dpi };
            let size = place(&many(1), scale, icon(1700, 1036), SCREEN);
            let layout = Layout::new(&page, scale, size, 0);
            if size.height < SCREEN.height - 2 * scale.pixels(MARGIN) {
                assert_eq!(layout.length, layout.view.height, "{dpi}");
            }
        }
    }

    #[test]
    fn a_page_that_is_too_long_scrolls() {
        let screen = Area {
            height: 400,
            ..SCREEN
        };
        let page = many(20);
        let size = place(&page, SCALE, icon(1700, 380), screen);
        assert_eq!(size.height, 400 - 2 * MARGIN);
        let layout = |scroll| Layout::new(&page, SCALE, size, scroll);
        let end = layout(i32::MAX);
        assert_eq!(end.entries[19].bottom(), end.view.bottom());
        assert_eq!(end.scroll, end.scroll_end());
        assert_eq!(layout(-5).scroll, 0);
        // It goes no further than necessary, in both directions.
        assert_eq!(layout(0).scroll_to(Target::Entry(0)), 0);
        assert_eq!(layout(0).scroll_to(Target::Entry(19)), end.scroll);
        assert_eq!(end.scroll_to(Target::Entry(0)), 0);
        // The footer covers a line that is only partly visible.
        let footer = end.footer().unwrap();
        assert_eq!(layout(0).target_at(&page, 100, footer.top + 5), None);
    }
}
