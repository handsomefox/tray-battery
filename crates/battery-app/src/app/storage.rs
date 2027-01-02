//! The files in `%LOCALAPPDATA%\tray-battery`: `settings.json` for the choices
//! of the user, and `history.json` for how long the batteries last and their last readings.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{ID, dialog};
use crate::history::History;
use crate::settings::Settings;

const SETTINGS: &str = "settings";
const HISTORY: &str = "history";

pub(super) struct Storage {
    /// `None` keeps everything only in memory.
    folder: Option<PathBuf>,
}

/// What the app starts with.
pub(super) struct Saved {
    pub(super) storage: Storage,
    pub(super) settings: Settings,
    pub(super) history: History,
    pub(super) is_first_launch: bool,
}

impl Storage {
    /// Loads the files. Without a settings file, this is the first launch. If
    /// the settings fail to load, it tells the user and starts with empty ones,
    /// and the next scan fills them. The app can learn a lost history again.
    pub(super) fn open() -> Saved {
        // Simulated devices must not end up in the real file.
        #[cfg(debug_assertions)]
        if super::demo::is_on() {
            return Saved {
                storage: Self { folder: None },
                settings: super::demo::settings(),
                history: super::demo::history(),
                is_first_launch: false,
            };
        }
        let storage = Self {
            folder: app_folders::app_data_dir(ID),
        };
        let settings = storage.load(SETTINGS).unwrap_or_else(|error| {
            dialog::error("Your settings could not be loaded", &error.to_string());
            Some(Settings::default())
        });
        let history = storage.load(HISTORY).ok().flatten().unwrap_or_default();
        Saved {
            storage,
            is_first_launch: settings.is_none(),
            settings: settings.unwrap_or_default(),
            history,
        }
    }

    /// Returns `None` if there is no file yet.
    fn load<T: DeserializeOwned>(&self, name: &str) -> io::Result<Option<T>> {
        let Some(folder) = &self.folder else {
            return Err(io::Error::other(
                "Windows did not say where the local app data folder is.",
            ));
        };
        match fs::read(folder.join(name).with_extension("json")) {
            Ok(text) => Ok(Some(serde_json::from_slice(&text)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(super) fn save(&self, settings: &Settings) -> io::Result<()> {
        self.write(SETTINGS, settings)
    }

    pub(super) fn save_history(&self, history: &History) -> io::Result<()> {
        self.write(HISTORY, history)
    }

    fn write(&self, name: &str, contents: &impl Serialize) -> io::Result<()> {
        let Some(folder) = &self.folder else {
            return Ok(());
        };
        fs::create_dir_all(folder)?;
        // Replace the file in one step, so that a crash leaves the old one.
        let file = folder.join(name);
        let temporary = file.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(contents)?)?;
        fs::rename(temporary, file.with_extension("json"))
    }
}
