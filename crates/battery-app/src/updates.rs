//! Native tray front end for the shared updater. Only an explicit check
//! starts network activity. Worker reports wake the hidden window.
use std::cell::Cell;

use app_update::{AppInfo, CheckPeriod, Settings, Updater};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{PostMessageW, PostQuitMessage, WM_APP},
};

use crate::tray::{alert, confirm, inform};

pub(super) const WAKE: u32 = WM_APP + 3;
const APP: AppInfo = AppInfo {
    name: "Tray Battery",
    owner: "handsomefox",
    repo: "tray-battery",
    bin: "tray-battery",
    version: env!("CARGO_PKG_VERSION"),
};

thread_local! {
    // Remove the updater while processing a message. A nested message loop
    // inside a confirmation dialog cannot start a second update.
    static UPDATER: Cell<Option<Updater>> = const { Cell::new(None) };
}

pub(super) fn init(hwnd: HWND) {
    let address = hwnd as usize;
    UPDATER.set(Some(Updater::new(APP, move || {
        // SAFETY: only a window identifier crosses threads, with no payload.
        unsafe { PostMessageW(address as HWND, WAKE, 0, 0) };
    })));
}

pub(super) fn menu() -> (&'static str, bool) {
    let updater = UPDATER.take();
    let item = match &updater {
        None => ("Updating…", false),
        Some(u) if u.is_checking() => ("Checking for updates…", false),
        Some(u) if u.is_busy() => ("Downloading update…", false),
        _ => (
            concat!("Check for &updates…  (", env!("CARGO_PKG_VERSION"), ")"),
            true,
        ),
    };
    UPDATER.set(updater);
    item
}

pub(super) fn handle(check: bool) {
    let Some(mut updater) = UPDATER.take() else {
        return;
    };
    if check && !updater.is_busy() {
        updater.check_now();
        if let Some(error) = updater.error().filter(|_| !updater.is_busy()) {
            alert(error);
        }
    } else if updater.is_busy() {
        let checking = updater.is_checking();
        updater.poll(&mut Settings {
            period: CheckPeriod::Never,
            ..Settings::default()
        });
        if !updater.is_busy()
            && let Err(error) = completed(&mut updater, checking)
        {
            alert(&error);
        }
    }
    UPDATER.set(Some(updater));
}

fn completed(updater: &mut Updater, checking: bool) -> Result<(), String> {
    if let Some(error) = updater.error() {
        return Err(error.into());
    }
    if !checking {
        updater.install_and_restart()?;
        // SAFETY: the swap completed on the GUI thread. Its loop must now exit.
        unsafe { PostQuitMessage(0) };
        return Ok(());
    }
    let Some(update) = updater.update() else {
        inform(&format!("Tray Battery {} is up to date.", APP.version));
        return Ok(());
    };
    let release = update.latest();
    if !updater.can_install() {
        return Err(format!(
            "Version {} is available but cannot be installed here.\n\n{}",
            release.version,
            APP.releases_page()
        ));
    }
    let lines = app_update::parse_notes(&release.notes)
        .into_iter()
        .map(|block| match block {
            app_update::NoteBlock::Heading(s) | app_update::NoteBlock::Paragraph(s) => s,
            app_update::NoteBlock::Bullet(s) => format!("• {s}"),
        })
        .collect::<Vec<_>>();
    let notes: String = lines.join("\n").chars().take(1200).collect();
    if confirm(&format!(
        "Download Tray Battery {} and restart after verification?\n\n{notes}",
        release.version
    )) {
        updater.download();
        if !updater.is_busy() {
            return Err(updater
                .error()
                .unwrap_or("Could not start download.")
                .into());
        }
    }
    Ok(())
}
