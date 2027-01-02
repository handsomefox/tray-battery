# Tray Battery

[![CI](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/handsomefox/tray-battery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Tray Battery shows the battery levels of your wireless headsets, mice, keyboards, and controllers in one Windows tray icon. Click the icon to see every device and how long its battery lasts.

It reads devices from Razer, Logitech (such as the G502, the G PRO X SUPERLIGHT, and the MX Master), SteelSeries, Corsair, HyperX, ASUS ROG, Sony, and many smaller brands, and controllers from Xbox, PlayStation, 8BitDo, and Valve. It also shows any Bluetooth device whose battery level appears in Windows Settings. [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md) lists the models, and which of them were tested.

![The panel of Tray Battery in light and dark mode. It lists a mouse, two headsets, and two controllers, each with a battery level, a bar, and the time left.](https://raw.githubusercontent.com/handsomefox/tray-battery/main/docs/readings.png)

**[Download Tray Battery for Windows 10 or 11 (x64)](https://github.com/handsomefox/tray-battery/releases/latest)**

## Contents

| Using Tray Battery | Reference |
| --- | --- |
| [Install Tray Battery](#install-tray-battery) | [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md) |
| [Check a battery](#check-a-battery) | [Meter colors and symbols](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#meter) |
| [See when to charge](#see-when-to-charge) | [Time estimates](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#time-estimates) |
| [Choose what appears on the icon](#choose-what-appears-on-the-icon) | [Multiple devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#multiple-devices) |
| [Restore a missing reading](#restore-a-missing-reading) | [Status messages](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#status-messages) |
| [Start Tray Battery when you sign in](#start-tray-battery-when-you-sign-in) | [Release notes](https://github.com/handsomefox/tray-battery/blob/main/CHANGELOG.md) |
| [Install an update](#install-an-update) | [Development](#development) |

## Install Tray Battery

1. Download the Windows x86-64 ZIP from the [latest release](https://github.com/handsomefox/tray-battery/releases/latest). To verify the archive, compare its SHA-256 hash with the entry in `SHA256SUMS`.
2. Extract the ZIP to a folder you can write to.
3. Run `tray-battery.exe`.
4. If the icon is hidden, open the **^** menu beside the clock. Drag the icon onto the taskbar to keep it visible.
5. To start Tray Battery with Windows, click the notification that appears on the first launch.

If Windows reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).

Tray Battery runs without administrator rights or vendor software. It connects to GitHub only when you check for updates.

## Check a battery

Connect a device, and Tray Battery finds it within seconds. Click the tray icon to open the panel, which shows every device. A `~` in front of the charge marks an estimate. A lightning bolt and a green bar mean that the device is charging. A red bar means that the battery is low, which is 20% or less unless you [change it](#see-when-to-charge).

While the panel is open, the readings update every few seconds. To close it, click anywhere else or press Esc.

If a device is switched off or unplugged, the panel shows its last reading in gray.

The icon shows a small battery for each device, or plain bars for three or more. Its color goes from green to red as the battery drains. Hover over the icon to see the readings of all connected devices.

If you connect two controllers of the same model, the panel shows both, each with a number such as `Sony DualSense (#1)`. The icon shows the lower reading. For Xbox controllers, the reading is a [Bluetooth percentage or an XInput level](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#xbox-controllers).

While the panel is closed, Tray Battery checks every 30 seconds, and a second after Windows adds or removes a device. To check sooner, open the panel.

## See when to charge

Use a device for a few percent of its battery, and Tray Battery starts to show the time left, such as **~8h left**. While the device charges, it shows the time until the battery is full, such as **Full in 40m**. The estimate counts hours of use, so the time that a device is switched off doesn't change it. [Some devices have no estimate](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#time-estimates).

To hide the estimates, click the gear in the panel and switch off **Battery estimates**.

When a battery drops to 20%, Windows shows one notification. Click it to open the panel. The next one comes only after you charge the device. To change this, click the gear, then **Notifications**:

- **Low battery** turns this notification on or off.
- **Fully charged** adds a notification when a charging device is full. It starts off.
- **Low battery level** sets the limit to 10%, 20%, or 30%. It applies to the notification and to the red color.

To make the estimates, Tray Battery measures how fast each model drains and charges. It saves those speeds and the last reading in `%LOCALAPPDATA%\tray-battery\history.json`, without the times when you used the device. **Forget this device** deletes them for that model.

## Choose what appears on the icon

Headsets, mice, and keyboards start on the icon. Controllers and other devices, such as phones, start only in the panel. To change that, click the device in the panel and choose one of these settings:

- **Show on the tray icon** adds the device to the icon.
- **Show only in the panel** keeps the reading in the panel, and in the text that appears when you hover over the icon.
- **Off** stops battery checks for the model and removes it from the panel. To turn it on again, click the gear, then **Devices**, and choose the device.

The icon fits five models. If it is full, choose **Show only in the panel** for one of them first.

An unplugged device keeps its place. To remove it, click it and choose **Forget this device**. It comes back when you connect it again.

Tray Battery saves your choices in `%LOCALAPPDATA%\tray-battery\settings.json`.

## Restore a missing reading

First, check the [status message](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#status-messages) under the name of the device in the panel.

- For a headset, check the receiver light. Set the INZONE receiver to PC mode.
- For a sleeping mouse, move the mouse to wake it. For a keyboard, press a key.
- For a keyboard that isn't from ASUS, Corsair, Logitech, or Razer, switch it to the 2.4 GHz mode. Its receiver reports the battery only in that mode.
- For a Bluetooth device, check that **Bluetooth & devices** in Windows Settings shows its battery level.
- For a PlayStation controller with no Bluetooth reading, try a USB data cable.
- If a standard DualSense shows **Basic mode, no battery data**, you can also click the gear and switch on **Enhanced DualSense reports**. Read the warning before you accept it. Some games may stop recognizing the controller. If that happens, turn the setting off and reconnect the controller.
- For an Xbox controller, check that Windows recognizes it as a game controller.

If a headset, a mouse, or a keyboard that is switched on still shows **Off or asleep** or **Not responding**, close its vendor software and try again.

## Start Tray Battery when you sign in

Click the icon, click the gear, and switch on **Start with Windows**. If you move the app, run it from the new folder, switch the setting on again, and confirm with **Start this copy**.

If Tray Battery is turned off in the list of startup apps in Windows Settings, only you can turn it on there. The switch opens that list.

Before you delete the app, switch off **Start with Windows**.

## Install an update

Right-click the icon and choose **Check for updates**. A page opens and shows the result. The **i** button in the panel opens the same page. If there is a new version, click **What's new** to read its release notes, and click **Update to version** to install it. Tray Battery downloads the new version and checks the archive against `SHA256SUMS` and the GitHub asset digest. It then replaces the executable and restarts.

If you use version 0.1.0 or the app folder is read-only, exit Tray Battery. Extract the latest ZIP to a writable folder and run the new copy.

## Development

- [Build and test Tray Battery](https://github.com/handsomefox/tray-battery/blob/main/docs/development.md)
- [Battery protocols and device IDs](https://github.com/handsomefox/tray-battery/blob/main/docs/protocols.md)
- [MIT license](LICENSE)
