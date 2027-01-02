//! What the pages of the panel say, and what a click on each line does.

use crate::battery::Percentage;
use crate::drawing::meter::MAX_ROWS;
use crate::drivers::{Device, Kind, SUPPORTED};
use crate::labels::Row;
use crate::settings::{Settings, Visibility};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    /// The first page.
    Readings,
    Settings,
    Notifications,
    /// Every supported model.
    Devices,
    Device(&'static Device),
    /// The version, updates, and links.
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open(View),
    Toggle(Switch),
    SetLowLimit(Percentage),
    SetVisibility(&'static Device, Visibility),
    Forget(&'static Device),
    CheckForUpdates,
    /// Downloads the update and restarts the app.
    InstallUpdate,
    OpenLink(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Switch {
    Autostart,
    Estimates,
    LowAlerts,
    FullAlerts,
    EnhancedReports,
}

/// What the app knows about a newer version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Update {
    NotChecked,
    Checking,
    CheckFailed,
    UpToDate,
    Available(String),
    /// The app cannot replace itself where it is.
    Manual(String),
    /// With the percentage so far.
    Downloading(String, u64),
    Failed(String),
}

const PROJECT: &str = "https://github.com/handsomefox/tray-battery";
const DEVICES: &str = "https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md";
const ISSUES: &str = "https://github.com/handsomefox/tray-battery/issues";
const LATEST_RELEASE: &str = "https://github.com/handsomefox/tray-battery/releases/latest";
const THIS_RELEASE: &str = concat!(
    "https://github.com/handsomefox/tray-battery/releases/tag/v",
    env!("CARGO_PKG_VERSION")
);

#[derive(Debug)]
pub(crate) struct Page {
    /// Shown next to a button that goes back. The first page has neither.
    pub(crate) title: Option<&'static str>,
    pub(crate) entries: Vec<Entry>,
}

/// A line, and what a click on it does. Without an action, it is disabled.
#[derive(Debug)]
pub(crate) struct Entry {
    pub(crate) line: Line,
    pub(crate) action: Option<Action>,
}

#[derive(Debug)]
pub(crate) enum Line {
    Reading(Row),
    Heading(&'static str),
    /// Takes the place of the readings when there are none.
    Message(&'static str),
    /// A kind of device that the app supports, and what belongs to it.
    Supported(Kind, &'static str, &'static str),
    Choice {
        start: Start,
        name: String,
        /// Can be empty.
        detail: String,
        end: End,
    },
}

/// What is in front of the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Start {
    /// A character of the icon font of Windows.
    Picture(char),
    /// One of several choices, and whether it is the current one.
    Radio(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Nothing,
    Switch(bool),
    /// Another page, and what is chosen there.
    Page(Option<Visibility>),
}

/// These characters are the same in the icon fonts of Windows 10 and 11.
mod picture {
    pub(super) const POWER: char = '\u{e7e8}';
    pub(super) const CLOCK: char = '\u{e823}';
    pub(super) const BELL: char = '\u{ea8f}';
    pub(super) const BOLT: char = '\u{e945}';
    pub(super) const BLUETOOTH: char = '\u{e702}';
    pub(super) const GLOBE: char = '\u{e774}';
    pub(super) const SYNC: char = '\u{e895}';
    pub(super) const DEVICES: char = '\u{e772}';
    pub(super) const NOTES: char = '\u{e8a5}';
    pub(super) const FEEDBACK: char = '\u{ed15}';
    pub(super) const BIN: char = '\u{e74d}';
}

impl Kind {
    pub(crate) fn picture(self) -> char {
        match self {
            Self::Headset => '\u{e7f6}',
            Self::Mouse => '\u{e962}',
            Self::Keyboard => '\u{e765}',
            Self::Controller => '\u{e7fc}',
            Self::Other => picture::BLUETOOTH,
        }
    }
}

impl Page {
    pub(crate) fn readings(rows: Vec<(&'static Device, Row)>) -> Self {
        let mut entries: Vec<_> = rows
            .into_iter()
            .map(|(device, row)| Entry {
                line: Line::Reading(row),
                action: Some(Action::Open(View::Device(device))),
            })
            .collect();
        if entries.is_empty() {
            entries.push(Entry {
                line: Line::Message("Connect a wireless device"),
                action: None,
            });
        }
        Self {
            title: None,
            entries,
        }
    }

    /// The position of a line of `old`, which is the same page with older
    /// content. Several units of a model have the same action.
    pub(crate) fn find(&self, old: &Self, index: usize) -> usize {
        let Some(action) = old.entries.get(index).and_then(|entry| entry.action) else {
            return index;
        };
        let has_it = |entry: &&Entry| entry.action == Some(action);
        let earlier = old.entries[..index].iter().filter(has_it).count();
        (0..)
            .zip(&self.entries)
            .filter(|(_, entry)| has_it(entry))
            .take(earlier + 1)
            .last()
            .map_or(index, |(position, _)| position)
    }

    /// The position of the entry that opens another page.
    pub(crate) fn opener(&self, view: View) -> Option<usize> {
        let action = Some(Action::Open(view));
        self.entries.iter().position(|entry| entry.action == action)
    }

    pub(crate) fn settings(settings: &Settings, starts_with_windows: bool) -> Self {
        Self {
            title: Some("Settings"),
            entries: vec![
                Entry::switch(
                    picture::POWER,
                    "Start with Windows",
                    "",
                    starts_with_windows,
                    Switch::Autostart,
                ),
                Entry::switch(
                    picture::CLOCK,
                    "Battery estimates",
                    "Show the time left",
                    settings.estimates,
                    Switch::Estimates,
                ),
                Entry::new(
                    Start::Picture(picture::BELL),
                    "Notifications",
                    "When a battery is low or full",
                    End::Page(None),
                    Some(Action::Open(View::Notifications)),
                ),
                Entry::switch(
                    picture::BLUETOOTH,
                    "Enhanced DualSense reports",
                    "Read its battery over Bluetooth",
                    settings.enhanced_reports,
                    Switch::EnhancedReports,
                ),
                Entry::new(
                    Start::Picture(picture::DEVICES),
                    "Devices",
                    "Choose what to show, and see what is supported",
                    End::Page(None),
                    Some(Action::Open(View::Devices)),
                ),
            ],
        }
    }

    pub(crate) fn notifications(settings: &Settings) -> Self {
        let limit = settings.low_limit();
        let mut entries = vec![
            Entry::switch(
                picture::BELL,
                "Low battery",
                &format!("Notify once at {}% or less", limit.get()),
                settings.alerts.low,
                Switch::LowAlerts,
            ),
            Entry::switch(
                picture::BOLT,
                "Fully charged",
                "Notify when you can unplug a device",
                settings.alerts.full,
                Switch::FullAlerts,
            ),
            Entry::heading("Low battery level"),
        ];
        entries.extend(Percentage::LOW_LIMITS.map(|choice| {
            Entry::new(
                Start::Radio(choice == limit),
                &format!("{}% or less", choice.get()),
                "",
                End::Nothing,
                Some(Action::SetLowLimit(choice)),
            )
        }));
        Self {
            title: Some("Notifications"),
            entries,
        }
    }

    pub(crate) fn about(update: &Update) -> Self {
        let link = |picture, name, detail, link| {
            let start = Start::Picture(picture);
            Entry::new(
                start,
                name,
                detail,
                End::Nothing,
                Some(Action::OpenLink(link)),
            )
        };
        let notes = match update {
            Update::NotChecked | Update::Checking | Update::CheckFailed | Update::UpToDate => {
                THIS_RELEASE
            }
            Update::Available(_)
            | Update::Manual(_)
            | Update::Downloading(..)
            | Update::Failed(_) => LATEST_RELEASE,
        };
        Self {
            title: Some("About Tray Battery"),
            entries: vec![
                Entry::update(update),
                link(picture::NOTES, "What's new", "Release notes", notes),
                link(
                    picture::GLOBE,
                    "Tray Battery on GitHub",
                    "Guide, source code, and license",
                    PROJECT,
                ),
                link(
                    picture::FEEDBACK,
                    "Report a problem",
                    "Or ask for another device",
                    ISSUES,
                ),
            ],
        }
    }

    pub(crate) fn devices(settings: &Settings) -> Self {
        let known: Vec<_> = settings
            .devices()
            .filter_map(|device| {
                Some(Entry::new(
                    Start::Picture(device.kind.picture()),
                    device.name,
                    "",
                    End::Page(Some(settings.visibility(device)?)),
                    Some(Action::Open(View::Device(device))),
                ))
            })
            .collect();
        let supported = SUPPORTED.map(|(kind, name, detail)| Entry {
            line: Line::Supported(kind, name, detail),
            action: None,
        });
        let mut entries = Vec::new();
        if !known.is_empty() {
            entries.push(Entry::heading("Your devices"));
            entries.extend(known);
        }
        entries.push(Entry::heading("Supported"));
        entries.extend(supported);
        entries.push(Entry::new(
            Start::Picture(picture::GLOBE),
            "Every supported device",
            "The list on GitHub",
            End::Nothing,
            Some(Action::OpenLink(DEVICES)),
        ));
        Self {
            title: Some("Devices"),
            entries,
        }
    }

    /// `is_gone` says that the last scan did not find the device.
    pub(crate) fn device(settings: &Settings, device: &'static Device, is_gone: bool) -> Self {
        let current = settings.visibility(device);
        let mut entries: Vec<_> = Visibility::ALL
            .into_iter()
            .map(|visibility| {
                let is_possible = visibility != Visibility::Icon || settings.has_free_row(device);
                let (name, detail) = match visibility {
                    Visibility::Icon if !is_possible => (
                        "Show on the tray icon",
                        format!("The icon is full with {MAX_ROWS} devices"),
                    ),
                    Visibility::Icon => ("Show on the tray icon", "Also in the panel".to_owned()),
                    Visibility::Panel => ("Show only in the panel", String::new()),
                    Visibility::Off => ("Off", "Stop checking this battery".to_owned()),
                };
                Entry::new(
                    Start::Radio(current == Some(visibility)),
                    name,
                    &detail,
                    End::Nothing,
                    is_possible.then_some(Action::SetVisibility(device, visibility)),
                )
            })
            .collect();
        // A connected device would come back with the next scan.
        let is_off = current == Some(Visibility::Off);
        let can_forget = is_gone || is_off;
        entries.push(Entry::new(
            Start::Picture(picture::BIN),
            "Forget this device",
            if is_off {
                "It comes back if it is connected"
            } else if is_gone {
                "It comes back when you connect it"
            } else {
                "Disconnect it first"
            },
            End::Nothing,
            can_forget.then_some(Action::Forget(device)),
        ));
        Self {
            title: Some(device.name),
            entries,
        }
    }

    /// The devices with a reading, in the order of the page.
    pub(crate) fn shown(&self) -> Vec<&'static Device> {
        self.entries
            .iter()
            .filter_map(|entry| match (&entry.line, entry.action) {
                (Line::Reading(_), Some(Action::Open(View::Device(device)))) => Some(device),
                _ => None,
            })
            .collect()
    }

    /// What a screen reader says when the page opens.
    pub(crate) fn spoken(&self) -> String {
        match self.title {
            Some(title) => title.to_owned(),
            None => self
                .entries
                .iter()
                .map(|entry| entry.line.spoken() + ". ")
                .collect(),
        }
    }
}

impl Entry {
    /// Whether the keyboard stops here, so that a screen reader can read it.
    /// That includes a line that is disabled.
    pub(crate) fn takes_focus(&self) -> bool {
        match self.line {
            Line::Reading(_) | Line::Supported(..) | Line::Choice { .. } => true,
            // The page itself reads these out.
            Line::Heading(_) | Line::Message(_) => false,
        }
    }

    fn new(start: Start, name: &str, detail: &str, end: End, action: Option<Action>) -> Self {
        Self {
            line: Line::Choice {
                start,
                name: name.to_owned(),
                detail: detail.to_owned(),
                end,
            },
            action,
        }
    }

    fn switch(picture: char, name: &str, detail: &str, is_on: bool, switch: Switch) -> Self {
        Self::new(
            Start::Picture(picture),
            name,
            detail,
            End::Switch(is_on),
            Some(Action::Toggle(switch)),
        )
    }

    fn heading(text: &'static str) -> Self {
        Self {
            line: Line::Heading(text),
            action: None,
        }
    }
}

impl Entry {
    /// Checks for an update, says what came of it, and installs it.
    fn update(update: &Update) -> Self {
        const CHECK: &str = "Check for updates";
        let check = Some(Action::CheckForUpdates);
        let install = Some(Action::InstallUpdate);
        let newer = |version: &str| format!("Update to version {version}");
        let current = concat!("Version ", env!("CARGO_PKG_VERSION"));
        let (name, detail, action) = match update {
            Update::NotChecked => (CHECK.into(), current.into(), check),
            Update::Checking => (CHECK.into(), "Checking…".into(), None),
            Update::CheckFailed => (
                CHECK.into(),
                "The check failed. Click to try again".into(),
                check,
            ),
            Update::UpToDate => (CHECK.into(), format!("{current} is the latest"), check),
            Update::Available(version) => (
                newer(version),
                "Click to install it and restart the app".into(),
                install,
            ),
            Update::Manual(version) => (
                format!("Download version {version}"),
                "The app cannot replace itself in this folder".into(),
                Some(Action::OpenLink(LATEST_RELEASE)),
            ),
            Update::Downloading(version, percent) => {
                (newer(version), format!("Downloading… {percent}%"), None)
            }
            Update::Failed(version) => (
                newer(version),
                "The update failed. Click to try again".into(),
                install,
            ),
        };
        let start = Start::Picture(picture::SYNC);
        Self::new(start, &name, &detail, End::Nothing, action)
    }
}

impl Line {
    /// What a screen reader says when the line gets the focus.
    pub(crate) fn spoken(&self) -> String {
        match self {
            Self::Reading(row) => row.spoken(),
            Self::Heading(text) | Self::Message(text) => (*text).to_owned(),
            Self::Supported(_, name, detail) => format!("{name}, {detail}"),
            Self::Choice {
                start,
                name,
                detail,
                end,
            } => {
                let state = match (start, end) {
                    (_, End::Switch(true)) => "On".to_owned(),
                    (_, End::Switch(false)) => "Off".to_owned(),
                    (_, End::Page(Some(visibility))) => visibility.to_string(),
                    (Start::Radio(true), _) => "Selected".to_owned(),
                    (Start::Radio(false), _) => "Not selected".to_owned(),
                    (Start::Picture(_), End::Nothing | End::Page(None)) => String::new(),
                };
                [name.as_str(), &state, detail]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::{by_key, catalog};

    fn device(key: &str) -> &'static Device {
        by_key(key).unwrap()
    }

    fn spoken(page: &Page) -> Vec<String> {
        page.entries
            .iter()
            .map(|entry| entry.line.spoken())
            .collect()
    }

    #[test]
    fn the_settings_say_what_is_on() {
        let mut settings = Settings::with_devices([
            ("viper-v3-pro", Visibility::Icon),
            ("dualsense", Visibility::Off),
        ]);
        settings.alerts.low = false;
        settings.set_low_limit(Percentage::LOW_LIMITS[2]);
        let page = Page::settings(&settings, true);
        assert_eq!(
            spoken(&page),
            [
                "Start with Windows, On",
                "Battery estimates, On, Show the time left",
                "Notifications, When a battery is low or full",
                "Enhanced DualSense reports, Off, Read its battery over Bluetooth",
                "Devices, Choose what to show, and see what is supported",
            ]
        );
        assert_eq!(
            spoken(&Page::notifications(&settings)),
            [
                "Low battery, Off, Notify once at 30% or less",
                "Fully charged, Off, Notify when you can unplug a device",
                "Low battery level",
                "10% or less, Not selected",
                "20% or less, Not selected",
                "30% or less, Selected",
            ]
        );
        let page = Page::devices(&settings);
        let lines = spoken(&page);
        assert_eq!(
            lines[..4],
            [
                "Your devices",
                "Razer Viper V3 Pro, On icon",
                "Sony DualSense, Off",
                "Supported",
            ]
        );
        assert_eq!(lines.len(), 5 + SUPPORTED.len());
    }

    #[test]
    fn a_line_is_found_after_others_came_or_went() {
        let page = |keys: &[&str]| {
            let row = |key: &&str| {
                let device = device(key);
                let reading = crate::reading::Reading::Checking;
                (
                    device,
                    crate::labels::rows(
                        device,
                        &reading,
                        None,
                        None,
                        Percentage::DEFAULT_LOW_LIMIT,
                    )
                    .remove(0),
                )
            };
            Page::readings(keys.iter().map(row).collect())
        };
        let old = page(&["xinput", "xinput", "viper-v3-pro"]);
        let new = page(&["xinput", "viper-v3-pro"]);
        let found = [0, 1, 2].map(|index| new.find(&old, index));
        assert_eq!(found, [0, 0, 1]);
        assert_eq!(old.find(&new, 1), 2);
    }

    #[test]
    fn an_update_needs_no_other_page() {
        let lines = |update: Update| {
            let page = Page::about(&update);
            (page.entries[0].action, page.entries[1].action)
        };
        let version = || "1.2.0".to_owned();
        let current = Some(Action::OpenLink(THIS_RELEASE));
        let latest = Some(Action::OpenLink(LATEST_RELEASE));
        let check = Some(Action::CheckForUpdates);
        let install = Some(Action::InstallUpdate);
        assert_eq!(lines(Update::UpToDate), (check, current));
        assert_eq!(lines(Update::CheckFailed), (check, current));
        assert_eq!(lines(Update::Available(version())), (install, latest));
        assert_eq!(lines(Update::Failed(version())), (install, latest));
        assert_eq!(lines(Update::Manual(version())), (latest, latest));
        // Nothing else can start before this ends.
        assert_eq!(lines(Update::Checking), (None, current));
        assert_eq!(lines(Update::Downloading(version(), 40)), (None, latest));
    }

    #[test]
    fn a_device_can_be_forgotten_only_when_it_does_not_come_back_at_once() {
        let can_forget = |visibility, is_gone| {
            let mouse = device("viper-v3-pro");
            let settings = Settings::with_devices([(mouse.key, visibility)]);
            let page = Page::device(&settings, mouse, is_gone);
            page.entries
                .iter()
                .any(|entry| entry.action == Some(Action::Forget(mouse)))
        };
        assert!(!can_forget(Visibility::Icon, false));
        assert!(can_forget(Visibility::Icon, true));
        assert!(can_forget(Visibility::Off, false));
    }

    #[test]
    fn a_full_icon_takes_no_other_device() {
        let settings =
            Settings::with_devices(catalog().map(|device| (device.key, Visibility::Icon)));
        let action = |device| Page::device(&settings, device, false).entries[0].action;
        let on_icon = settings.on_icon().next().unwrap();
        let other = settings.shown().last().unwrap();
        assert!(action(on_icon).is_some());
        assert_eq!(action(other), None);
    }
}
