#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(any(windows, test))]
mod drivers;
#[cfg(windows)]
mod hid;
#[cfg(any(windows, test))]
mod meter;
#[cfg(any(windows, test))]
mod monitor;
#[cfg(any(windows, test))]
mod presentation;
#[cfg(any(windows, test))]
mod settings;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod updates;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    let instance = app_instance::acquire("tray-battery");
    if matches!(instance, Ok(app_instance::Instance::Secondary)) {
        return Ok(());
    }
    tray::run()?;
    app_update::restart_if_requested().inspect_err(|error| {
        tray::alert(&format!(
            "Update installed. Please reopen Tray Battery.\n\n{error}"
        ));
    })
}

#[cfg(not(windows))]
fn main() {
    panic!("Tray Battery requires Windows");
}
