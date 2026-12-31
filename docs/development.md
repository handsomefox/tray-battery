# Build and test Tray Battery

On Windows, install the Visual Studio C++ build tools and the Windows SDK. Use the Rust version in [rust-toolchain.toml](../rust-toolchain.toml).

## Run the checks

Run these commands from the repository root. The Windows tests include the tray icon and settings. On Linux, the tests cover protocol decoding, device grouping, settings, labels, and meter rendering.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked -- --list
cargo test --workspace --locked
cargo machete
```

## Check the tray menu without hardware

In PowerShell, start a debug build with simulated readings.

```powershell
$env:TRAY_BATTERY_DEMO = '1'
cargo run --locked -p battery-app
```

1. Open **Devices**. Enable **Sony DualSense** and check that the menu lists two controllers.
2. Choose **Tooltip only** for a controller. Check that its reading stays in the menu after its meter row disappears.
3. Fill all five meter rows. Check that you can still enable another model with **Tooltip only**.
4. Choose **Exit**. Run `Remove-Item Env:TRAY_BATTERY_DEMO` before you start another debug build.

## Build the release executable

```sh
cargo build --release --locked -p battery-app
```

Run `tray-battery.exe` from Cargo's release directory. Release builds ignore `TRAY_BATTERY_DEMO`. Launch the executable again and check that only one icon appears.

With receivers unplugged, check for **Not detected**. Connect a device and choose **Refresh now**. Reopen the menu to check the reading.

For device IDs and report sources, see the [protocol reference](protocols.md).
