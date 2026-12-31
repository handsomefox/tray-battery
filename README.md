# Tray Battery

[![CI](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

See the battery level and charging state of a Sony INZONE H9 II and a Razer Viper V3 Pro in the Windows notification area. Tray Battery queries the USB HID devices directly. It runs without administrator rights, vendor software or a network connection.

## Install and use

1. Download the Windows x86-64 ZIP from the [latest release](https://github.com/handsomefox/tray-battery/releases/latest). The release includes SHA256SUMS for verification.
2. Extract the ZIP and run `tray-battery.exe`. On Windows 10 or 11 x64, install the [Microsoft Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) if Windows reports a missing VCRUNTIME140.dll.
3. Hover over the mint battery icon to see both readings. If Windows hides it, open the **^** menu next to the clock. You can drag the icon onto the taskbar.

Click or right-click the icon for the same readings, **Refresh now** and **Exit**. The app checks at launch and waits 30 seconds between scans. Reopen the menu to see a new reading. To update, exit the running copy and replace it with the next release.

Example readings

```text
Sony INZONE H9 II     86% · Charging
Razer Viper V3 Pro    Wireless · 65% · Not charging
```

## Supported hardware

| Device | USB VID:PID | Battery report |
| --- | --- | --- |
| Sony INZONE H9 II receiver in PC mode | 054C:0FA8 | 0–100% directly |
| Razer Viper V3 Pro receiver | 1532:00C1 | 0–255 rounded to the nearest percent |
| Razer Viper V3 Pro over USB | 1532:00C0 | Same scale, preferred when both connections work |

The app sends status queries only. It never changes accessory settings. It reads the charging flag separately from the connection type, so a plugged-in mouse can show **Not charging**.

## If a reading is missing

- **Not detected** means Windows did not list a matching HID device. Check the receiver, the headset's PC mode switch or the mouse's USB data cable.
- **Unavailable** means a matching device did not give a usable reading. Wake the mouse or turn on the headset, check the receiver light and refresh. If the problem persists, try closing INZONE Hub or Synapse. A sleeping wireless mouse can report zero, so the app retries and hides that value. A wired zero is valid.
- **Charge state unknown** means the mouse returned a battery level but no valid charging flag.
- **HID scan failed** means Windows could not list the interfaces. Refresh after devices finish connecting.

## Build and test

Use the pinned Rust toolchain with the Visual Studio C++ build tools and Windows SDK on Windows.

```sh
cargo build --release --locked -p battery-app
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

The protocol tests also run on Linux. They exercise synthetic reports based on working PowerShell probes. A live hardware check still requires the receivers.

Protocol references from the probes include [zoneout](https://github.com/marcinjakubowski/zoneout) for Sony audio status and [viper-tray](https://github.com/damianyoko/viper-tray) and [OpenRazer](https://github.com/openrazer/openrazer) for Razer feature reports.

## License

[MIT](LICENSE)
