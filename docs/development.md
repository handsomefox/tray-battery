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

The value `1` simulates a usual set of devices, and `2` simulates several controllers of the same model.

1. With the value `1`, check that the icon shows a charging battery above a red one, and that a low battery alert for the mouse appears. Check that the panel lists a keyboard and a Bluetooth headset. Click the alert and check that the panel opens with the mouse at the top.
2. Leave the panel open and check that the charge of the headset goes up.
3. Click the gear, then **Notifications**. Switch on **Fully charged** and check that a notification appears when the headset reaches 100%. Choose **10% or less** and check that the mouse is orange on the icon.
4. Close the panel with Esc, with a click elsewhere, and with a second click on the icon.
5. Click the mouse in the panel, choose **Show only in the panel**, and check that the icon has one battery left.
6. Click the gear, open **Devices** and then a device with the arrow keys and Enter, and go back with Esc. Check that the focus returns to the line that you opened, and that the panel keeps its size.
7. Switch Windows between light and dark mode, and to another display scale. Check the icon, every page of the panel, and the menu in each. Scroll the **Devices** page with the wheel and with the arrow keys.
8. Exit, and start the app with the value `2`. Check that the panel lists three **Sony DualSense** controllers, and that the mouse reads **Off or asleep**. Put five models on the icon. Then click the gear, open **Devices** and **Sony DualShock 4**, and check that **Show on the tray icon** is unavailable.
9. Exit, and run `Remove-Item Env:TRAY_BATTERY_DEMO`.

Then start the app without the variable. Check that a second launch adds no second icon, and that a remembered device reads **Not connected** while it is unplugged. To see the welcome notification, exit the app and move `%LOCALAPPDATA%\tray-battery\settings.json` to another folder first.

To test an update, set `APP_UPDATE_PRETEND_VERSION` to an older version, such as `0.5.0`, before you start a debug build. Choose **Check for updates** and click **Update to version**. This replaces the debug executable with the latest release.

## Add a model

1. Find the vendor's folder under [drivers](../crates/battery-app/src/drivers). If the model speaks a protocol that is already there, add a line to the table of models, such as `razer/mice.rs`. The line has the key for the settings file, the name, and the hardware IDs.
2. If the protocol is new, add a file for it. For a device that answers a short request with a short reply, describe the protocol as a `Protocol` with the functions in `request.rs`, as `alienware.rs` does. Otherwise, implement `Driver`. A model with its own protocol gets a file with its exact name, such as `sony/inzone_h9_ii.rs`.
3. For a new vendor, add a module and put its list in `MODELS` in `drivers.rs`. Check that `SUPPORTED` in the same file names the vendor. It is the text on the **Devices** page.
4. Add a row for the model to the tables in [devices.md](devices.md) and [protocols.md](protocols.md). A test fails until both have it. Put **No** under **Tested** until someone has used the real device.

Logitech mice and keyboards and Bluetooth devices aren't in any table, because a scan finds their names.

Nothing else needs a change. The panel, the settings, and the icon take their models from the lists.
