//! The **Start with Windows** setting.

use app_autostart::{Autostart, Error, Status};

use super::dialog::{self, Question};
use super::{ID, window};

/// Whether Windows starts this copy. An entry that cannot be read counts as
/// off, and choosing it explains why.
pub(super) fn is_on() -> bool {
    matches!(status(), Ok((_, Status::On)))
}

fn status() -> Result<(Autostart, Status), Error> {
    let autostart = Autostart::new(ID)?;
    let status = autostart.status()?;
    Ok((autostart, status))
}

pub(super) fn toggle() {
    if let Err(error) = try_toggle() {
        dialog::error("Start with Windows did not change", &error.to_string());
    }
}

fn try_toggle() -> Result<(), Error> {
    let (autostart, status) = status()?;
    match status {
        Status::On => autostart.disable(),
        Status::Off => autostart.enable(),
        Status::TurnedOffInWindows => {
            let open = dialog::confirm(&Question {
                heading: "Turn on Tray Battery in Windows Settings",
                text: "Tray Battery is turned off in the list of startup apps, and only you can \
                       turn it on there.",
                accept: "Open Settings",
                is_risky: false,
            });
            if open {
                window::open_url("ms-settings:startupapps");
            }
            Ok(())
        }
        Status::OtherCopy(path) => {
            let replace = dialog::confirm(&Question {
                heading: "Start this copy instead?",
                text: &format!(
                    "Windows starts another copy of Tray Battery:\n{}",
                    path.display()
                ),
                accept: "Start this copy",
                is_risky: false,
            });
            if replace {
                autostart.replace_other_copy()?;
            }
            Ok(())
        }
        Status::Foreign => Err(Error::NotOurs),
    }
}
