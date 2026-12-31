use crate::drivers::{DEVICES, Device};
use std::{fs, io, path::PathBuf};

#[derive(Clone)]
pub(super) struct Settings {
    pub(super) devices: Vec<Device>,
}

fn directory() -> io::Result<PathBuf> {
    app_folders::app_data_dir("tray-battery")
        .ok_or_else(|| io::Error::other("Local application data folder unavailable"))
}

impl Settings {
    pub(super) fn load() -> io::Result<Self> {
        let data = match fs::read_to_string(directory()?.join("devices.txt")) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        Self::parse(&data)
    }

    fn parse(data: &str) -> io::Result<Self> {
        let devices: Vec<_> = DEVICES
            .iter()
            .copied()
            .filter(|d| data.lines().any(|line| line == d.key))
            .collect();
        if devices.is_empty() {
            return Err(io::Error::other("No known device in devices.txt"));
        }
        Ok(Self { devices })
    }

    pub(super) fn includes(&self, d: &Device) -> bool {
        self.devices.iter().any(|other| other.key == d.key)
    }

    pub(super) fn toggle(&mut self, device: Device) {
        if self.includes(&device) && self.devices.len() == 1 {
            return;
        }
        // Always rebuild in catalog order so row positions survive a restart.
        self.devices = DEVICES
            .iter()
            .copied()
            .filter(|d| {
                let selected = self.includes(d);
                if d.key == device.key {
                    !selected
                } else {
                    selected
                }
            })
            .collect();
    }

    pub(super) fn save(&self) -> io::Result<()> {
        let dir = directory()?;
        fs::create_dir_all(&dir)?;
        let data = self
            .devices
            .iter()
            .map(|d| d.key)
            .collect::<Vec<_>>()
            .join("\n");
        let temp = dir.join("devices.tmp");
        fs::write(&temp, data)?;
        fs::rename(temp, dir.join("devices.txt"))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            // Keep the original three rows on upgrades with no saved settings.
            devices: DEVICES
                .iter()
                .copied()
                .filter(|d| d.default_enabled)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controllers_are_opt_in_and_follow_menu_order() {
        let defaults = Settings::default();
        let selected = Settings::parse("dualsense\nxinput").unwrap();
        assert_eq!(selected.devices.len(), 2);
        assert_eq!(selected.devices[0].key, "xinput");
        assert!(
            selected
                .devices
                .iter()
                .all(|device| !defaults.includes(device))
        );
    }

    #[test]
    fn mouse_only_and_last_device_guard() {
        let mut settings = Settings::parse("viper-v3-pro\r\n").unwrap();
        settings.toggle(DEVICES[1]);
        assert_eq!(settings.devices.len(), 1);
        assert!(settings.includes(&DEVICES[1]));
        settings.toggle(DEVICES[0]);
        assert!(settings.includes(&DEVICES[0]));
        assert!(Settings::parse("unknown").is_err());
    }
}
