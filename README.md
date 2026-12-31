# Tray Battery

[![CI](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Tray Battery shows the battery levels of supported headsets, mice, and controllers in one Windows tray icon. Hover over the icon for individual readings. Click it for the full list and settings.

**[Download Tray Battery for Windows 10 or 11 (x64)](https://github.com/handsomefox/tray-battery/releases/latest)**

## Contents

| Using Tray Battery | Reference |
| --- | --- |
| [Install Tray Battery](#install-tray-battery) | [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md) |
| [Choose what appears on the icon](#choose-what-appears-on-the-icon) | [Meter colors and symbols](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#meter) |
| [Check a battery](#check-a-battery) | [Multiple devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#multiple-devices) |
| [Restore a missing reading](#restore-a-missing-reading) | [Status messages](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#status-messages) |
| [Start Tray Battery when you sign in](#start-tray-battery-when-you-sign-in) | [Release notes](https://github.com/handsomefox/tray-battery/blob/main/CHANGELOG.md) |
| [Install an update](#install-an-update) | [Development](#development) |

## Install Tray Battery

1. Download the Windows x86-64 ZIP from the [latest release](https://github.com/handsomefox/tray-battery/releases/latest). To verify the archive, compare its SHA-256 hash with the entry in `SHA256SUMS`.
2. Extract the ZIP to a folder you can write to.
3. Run `tray-battery.exe`.
4. If the icon is hidden, open the **^** menu beside the clock. Drag the icon onto the taskbar to keep it visible.

If Windows reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).

Tray Battery runs without administrator rights or vendor software. It connects to GitHub only when you check for updates.

## Choose what appears on the icon

Click the tray icon and open **Devices**. Choose a setting for each model.

- **Icon and tooltip** adds a row to the meter.
- **Tooltip only** shows readings when you hover over the icon or open the menu.
- **Off** stops battery checks for that model.

For a two-row meter, set your headset and mouse to **Icon and tooltip**. Choose **Tooltip only** for your controllers. Turn off models you don't own.

The icon fits five rows. If the meter is full, switch one model to **Tooltip only** to free a row.

The tooltip skips undetected devices. Open the menu to see which models report **Not detected**.

Controllers are off by default. Keep at least one model enabled. Tray Battery saves your choices in `%LOCALAPPDATA%\tray-battery\devices.txt`.

## Check a battery

Read the meter from top to bottom in menu order. Four green segments mean at least 66% charge. One red segment means 20% or less. For Xbox controllers, the meter uses a [Bluetooth percentage or an XInput level](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#xbox-controllers).

If you connect two controllers of the same model, the meter shows the lower reading. Open the menu to see both, each with a number such as `Sony DualSense (#1)`.

The menu below shows simulated readings for a headset, a mouse, and two controllers. The `~` marks an estimate.

![Tray menu showing the INZONE at 86%, the Viper at 65%, and two DualSense controllers at about 75% and 35%](https://raw.githubusercontent.com/handsomefox/tray-battery/main/docs/readings.png)

Tray Battery checks at launch and waits 30 seconds between scans. To check sooner, choose **Refresh now**. Reopen the menu to see the result.

## Restore a missing reading

First, check the [status message](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#status-messages) in the tray menu.

- For a headset, check the receiver light. Set the INZONE receiver to PC mode.
- For a sleeping mouse, move the mouse to wake it.
- For a PlayStation controller with no Bluetooth reading, try a USB data cable.
- If a standard DualSense shows **Basic mode, no battery data**, you can also use **Settings** → **Enhanced DualSense Bluetooth reports**. Read the warning before you enable it. Some games may stop recognizing the controller. If that happens, turn the setting off and reconnect the controller.
- For an Xbox controller, check that Windows recognizes it as a game controller.

Choose **Refresh now**. If a headset or mouse still shows **Unavailable**, close its vendor software and try again.

## Start Tray Battery when you sign in

Select **Start with Windows** in the tray menu. If you move the app, run it from the new folder and select **Repair Start with Windows**. Confirm the new location.

If the app doesn't start at sign-in, check **Startup apps** in Windows Settings. Before you delete the app, clear **Start with Windows**.

## Install an update

Choose **Check for updates** to read the release notes. If you confirm the download, Tray Battery checks the archive against `SHA256SUMS` and the GitHub asset digest. It then replaces the executable and restarts.

If you use version 0.1.0 or the app folder is read-only, exit Tray Battery. Extract the latest ZIP to a writable folder and run the new copy.

## Development

- [Build and test Tray Battery](https://github.com/handsomefox/tray-battery/blob/main/docs/development.md)
- [Battery protocols and device IDs](https://github.com/handsomefox/tray-battery/blob/main/docs/protocols.md)
- [MIT license](LICENSE)
