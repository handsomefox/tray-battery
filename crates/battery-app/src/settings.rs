//! The user's choices, and the text file that keeps them.
//!
//! The app looks for every supported model and remembers the ones it finds, so
//! a device keeps its place while it is unplugged. The file has a line for each
//! remembered model, in display order: its key for a meter row, or the key
//! after `tooltip:` or `off:`. The line `enhanced:dualsense` allows enhanced
//! Bluetooth reports. `estimates:off` and `alerts:off` turn those off. A key
//! after `low:` is a model whose low battery the user already knows about.

use std::fmt;

use crate::drawing::meter::MAX_ROWS;
use crate::drivers::{Device, by_key};

const TOOLTIP_PREFIX: &str = "tooltip:";
const OFF_PREFIX: &str = "off:";
const ENHANCED_REPORTS: &str = "enhanced:dualsense";
const NO_ESTIMATES: &str = "estimates:off";
const NO_ALERTS: &str = "alerts:off";
const LOW_PREFIX: &str = "low:";

/// Where a model's readings show up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Visibility {
    IconAndTooltip,
    TooltipOnly,
    /// Not shown and not read.
    Off,
}

impl Visibility {
    pub(crate) const ALL: [Self; 3] = [Self::IconAndTooltip, Self::TooltipOnly, Self::Off];
}

impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::IconAndTooltip => "Icon and tooltip",
            Self::TooltipOnly => "Tooltip only",
            Self::Off => "Off",
        })
    }
}

/// The remembered models. At most [`MAX_ROWS`] of them are on the icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    devices: Vec<(&'static Device, Visibility)>,
    /// Whether the user allowed switching a `DualSense` to enhanced Bluetooth
    /// reports.
    pub(crate) enhanced_reports: bool,
    /// Whether to learn how long each battery lasts, and show the time left.
    pub(crate) estimates: bool,
    /// Whether to show a notification when a battery gets low.
    pub(crate) alerts: bool,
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
            alerts: true,
            low: Vec::new(),
        }
    }
}

impl Settings {
    /// Reads the saved text and skips lines that this version does not know.
    pub(crate) fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            match line {
                ENHANCED_REPORTS => settings.enhanced_reports = true,
                NO_ESTIMATES => settings.estimates = false,
                NO_ALERTS => settings.alerts = false,
                _ => settings.parse_device(line),
            }
        }
        settings
    }

    fn parse_device(&mut self, line: &str) {
        if let Some(key) = line.strip_prefix(LOW_PREFIX) {
            if let Some(device) = by_key(key) {
                self.set_low(device, true);
            }
            return;
        }
        let (key, visibility) = if let Some(key) = line.strip_prefix(TOOLTIP_PREFIX) {
            (key, Visibility::TooltipOnly)
        } else if let Some(key) = line.strip_prefix(OFF_PREFIX) {
            (key, Visibility::Off)
        } else {
            (line, Visibility::IconAndTooltip)
        };
        if let Some(device) = by_key(key) {
            self.add(device, visibility);
        }
    }

    /// Returns the text to save, which [`parse`](Self::parse) reads back.
    pub(crate) fn to_text(&self) -> String {
        let devices = self.devices.iter().map(|(device, visibility)| {
            let prefix = match visibility {
                Visibility::IconAndTooltip => "",
                Visibility::TooltipOnly => TOOLTIP_PREFIX,
                Visibility::Off => OFF_PREFIX,
            };
            format!("{prefix}{}\n", device.key)
        });
        let switches = [
            (self.enhanced_reports, ENHANCED_REPORTS),
            (!self.estimates, NO_ESTIMATES),
            (!self.alerts, NO_ALERTS),
        ]
        .into_iter()
        .filter(|(is_written, _)| *is_written)
        .map(|(_, line)| format!("{line}\n"));
        let low = self
            .low
            .iter()
            .map(|device| format!("{LOW_PREFIX}{}\n", device.key));
        devices.chain(switches).chain(low).collect()
    }

    /// The models in the menu and the tooltip, in display order.
    pub(crate) fn shown(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|visibility| visibility != Visibility::Off)
    }

    /// The models with a meter row.
    pub(crate) fn on_icon(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|visibility| visibility == Visibility::IconAndTooltip)
    }

    pub(crate) fn off(&self) -> impl Iterator<Item = &'static Device> {
        self.devices_where(|visibility| visibility == Visibility::Off)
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
            Visibility::IconAndTooltip if !self.has_free_row(device) => Visibility::TooltipOnly,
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
    fn the_file_format_of_every_release_still_loads() {
        // 0.2 wrote bare keys, 0.4 added `tooltip:`, and 0.6 `enhanced:`.
        let text = "viper-v3-pro\r\ntooltip:xinput\r\ntooltip:dualsense\r\nenhanced:dualsense";
        let settings = Settings::parse(text);
        assert!(settings.enhanced_reports);
        assert!(settings.estimates && settings.alerts);
        assert_eq!(settings.shown().count(), 3);
        assert_eq!(settings.on_icon().count(), 1);
    }

    #[test]
    fn saved_text_reads_back_in_the_same_order() {
        let text = "tooltip:dualsense\nviper-v3-pro\noff:xinput\nenhanced:dualsense\n\
                    estimates:off\nalerts:off\nlow:viper-v3-pro\n";
        let mut settings = Settings::parse(text);
        assert_eq!(settings.to_text(), text);
        assert_eq!(settings.shown().count(), 2);
        assert!(!settings.set_low(device("viper-v3-pro"), true));
        assert!(settings.set_low(device("viper-v3-pro"), false));
    }

    #[test]
    fn unknown_and_repeated_lines_are_skipped() {
        let settings = Settings::parse("future-mouse\n\nxinput\noff:xinput\nenhanced:other\n");
        assert_eq!(settings.to_text(), "xinput\n");
    }

    #[test]
    fn a_found_device_starts_where_its_kind_belongs() {
        let mut settings = Settings::default();
        assert!(settings.remember(device("dualsense")));
        assert!(settings.remember(device("inzone-h9-ii")));
        assert_eq!(settings.to_text(), "tooltip:dualsense\ninzone-h9-ii\n");
        // A choice survives later scans.
        settings.set(device("inzone-h9-ii"), Visibility::Off);
        assert!(!settings.remember(device("inzone-h9-ii")));
        assert_eq!(settings.to_text(), "tooltip:dualsense\noff:inzone-h9-ii\n");
        settings.forget(device("inzone-h9-ii"));
        assert!(settings.remember(device("inzone-h9-ii")));
    }

    #[test]
    fn a_full_meter_sends_the_rest_to_the_tooltip() {
        let every_key: Vec<_> = catalog().map(|device| device.key).collect();
        let mut settings = Settings::parse(&every_key.join("\n"));
        assert_eq!(settings.on_icon().count(), MAX_ROWS);
        assert_eq!(settings.shown().count(), catalog().count());

        let last = settings.shown().last().unwrap();
        let first = settings.shown().next().unwrap();
        settings.set(last, Visibility::IconAndTooltip);
        assert_eq!(settings.visibility(last), Some(Visibility::TooltipOnly));
        // A model that already has a row can keep it.
        assert!(settings.has_free_row(first));
        settings.set(first, Visibility::TooltipOnly);
        settings.set(last, Visibility::IconAndTooltip);
        assert_eq!(settings.visibility(last), Some(Visibility::IconAndTooltip));
    }
}
