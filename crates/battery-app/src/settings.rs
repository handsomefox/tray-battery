//! One visibility choice per catalog entry. The file stores stable keys,
//! never menu indices. A bare key is the original 0.2/0.3 on-disk format.
use crate::drivers::{DEVICES, Device};
use crate::meter::MAX_ROWS;
use std::io;
#[cfg(windows)]
use std::{fs, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Icon,
    Tooltip,
    Off,
}

impl Mode {
    #[cfg(windows)]
    pub(crate) const ALL: [Self; 3] = [Self::Icon, Self::Tooltip, Self::Off];

    #[cfg(windows)]
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Icon => "Icon and tooltip",
            Self::Tooltip => "Tooltip only",
            Self::Off => "Off",
        }
    }
}

const ENHANCED: &str = "enhanced:dualsense";
const TOOLTIP_PREFIX: &str = "tooltip:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    modes: [Mode; DEVICES.len()],
    pub(crate) enhanced: bool,
}

#[cfg(windows)]
fn directory() -> io::Result<PathBuf> {
    app_folders::app_data_dir("tray-battery")
        .ok_or_else(|| io::Error::other("Local application data folder unavailable"))
}

impl Settings {
    fn from_catalog(mode: impl Fn(&Device) -> Mode) -> Self {
        Self {
            modes: std::array::from_fn(|i| mode(&DEVICES[i])),
            enhanced: false,
        }
    }

    #[cfg(windows)]
    pub(crate) fn load() -> io::Result<Self> {
        match fs::read_to_string(directory()?.join("devices.txt")) {
            Ok(text) => Self::parse(&text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn parse(data: &str) -> io::Result<Self> {
        let mut settings = Self::from_catalog(|device| {
            data.lines()
                .find_map(|line| {
                    if line == device.key {
                        Some(Mode::Icon)
                    } else if line.strip_prefix(TOOLTIP_PREFIX) == Some(device.key) {
                        Some(Mode::Tooltip)
                    } else {
                        None
                    }
                })
                .unwrap_or(Mode::Off)
        });
        settings.enhanced = data.lines().any(|line| line == ENHANCED);
        if settings.active().next().is_none() {
            return Err(io::Error::other("No known device in devices.txt"));
        }
        // Preserve monitoring if a hand-edited file requests too many meter rows.
        for mode in settings
            .modes
            .iter_mut()
            .filter(|m| **m == Mode::Icon)
            .skip(MAX_ROWS)
        {
            *mode = Mode::Tooltip;
        }
        Ok(settings)
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (Device, Mode)> {
        DEVICES.iter().copied().zip(self.modes)
    }

    pub(crate) fn active(&self) -> impl Iterator<Item = (Device, Mode)> {
        self.entries().filter(|(_, mode)| *mode != Mode::Off)
    }

    pub(crate) fn monitored(&self) -> Vec<Device> {
        self.active().map(|(device, _)| device).collect()
    }

    pub(crate) fn allows(&self, device: Device, mode: Mode) -> bool {
        let others = self.active().filter(|(d, _)| d.model != device.model);
        match mode {
            Mode::Off => others.count() > 0,
            Mode::Tooltip => true,
            Mode::Icon => others.filter(|(_, m)| *m == Mode::Icon).count() < MAX_ROWS,
        }
    }

    pub(crate) fn set(&mut self, device: Device, mode: Mode) {
        if !self.allows(device, mode) {
            return;
        }
        if let Some(index) = DEVICES.iter().position(|other| other.model == device.model) {
            self.modes[index] = mode;
        }
    }

    fn encode(&self) -> String {
        self.entries()
            .filter_map(|(d, mode)| match mode {
                Mode::Tooltip => Some(format!("{TOOLTIP_PREFIX}{}", d.key)),
                Mode::Icon => Some(d.key.to_owned()),
                Mode::Off => None,
            })
            .chain(self.enhanced.then(|| ENHANCED.to_owned()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[cfg(windows)]
    pub(crate) fn save(&self) -> io::Result<()> {
        let dir = directory()?;
        fs::create_dir_all(&dir)?;
        let temp = dir.join("devices.tmp");
        fs::write(&temp, self.encode())?;
        fs::rename(temp, dir.join("devices.txt"))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::from_catalog(|d| {
            if d.default_enabled {
                Mode::Icon
            } else {
                Mode::Off
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_ids_and_saved_keys_are_unique() {
        use std::collections::HashSet;
        let mut models = HashSet::new();
        let mut keys = HashSet::new();
        for device in DEVICES {
            assert!(models.insert(device.model));
            assert!(keys.insert(device.key));
            assert!(!device.key.starts_with(TOOLTIP_PREFIX));
        }
    }

    #[test]
    fn legacy_files_keep_all_selected_rows() {
        let settings = Settings::parse("dualsense\r\nxinput\r\n").unwrap();
        assert_eq!(settings.encode(), "xinput\ndualsense");
        assert!(settings.active().all(|(_, mode)| mode == Mode::Icon));
        assert_eq!(Settings::default().active().count(), 3);
        assert!(Settings::parse("unknown").is_err());
    }

    #[test]
    fn last_device_can_hide_from_icon_but_cannot_be_disabled() {
        let mut settings = Settings::parse("viper-v3-pro").unwrap();
        let mouse = settings.monitored()[0];
        settings.set(mouse, Mode::Tooltip);
        settings.set(mouse, Mode::Off);
        assert_eq!(settings.encode(), "tooltip:viper-v3-pro");
        assert_eq!(Settings::parse(&settings.encode()).unwrap(), settings);
    }

    #[test]
    fn only_disabled_devices_are_excluded_from_polling() {
        let mut settings =
            Settings::parse("inzone-h9-ii\nviper-v3-pro\ntooltip:xinput\ntooltip:dualsense")
                .unwrap();
        assert_eq!(settings.monitored().len(), 4);
        let headset = settings.monitored()[0];
        settings.set(headset, Mode::Off);
        assert_eq!(
            settings.encode(),
            "viper-v3-pro\ntooltip:xinput\ntooltip:dualsense"
        );
        assert_eq!(Settings::parse(&settings.encode()).unwrap(), settings);
    }

    #[test]
    fn excess_rows_stay_visible_on_hover() {
        let keys = DEVICES.iter().map(|d| d.key).collect::<Vec<_>>().join("\n");
        let mut settings = Settings::parse(&keys).unwrap();
        assert_eq!(settings.active().count(), DEVICES.len());
        let edge = DEVICES[MAX_ROWS];
        assert!(!settings.allows(edge, Mode::Icon));
        settings.set(DEVICES[0], Mode::Tooltip);
        settings.set(edge, Mode::Icon);
        assert!(
            settings
                .encode()
                .lines()
                .any(|line| line == "dualsense-edge")
        );
        assert!(settings.encode().contains("tooltip:dualshock-4"));
    }

    #[test]
    fn enhanced_reports_require_explicit_opt_in() {
        let mut settings = Settings::parse("tooltip:dualsense").unwrap();
        assert!(!settings.enhanced);
        settings.enhanced = true;
        assert_eq!(Settings::parse(&settings.encode()).unwrap(), settings);
        settings.enhanced = false;
        assert_eq!(settings.encode(), "tooltip:dualsense");
        assert!(!Settings::default().enhanced);
    }
}
