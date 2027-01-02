//! The user's choices, and how `settings.json` keeps them.
//!
//! The app looks for every supported model and remembers the ones it finds, so
//! a device keeps its place while it is unplugged.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::battery::Percentage;
use crate::drawing::meter::MAX_ROWS;
use crate::drivers::{Device, by_key};

/// Where a model's readings show up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Visibility {
    /// On the tray icon, and wherever [`Panel`](Self::Panel) is.
    Icon,
    /// In the panel and the tooltip.
    Panel,
    /// Not shown and not read.
    Off,
}

impl Visibility {
    pub(crate) const ALL: [Self; 3] = [Self::Icon, Self::Panel, Self::Off];
}

impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Icon => "On icon",
            Self::Panel => "Panel only",
            Self::Off => "Off",
        })
    }
}

/// Whether to show a notification when a battery gets low, and when it is full.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Alerts {
    pub(crate) low: bool,
    pub(crate) full: bool,
}

impl Default for Alerts {
    fn default() -> Self {
        Self {
            low: true,
            full: false,
        }
    }
}

/// The remembered models. At most [`MAX_ROWS`] of them are on the icon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "File", into = "File")]
pub(crate) struct Settings {
    devices: Vec<(&'static Device, Visibility)>,
    /// Whether the user allowed switching a `DualSense` to enhanced Bluetooth
    /// reports.
    pub(crate) enhanced_reports: bool,
    /// Whether to learn how long each battery lasts, and show the time left.
    pub(crate) estimates: bool,
    pub(crate) alerts: Alerts,
    /// One of [`Percentage::LOW_LIMITS`].
    low_limit: Percentage,
    /// The models with a low battery that had their alert. This is saved, so
    /// that a restart does not repeat the alert.
    low: Vec<&'static Device>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            devices: Vec::new(),
            enhanced_reports: false,
            estimates: true,
            alerts: Alerts::default(),
            low_limit: Percentage::DEFAULT_LOW_LIMIT,
            low: Vec::new(),
        }
    }
}

/// The contents of `settings.json`. A missing field keeps its default.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct File {
    /// In display order.
    devices: Vec<SavedDevice>,
    enhanced_reports: bool,
    estimates: bool,
    alerts: Alerts,
    low_limit: Percentage,
    /// The keys of the models that had their low battery alert.
    low: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct SavedDevice {
    key: String,
    shown: Visibility,
}

impl Default for File {
    fn default() -> Self {
        Settings::default().into()
    }
}

impl From<Settings> for File {
    fn from(settings: Settings) -> Self {
        let devices = settings.devices.iter().map(|(device, shown)| SavedDevice {
            key: device.key.to_owned(),
            shown: *shown,
        });
        let low = settings.low.iter().map(|device| device.key.to_owned());
        Self {
            devices: devices.collect(),
            enhanced_reports: settings.enhanced_reports,
            estimates: settings.estimates,
            alerts: settings.alerts,
            low_limit: settings.low_limit,
            low: low.collect(),
        }
    }
}

impl From<File> for Settings {
    /// Skips models and limits that this version does not know.
    fn from(file: File) -> Self {
        let devices = file.devices.iter();
        let mut settings =
            Self::with_devices(devices.map(|device| (device.key.as_str(), device.shown)));
        settings.enhanced_reports = file.enhanced_reports;
        settings.estimates = file.estimates;
        settings.alerts = file.alerts;
        if Percentage::LOW_LIMITS.contains(&file.low_limit) {
            settings.low_limit = file.low_limit;
        }
        settings.low = file.low.iter().filter_map(|key| by_key(key)).collect();
        settings
    }
}

impl Settings {
    /// Remembers the models with these keys, and leaves the rest at its default.
    pub(crate) fn with_devices<'a>(
        devices: impl IntoIterator<Item = (&'a str, Visibility)>,
    ) -> Self {
        let mut settings = Self::default();
        for (key, visibility) in devices {
            if let Some(device) = by_key(key) {
                settings.add(device, visibility);
            }
        }
        settings
    }

