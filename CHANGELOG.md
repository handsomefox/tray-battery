# Changelog

## 1.3.0

**Your settings start fresh with this version.** Tray Battery saves them in a new format and doesn't read the old files. It finds your connected devices again by itself. Choose again which ones are on the icon, and turn on **Enhanced DualSense reports** again if you used it.

Tray Battery supports about 150 more models. Nobody has tested them with real hardware yet. [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md) has the full list.

- Headsets: SteelSeries Arctis and Arctis Nova, Corsair Void, HS70, HS80, and Virtuoso, Logitech G PRO X 2, G522, and G325, ASTRO A50 and A20 X, HyperX Cloud II, Cloud III S, Cloud Alpha, Cloud Alpha 2, and Cloud Stinger 3, Razer BlackShark V3 and BlackShark V2 Pro (2020), Sony INZONE Buds, Audeze Maxwell, JBL Quantum, Turtle Beach Stealth 700 Gen 3, and Alienware.
- Mice: SteelSeries Aerox, Prime, and Rival 3, Corsair, HyperX Pulsefire Haste, Glorious, LAMZU, WLMouse, Pulsar, VXE, Kysona, Redragon M916 Pro, Hitscan, and ZOWIE.
- Keyboards: Corsair, such as the K100 Air and the K65 Plus.
- Controllers: 8BitDo Ultimate, Pro 2, Pro 3, and SN30 Pro, and both Steam Controllers.

Estimates are more precise. Tray Battery measures the speed of every tenth of the battery instead of one average. So **Full in** takes into account that charging slows down near 100%, after the app has seen the device charge that far once.

The settings are now in `settings.json` and the estimates in `history.json`, both in `%LOCALAPPDATA%\tray-battery`. You can delete `devices.txt` and `history.txt` there.

## 1.2.1

