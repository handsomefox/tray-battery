//! Checks for updates when the user asks, and installs them. The page about
//! the app shows how far that is.

use std::cell::{Cell, RefCell};

use app_update::{AppInfo, CheckPeriod, Settings, Updater};

use super::window::Waker;
use crate::pages::Update;

const APP: AppInfo = AppInfo {
    name: "Tray Battery",
    owner: "handsomefox",
    repo: "tray-battery",
    bin: "tray-battery",
    version: env!("CARGO_PKG_VERSION"),
};

pub(super) struct Updates {
    updater: RefCell<Updater>,
    /// Whether the last request was for a download. Otherwise it was a check,
    /// which can fail although an earlier one found an update.
    wants_download: Cell<bool>,
}

impl Updates {
    /// Contacts nothing. `waker` runs when a check or a download gets further.
    pub(super) fn new(waker: Waker) -> Self {
        Self {
            updater: RefCell::new(Updater::new(APP, move || waker.wake())),
            wants_download: Cell::new(false),
        }
    }

    pub(super) fn state(&self) -> Update {
        let updater = self.updater.borrow();
        if updater.is_checking() {
            return Update::Checking;
        }
        let has_failed = updater.error().is_some();
        if has_failed && !self.wants_download.get() {
            return Update::CheckFailed;
        }
        let Some(update) = updater.update() else {
            return if updater.is_up_to_date() {
                Update::UpToDate
            } else {
                Update::NotChecked
            };
        };
        let version = update.latest().version.to_string();
        if let Some((received, total)) = updater.progress() {
            let percent = total.map_or(0, |total| received * 100 / total.max(1));
            Update::Downloading(version, percent)
        } else if !updater.can_install() {
            Update::Manual(version)
        } else if has_failed {
            Update::Failed(version)
        } else {
            Update::Available(version)
        }
    }

    pub(super) fn check(&self) {
        let mut updater = self.updater.borrow_mut();
        // A download goes on, and its result matters more.
        if !updater.is_busy() {
            self.wants_download.set(false);
            updater.check_now();
        }
    }

    /// Downloads the update. [`continue_update`](Self::continue_update) does
    /// the rest.
    pub(super) fn install(&self) {
        self.wants_download.set(true);
        self.updater.borrow_mut().download();
    }

    /// Takes the next report from a check or a download, and installs what the
    /// download got. Returns whether the app must exit, so that the new version
    /// can start.
    pub(super) fn continue_update(&self) -> bool {
        let mut updater = self.updater.borrow_mut();
        let was_downloading = updater.progress().is_some();
        updater.poll(&mut Settings {
            period: CheckPeriod::Never,
            ..Settings::default()
        });
        was_downloading
            && !updater.is_busy()
            && updater.error().is_none()
            && updater.install_and_restart().is_ok()
    }
}
