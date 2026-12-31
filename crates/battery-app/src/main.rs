#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod hid;
#[cfg(any(windows, test))]
mod protocol;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    let instance = app_instance::acquire("tray-battery");
    if matches!(instance, Ok(app_instance::Instance::Secondary)) {
        return Ok(());
    }
    tray::run()
}

#[cfg(not(windows))]
fn main() {
    panic!("Tray Battery requires Windows");
}
