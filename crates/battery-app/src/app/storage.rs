//! The settings file, `%LOCALAPPDATA%\tray-battery\devices.txt`.

use std::fs;
use std::io;
use std::path::PathBuf;

use super::{ID, dialog};
use crate::settings::Settings;

const FILE: &str = "devices.txt";
const TEMPORARY_FILE: &str = "devices.tmp";

pub(super) struct Storage {
    /// `None` keeps the settings only in memory.
    folder: Option<PathBuf>,
}

impl Storage {
    /// Loads the settings. If that fails, it tells the user and starts with
    /// empty ones, and the next scan fills them.
    pub(super) fn open() -> (Self, Settings) {
        // Simulated devices must not end up in the real file.
        #[cfg(debug_assertions)]
        if super::demo::is_on() {
            return (Self { folder: None }, Settings::default());
        }
        let storage = Self {
            folder: app_folders::app_data_dir(ID),
        };
        let settings = storage.load().unwrap_or_else(|error| {
            dialog::error("Your settings could not be loaded", &error.to_string());
            Settings::default()
        });
        (storage, settings)
    }

    fn load(&self) -> io::Result<Settings> {
        let Some(folder) = &self.folder else {
            return Err(io::Error::other(
                "Windows did not say where the local app data folder is.",
            ));
        };
        match fs::read(folder.join(FILE)) {
            Ok(text) => Ok(Settings::parse(&String::from_utf8_lossy(&text))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(error) => Err(error),
        }
    }

    pub(super) fn save(&self, settings: &Settings) -> io::Result<()> {
        let Some(folder) = &self.folder else {
            return Ok(());
        };
        fs::create_dir_all(folder)?;
        // Replace the file in one step, so that a crash leaves the old one.
        let temporary = folder.join(TEMPORARY_FILE);
        fs::write(&temporary, settings.to_text())?;
        fs::rename(temporary, folder.join(FILE))
    }
}