    /// Every remembered model, in display order.
    pub(crate) fn devices(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|_| true)
    }

    /// The models in the panel and the tooltip, in display order.
    pub(crate) fn shown(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|visibility| visibility != Visibility::Off)
    }

    /// The models with a meter row.
    pub(crate) fn on_icon(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|visibility| visibility == Visibility::Icon)
    }

    fn devices_where(
        &self,
        is_wanted: impl Fn(Visibility) -> bool,
    ) -> impl Iterator<Item = &'static Device> {
        self.devices
            .iter()
            .filter(move |(_, visibility)| is_wanted(*visibility))
            .map(|(device, _)| *device)
    }

    /// Returns `None` for a model that is not remembered.
    pub(crate) fn visibility(&self, device: &Device) -> Option<Visibility> {
        self.devices
            .iter()
            .find(|(known, _)| *known == device)
            .map(|(_, visibility)| *visibility)
    }

    /// Remembers a model that a scan found. Returns whether it is new.
    pub(crate) fn remember(&mut self, device: &'static Device) -> bool {
        self.add(device, device.default_visibility())
    }

    /// Forgets a model until a scan finds it again.
    pub(crate) fn forget(&mut self, device: &Device) {
        self.devices.retain(|(known, _)| *known != device);
        self.low.retain(|known| *known != device);
    }

    /// Records whether a model has a low battery. Returns whether that is new.
    pub(crate) fn set_low(&mut self, device: &'static Device, is_low: bool) -> bool {
        let was_low = self.low.contains(&device);
        if is_low && !was_low {
            self.low.push(device);
        } else if !is_low {
            self.low.retain(|known| *known != device);
        }
        is_low != was_low
    }

    pub(crate) fn low_limit(&self) -> Percentage {
        self.low_limit
    }

    /// Changes where a battery counts as low. An alert at a higher limit does
    /// not stand for one at a lower limit.
    pub(crate) fn set_low_limit(&mut self, limit: Percentage) {
        if limit < self.low_limit {
            self.low.clear();
        }
        self.low_limit = limit;
    }

    /// Changes a remembered model. If the meter has no free row for it, it
    /// stays in the tooltip.
    pub(crate) fn set(&mut self, device: &Device, visibility: Visibility) {
        let visibility = self.fit(device, visibility);
        for (known, current) in &mut self.devices {
            if *known == device {
                *current = visibility;
            }
        }
    }

    pub(crate) fn has_free_row(&self, device: &Device) -> bool {
        self.on_icon().filter(|known| *known != device).count() < MAX_ROWS
    }

    fn add(&mut self, device: &'static Device, visibility: Visibility) -> bool {
        let is_new = self.visibility(device).is_none();
        if is_new {
            self.devices.push((device, self.fit(device, visibility)));
        }
        is_new
    }

    fn fit(&self, device: &Device, visibility: Visibility) -> Visibility {
        match visibility {
            Visibility::Icon if !self.has_free_row(device) => Visibility::Panel,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::catalog;

    fn device(key: &str) -> &'static Device {
        by_key(key).unwrap()
    }

    #[test]
    fn saved_settings_read_back() {
        let settings = Settings {
            enhanced_reports: true,
            estimates: false,
            alerts: Alerts {
                low: false,
                full: true,
            },
            low_limit: Percentage::LOW_LIMITS[2],
            low: vec![device("viper-v3-pro")],
            ..Settings::with_devices([
                ("dualsense", Visibility::Panel),
                ("viper-v3-pro", Visibility::Icon),
                ("xinput", Visibility::Off),
            ])
        };
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&text).unwrap(), settings);
    }

    #[test]
    fn a_file_with_unknown_and_missing_parts_loads() {
        let text = r#"{
            "devices": [
                { "key": "future-mouse", "shown": "icon" },
                { "key": "xinput", "shown": "panel" },
                { "key": "xinput", "shown": "off" }
            ],
            "low_limit": 5,
            "low": ["future-mouse"],
            "future": 1
        }"#;
        assert_eq!(
            serde_json::from_str::<Settings>(text).unwrap(),
            Settings::with_devices([("xinput", Visibility::Panel)])
        );
        let empty = serde_json::from_str::<Settings>("{}").unwrap();
        assert_eq!(empty, Settings::default());
    }

    #[test]
    fn a_lower_limit_gets_its_own_alert() {
        let [lowest, _, highest] = Percentage::LOW_LIMITS;
        let mut settings = Settings::default();
        settings.set_low_limit(highest);
        assert!(settings.set_low(device("viper-v3-pro"), true));
        assert!(!settings.set_low(device("viper-v3-pro"), true));
        settings.set_low_limit(lowest);
        assert!(settings.set_low(device("viper-v3-pro"), true));
    }

    #[test]
    fn a_found_device_starts_where_its_kind_belongs() {
        let mut settings = Settings::default();
        assert!(settings.remember(device("dualsense")));
        assert!(settings.remember(device("inzone-h9-ii")));
        let found = [
            ("dualsense", Visibility::Panel),
            ("inzone-h9-ii", Visibility::Icon),
        ];
        assert_eq!(settings, Settings::with_devices(found));
        // A choice survives later scans.
        settings.set(device("inzone-h9-ii"), Visibility::Off);
        assert!(!settings.remember(device("inzone-h9-ii")));
        assert_eq!(
            settings.visibility(device("inzone-h9-ii")),
            Some(Visibility::Off)
        );
        settings.forget(device("inzone-h9-ii"));
        assert!(settings.remember(device("inzone-h9-ii")));
    }

    #[test]
    fn a_full_meter_sends_the_rest_to_the_tooltip() {
        let mut settings =
            Settings::with_devices(catalog().map(|device| (device.key, Visibility::Icon)));
        assert_eq!(settings.on_icon().count(), MAX_ROWS);
        assert_eq!(settings.shown().count(), catalog().count());

        let last = settings.shown().last().unwrap();
        let first = settings.shown().next().unwrap();
        settings.set(last, Visibility::Icon);
        assert_eq!(settings.visibility(last), Some(Visibility::Panel));
        // A model that already has a row can keep it.
        assert!(settings.has_free_row(first));
        settings.set(first, Visibility::Panel);
        settings.set(last, Visibility::Icon);
        assert_eq!(settings.visibility(last), Some(Visibility::Icon));
    }
}
