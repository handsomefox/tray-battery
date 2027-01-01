# Build and test Tray Battery

On Windows, install the Visual Studio C++ build tools and the Windows SDK. Use the Rust version in [rust-toolchain.toml](../rust-toolchain.toml).

## Run the checks

Run these commands from the repository root. On Linux, they cover everything except the code that calls Windows, in `app/` and `platform/`.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo machete
```

To check the Windows code from Linux, use [cargo-xwin](https://github.com/rust-cross/cargo-xwin) with a toolchain that has the `x86_64-pc-windows-msvc` target:

```sh
cargo xwin clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings
```

## Check the app without hardware

In PowerShell, start a debug build with simulated readings. It doesn't read or change your files, and release builds ignore the variable.

```powershell
$env:TRAY_BATTERY_DEMO = '1'
cargo run --locked -p battery-app
```

1. Check that a low battery alert for the mouse appears.
2. Open the menu and check that it lists three **Sony DualSense** controllers, and that the headset and the mouse show the time left.
3. Switch the headset to **Tooltip only** and check that its row leaves the icon.
4. Fill all five rows and check that **Icon and tooltip** is unavailable for other models.
5. Switch Windows between light and dark mode. Check the icon and the menu in both.
6. Choose **Exit**, and run `Remove-Item Env:TRAY_BATTERY_DEMO`.

Then start the app without the variable. Check that a second launch adds no second icon, and that a remembered device reads **Not detected** while it is unplugged.

To test an update, set `APP_UPDATE_PRETEND_VERSION` to an older version, such as `0.5.0`, before you start a debug build. Choose **Check for updates** and then **Update and restart**. This replaces the debug executable with the latest release.

## Add a model

1. Add a file for the model to its vendor's folder under [drivers](../crates/battery-app/src/drivers), and add the model to the vendor's list. If a model with the same protocol exists, reuse its code, as `razer/viper_v3_pro.rs` does with `razer/mouse.rs`.
2. For a new vendor, add a module and put its list in `VENDORS` in `drivers.rs`.
3. Add a row for the model to the tables in [devices.md](devices.md) and [protocols.md](protocols.md). A test fails until both have it.

Nothing else needs a change. The menu, the settings, and the icon take their models from the lists.
