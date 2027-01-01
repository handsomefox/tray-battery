//! Checks for updates when the user asks, and installs them.

use std::cell::RefCell;

use app_update::{AppInfo, CheckPeriod, NoteBlock, Settings, Updater};

use super::dialog::{self, Question};
use super::window::{self, Waker};

const APP: AppInfo = AppInfo {
    name: "Tray Battery",
    owner: "handsomefox",
    repo: "tray-battery",
    bin: "tray-battery",
    version: env!("CARGO_PKG_VERSION"),
};

/// The longest release notes that fit a dialog on a small screen.
const MAX_NOTES: usize = 1200;

/// A dialog runs a message loop, which can call back into this. So never keep
/// the updater borrowed while showing one.
pub(super) struct Updates(RefCell<Updater>);

impl Updates {
    /// Contacts nothing. `waker` runs when a check or a download gets further.
    pub(super) fn new(waker: Waker) -> Self {
        Self(RefCell::new(Updater::new(APP, move || waker.wake())))
    }

    /// What a running check or download is doing.
    pub(super) fn progress(&self) -> Option<&'static str> {
        let updater = self.0.borrow();
        if updater.is_checking() {
            Some("Checking for updates…")
        } else if updater.is_busy() {
            Some("Downloading the update…")
        } else {
            None
        }
    }

    pub(super) fn check(&self) {
        self.0.borrow_mut().check_now();
        self.show_error();
    }

    /// Takes the next report from a check or a download.
    pub(super) fn continue_update(&self) {
        let was_checking = self.0.borrow().is_checking();
        let was_busy = self.0.borrow().is_busy();
        self.0.borrow_mut().poll(&mut Settings {
            period: CheckPeriod::Never,
            ..Settings::default()
        });
        if !was_busy || self.0.borrow().is_busy() || self.show_error() {
            return;
        }
        if was_checking {
            self.show_result();
            return;
        }
        let installed = self.0.borrow_mut().install_and_restart();
        match installed {
            Ok(()) => window::quit(),
            Err(error) => dialog::error("The update failed", &error),
        }
    }

    /// Shows why the last step failed. Returns whether it did.
    fn show_error(&self) -> bool {
        let error = self.0.borrow().error().map(str::to_owned);
        if let Some(error) = &error {
            dialog::error("The update failed", error);
        }
        error.is_some()
    }

    fn show_result(&self) {
        let can_install = self.0.borrow().can_install();
        let release = self
            .0
            .borrow()
            .update()
            .map(|update| update.latest().clone());
        let Some(release) = release else {
            let text = format!("Version {} is the latest.", APP.version);
            dialog::inform("Tray Battery is up to date", &text);
            return;
        };
        if !can_install {
            let open = dialog::confirm(&Question {
                heading: &format!("Download version {} yourself", release.version),
                text: "Tray Battery cannot replace itself in this folder.",
                accept: "Open the download page",
                is_risky: false,
            });
            if open {
                window::open_url(&APP.releases_page());
            }
            return;
        }
        let accepted = dialog::confirm(&Question {
            heading: &format!("Update to version {}?", release.version),
            text: &plain_text(&release.notes),
            accept: "Update and restart",
            is_risky: false,
        });
        if accepted {
            self.0.borrow_mut().download();
            self.show_error();
        }
    }
}

/// Converts release notes to text, cut after the last block that fits.
fn plain_text(notes: &str) -> String {
    let mut text = String::new();
    for block in app_update::parse_notes(notes) {
        let line = match block {
            NoteBlock::Heading(line) | NoteBlock::Paragraph(line) => line,
            NoteBlock::Bullet(line) => format!("• {line}"),
        };
        if text.len() + line.len() > MAX_NOTES {
            text.push('…');
            break;
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_lose_their_markup_and_end_after_a_whole_block() {
        let long = format!("- First\n- {}", "x".repeat(MAX_NOTES));
        assert_eq!(plain_text(&long), "• First\n…");
    }
}
