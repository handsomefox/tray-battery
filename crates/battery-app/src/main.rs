//! Tray Battery: the battery levels of headsets, mice, and controllers in one
//! Windows tray icon.
//!
//! Each supported model has a driver in [`drivers`]. [`scan`] runs the drivers
//! and returns a [`reading`] for each model. [`labels`] and [`pages`] put the
//! readings into words, and [`drawing`] draws them. Only [`platform`] and
//! [`app`] call Windows, so the tests for the rest also run on Linux.

#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(
    not(windows),
    expect(dead_code, reason = "only the Windows modules use the rest")
)]

#[cfg(windows)]
mod app;
mod battery;
mod drawing;
mod drivers;
mod hid;
mod history;
mod labels;
mod pages;
#[cfg(windows)]
mod platform;
mod reading;
mod scan;
mod settings;

#[cfg(windows)]
fn main() {
    // Without the lock, run anyway. A second icon is better than none.
    let instance = app_instance::acquire(app::ID);
    if matches!(instance, Ok(app_instance::Instance::Secondary)) {
        return;
    }
    if let Err(error) = app::run() {
        app::dialog::error("Tray Battery could not start", &error.to_string());
        return;
    }
    // An updated copy waits for the lock, so release it first.
    drop(instance);
    if let Err(error) = app_update::restart_if_requested() {
        app::dialog::error(
            "The update is installed",
            &format!("Start Tray Battery again to use it. It could not restart itself: {error}"),
        );
    }
}

#[cfg(not(windows))]
fn main() {
    panic!("Tray Battery runs only on Windows");
}
