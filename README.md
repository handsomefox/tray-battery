# Tray Battery

[![CI](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Monitor headsets, mice and controllers from one Windows tray icon. Tray Battery uses HID reports and Windows XInput, without vendor software or administrator rights. It only needs a network connection when you check for updates.

## Install and use

1. Download the Windows x86-64 ZIP from the [latest release](https://github.com/handsomefox/tray-battery/releases/latest). The release includes SHA256SUMS for verification.
2. Extract the ZIP and run `tray-battery.exe`. On Windows 10 or 11 x64, install the [Microsoft Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) if Windows reports a missing VCRUNTIME140.dll.
3. Look under the **^** arrow beside the clock. Drag the icon onto the taskbar to keep the meter visible.
4. Click or right-click the icon and open **Devices**. Each model has three display options.

| Option | Meter row | Tooltip and menu | Battery queries |
| --- | --- | --- | --- |
| Icon and tooltip | Yes | Yes | Yes |
| Tooltip only | No | Yes | Yes |
| Off | No | No | No |

For example, choose **Icon and tooltip** for the INZONE and Viper, **Tooltip only** for Xbox and DualSense, and **Off** for the Cloud III. The meter shows two rows. Hover to check the controllers. If all active devices use **Tooltip only**, the battery logo stays in the tray.

Keep at least one model active. Your choices apply to all connected units of each model and are saved in `%LOCALAPPDATA%\tray-battery\devices.txt`. Devices enabled in older versions keep their meter rows.

## Read the meter

Rows follow menu order. Each model on the icon shows its lowest available reading, so plugging in another controller doesn't shift other rows. Hover for battery readings and power status. Windows limits the tooltip to 127 characters. The app shortens readings to fit and shows an ellipsis if necessary. Click for the full list. A **+** means charging on Sony and Razer, or a connected power cable on HyperX. While a device reports charging below 100%, a highlight moves across its filled segments unless Windows animations are off. A dot means the power state is unknown. A dash and empty row mean there's no reading. If every reading is missing, the app shows its battery logo instead.

| Level | Meter |
| --- | --- |
| 66–100% | Four green segments |
| 41–65% | Three yellow segments |
| 21–40% | Two orange segments |
| 0–20% | One red segment |

The app checks at launch and waits 30 seconds between scans. Choose **Refresh now** for an immediate scan, then reopen the menu to see the result.

## Startup and updates

**Start with Windows** is off by default. It registers the current executable in your account's Run key. If you move the folder, launch the new copy and choose **Repair Start with Windows**. The app asks before changing the location. Windows Startup Apps settings and system policy can still prevent launch. Uncheck the option before deleting the app.

**Check for updates** contacts GitHub and shows release notes. Confirm to download, verify and restart in place. The shared updater checks SHA256SUMS and GitHub asset digests before replacing the executable. If the folder is read-only, exit and extract a fresh copy to a writable folder. Version 0.1.0 requires one manual upgrade.

## Supported hardware

| Device | USB VID:PID | Battery report |
| --- | --- | --- |
| Sony INZONE H9 II receiver in PC mode | 054C:0FA8 | 0–100% directly |
| Razer Viper V3 Pro receiver | 1532:00C1 | 0–255 rounded to the nearest percent |
| Razer Viper V3 Pro over USB | 1532:00C0 | Same scale, preferred when both connections work |
| HyperX Cloud III Wireless receiver (experimental) | 03F0:05B7 | 0–100% directly, plus cable presence |
| Sony DualSense (experimental) | 054C:0CE6 | USB or extended Bluetooth input reports |
| Xbox / XInput controllers | Windows player slots 1–4 | Empty, Low, Medium or Full |

### Controllers

Controller monitoring is off by default. Your existing device selection stays unchanged after an update.

**Xbox / XInput.** The menu lists each connected player slot separately, including wired controllers. Player numbers can change after reconnection. The meter shows the lowest known wireless level, from one red segment for Empty to four green segments for Full. [XInput](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_battery_information) provides no exact percentage or charging flag. Wired and unknown battery types are excluded from the meter. Some Bluetooth drivers report Wired or Unknown. Other XInput-compatible devices, including virtual controllers, can appear here too.

**DualSense.** The menu shows each standard controller with a valid report and labels its connection as USB or Bluetooth. The controller reports ten-point ranges, so `~65%` means 60–69%. USB and extended Bluetooth reports include charge status. Basic Bluetooth reports omit it. Tray Battery leaves the controller's input mode alone to avoid disrupting games. If the reading is unavailable, try a USB data cable. The report layout follows [SDL](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_ps5.c) and [hid-playstation](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c).

### Headsets and mouse

HyperX support covers battery monitoring only. Cable presence does not establish whether current is flowing. The protocol is based on the [Linux driver](https://github.com/yaroslavtarasov2019/hx-cloud3-wireless-linux-driver) and [HyperXWM](https://github.com/Medprj/HyperXWM) and still needs verification on physical hardware.

Windows can expose several HID interfaces for one accessory. The app groups successful readings by device container, preferring USB where available. A receiver and a cable that Windows identifies as separate devices can appear separately. When several devices of the same model are connected, the menu and tooltip append `(#1)`, `(#2)` and so on. Xbox numbers follow the Windows player slots. HID numbers describe the current scan. Single devices have no suffix.

The app sends status queries only. It never changes accessory settings. It reads the charging flag separately from the connection type, so a plugged-in mouse can show **Not charging**.

## If a reading is missing

- **Not detected** means Windows did not list a matching HID device. Check the receiver, the headset's PC mode switch or the USB data cable. For Xbox, check that Windows recognizes the controller through XInput.
- **Unavailable** means a matching device did not give a usable reading. Wake the mouse or turn on the headset, check the receiver light and refresh. If the problem persists, try closing INZONE Hub, Synapse or NGENUITY. A sleeping wireless mouse can report zero, so the app retries and hides that value. A wired zero is valid.
- **Power unknown** means the device returned a battery level but no valid charging or cable flag.
- **HID scan failed** means Windows could not list the interfaces. Refresh after devices finish connecting.

## Build and test

Use the pinned Rust toolchain with the Visual Studio C++ build tools and Windows SDK on Windows.

```sh
cargo build --release --locked -p battery-app
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

The protocol tests also run on Linux. They exercise synthetic reports, including examples from the Sony headset and Razer mouse PowerShell probes. A live hardware check still requires the receivers.

Protocol references from the probes include [zoneout](https://github.com/marcinjakubowski/zoneout) for Sony audio status and [viper-tray](https://github.com/damianyoko/viper-tray) and [OpenRazer](https://github.com/openrazer/openrazer) for Razer feature reports.

## License

[MIT](LICENSE)