- With one or two devices on the tray icon, the batteries have a gray outline. It was white and drew attention away from the color of the charge.
- The Logitech PRO X2 SUPERSTRIKE is supported on its receiver. Nobody has tested it with real hardware yet.
- [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md#logitech-mice-and-keyboards) names the best-known Logitech mice and keyboards, such as the G502, the G PRO X SUPERLIGHT, and the MX Master. Version 1.2.0 already had the code for them, but the list didn't mention them.

## 1.2.0

- Tray Battery shows Bluetooth headsets, mice, keyboards, and other devices, if Windows shows their battery level. They appear under the name that they have in Windows.
- Logitech mice and keyboards work on a Lightspeed, Logi Bolt, Unifying, or Nano receiver and on a USB cable. So do the G533, G535, G733, G933, G935, G PRO, and PRO X Wireless headsets.
- 46 more Razer mice and keyboards are supported, and so is a receiver that a Razer mouse and keyboard share.
- ASUS ROG mice and keyboards are supported, and so are the ROG Delta II and ROG Pelta headsets.
- Lemokey keyboards work on the Lemokey Link receiver. 36 other keyboards with a similar receiver are supported too, such as the NuPhy Air75 V2 and the EPOMAKER P75.
- The Sony INZONE H5, the HyperX Cloud Flight 2 and Cloud II Core Wireless, and a DualShock 4 on Sony's USB wireless adapter are supported.
- **Settings** → **Devices** lists your own devices, and links to the list of every supported model.

Nobody has tested the new devices with real hardware yet. [Supported devices](https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md) says which models were tested. [Report a problem](https://github.com/handsomefox/tray-battery/issues) if yours doesn't work.

## 1.1.0

- **Settings** → **Notifications** has a new switch, **Fully charged**. It shows a notification when a charging device reaches 100%. It starts off.
- Choose **10%**, **20%**, or **30%** as the low battery level on the same page. It sets when the low battery notification appears and when the icon turns red.
- A headset or a mouse that is switched off or asleep now reads **Off or asleep**. **Not responding** remains for a device that gives no usable answer.
- A PlayStation controller that disconnected from Bluetooth reads **Not connected**, even while Windows still lists it.
- HyperX Cloud III Wireless headsets with two other receivers, `0C9D` and `0FCC`, are supported. Nobody has tested these with Tray Battery yet. [Report a problem](https://github.com/handsomefox/tray-battery/issues) if yours doesn't work.

## 1.0.1

- A Razer Viper V3 Pro on its cable appears once. Its receiver no longer shows up as a second mouse that is **Not responding**. The mouse also gets its **Full in** estimate back while it charges on the cable.

## 1.0.0

- Click the tray icon to open the new panel. It shows every device with a large battery level, a bar, and the time left. The readings update while it is open, and a device with a low battery is at the top. The panel follows the light and dark mode of the taskbar.
- The settings are in the panel too. Click a device to choose where it appears, or click the gear for everything else. The right-click menu keeps only **Open**, **Settings**, **Check for updates**, and **Exit**.
- **Settings** → **Devices** lists your devices and every other supported model.
- Update checks no longer open dialogs. The **i** button opens a page that shows the result and the download. It also links to the release notes, the source code, and the place to report a problem.
- The icon shows one or two devices as small batteries, filled to the exact charge. Three to five devices appear as bars.
- A device that is switched off or unplugged shows its last reading in gray, even after a restart.
- Click a low battery alert to open the panel.
- On the first launch, a notification says where to find the icon. Click it to start Tray Battery with Windows.
- The time left no longer goes up and down with every reading. It reads **~8h left**, or **Full in 40m** while a device charges.
- Some names are different. **Tooltip only** is now **Show only in the panel**, **Not detected** is **Not connected**, and **Unavailable** is **Not responding**.
- The panel works with the keyboard and with screen readers.

Your settings and the measurements for the time estimates stay as they are.

## 0.8.0

- The menu and the tooltip show how long a battery lasts, such as **est. 8h left**. While a device charges, it is the time until the battery is full. The estimate appears after you use or charge the device for a few percent. To hide it, clear **Settings** → **Battery estimates**.
- Windows shows a notification when a battery drops to 20%. It appears once, until you charge the device. To stop these, clear **Settings** → **Low battery alerts**.

## 0.7.1

- Connect or disconnect a cable or a receiver, and the reading changes within seconds instead of at the next 30-second check.

## 0.7.0

- Connect a device, and it appears in the menu without any setup. Headsets and mice start on the icon, and controllers start in the tooltip. Your existing choices stay as they are.
- Open a device in the menu to choose where it appears. This replaces the **Devices** submenu. Choose **Forget this device** to remove one that you no longer use.
- The menu shows a battery symbol next to each reading, and it follows the Windows light and dark modes. The icon follows the taskbar.
- The icon marks a charging device with a lightning bolt. A plus sign now means only that a cable is connected.
- Messages use the current Windows dialog style, with buttons that say what they do.
- **Start with Windows** is under **Settings**. If Windows starts another copy, or if you turned the app off in the list of startup apps, choosing the setting explains what to do.
- The menu, the icon, and the dialogs are sharp on displays that are scaled above 100%. Earlier versions told Windows that they support this, but Windows didn't read it.

## 0.6.0

- The tooltip skips undetected devices. The menu still lists every model you monitor.
- Xbox Bluetooth readings appear even when XInput reports no active players.
- Tray Battery matches PlayStation controllers across USB and Bluetooth when it can read their addresses. USB takes priority.
- DualSense now shows **Basic mode, no battery data** when Bluetooth reports omit the battery level.
- To request battery data over Bluetooth, enable **Settings** → **Enhanced DualSense Bluetooth reports**. This setting starts off and changes the input format for games. If a game stops recognizing your controller, turn the setting off and reconnect it.

## 0.5.0

- Enable **Sony DualSense Edge** or **Sony DualShock 4** under **Devices** for estimated charge and charging status over USB or extended Bluetooth. Both models start off.
- See the Windows battery percentage for a single supported Xbox controller over Bluetooth. With multiple players, Tray Battery keeps the XInput levels to avoid assigning a percentage to the wrong player.
- Keep up to five models on the icon. Choose **Tooltip only** for any others.
- See **Unavailable** for a device that fails to report even when another device of the same model responds.
- Keep each reading intact when the tooltip runs out of space. Open the menu to see omitted readings.

The PlayStation tests use simulated reports. A hardware check confirmed the Windows battery property on an Xbox Series controller running firmware 5.23.6.0.

## 0.4.1

- Use the same numbered names for multiple devices in the menu and tooltip, such as Sony DualSense (#1) and Xbox (#2). Single devices keep their plain names.
- Show connection details in the status column.

## 0.4.0

- Choose **Icon and tooltip**, **Tooltip only** or **Off** for each model under **Devices**. Existing selections keep their meter rows.
- See separate entries for multiple controllers and other matching devices. The menu shows the connection beside each name and lines up the battery readings.
- Each model on the icon shows its lowest available charge. Tooltip-only devices refresh without adding rows or animating the icon.
- See wired Xbox players even when no battery level is available. DualSense supports USB and extended Bluetooth input reports.

## 0.3.0

- Enable **Xbox / XInput** under **Devices** to see the battery level of each connected player. The meter shows the lowest known wireless level.
- Enable **Sony DualSense** for estimated battery percentages and charging status over USB or extended Bluetooth reports. Basic Bluetooth mode does not include battery data.
- The meter now fits up to five device rows. Both controller options start off, so your current layout stays the same.

Controller support is experimental. It has been tested with simulated reports and in a Windows VM without physical controllers.

## 0.2.0

- Read up to three battery levels in one tray meter. Rows follow menu order. A moving highlight marks confirmed charging. Hover to see exact percentages.
- Choose which devices to monitor under **Devices**. The app remembers your selection.
- Try experimental HyperX Cloud III Wireless battery and cable status monitoring.
- Turn on **Start with Windows** to run at sign-in for your account.
- Choose **Check for updates** to review and install future releases in place.

If you're on 0.1.0, exit and replace the executable manually this time.

## 0.1.0

- Hover over the tray icon to see the battery percentage and charging state of the Sony INZONE H9 II and Razer Viper V3 Pro.
- Check the mouse over its wireless receiver or a USB cable. The app prefers the cable when both are connected.
- Refresh automatically every 30 seconds or choose **Refresh now** from the tray menu.

Extract the Windows x64 ZIP and run `tray-battery.exe`. Look under the arrow beside the clock if Windows hides the icon.
