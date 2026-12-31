# Changelog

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
