# Supported devices and battery readings

Tray Battery reads HID reports, Windows Bluetooth battery properties, and XInput data. Bluetooth scans leave the controller input mode unchanged by default.

| Model | Connection | Battery information |
| --- | --- | --- |
| Sony INZONE H9 II | USB receiver in PC mode | Percentage and charging status |
| Sony DualSense | USB, or Bluetooth in enhanced mode | Estimated percentage and charging status |
| Sony DualSense Edge | USB, or Bluetooth in enhanced mode | Estimated percentage and charging status |
| Sony DualShock 4 | USB, or Bluetooth in enhanced mode | Estimated percentage and charging status |
| Razer Viper V3 Pro | USB receiver or USB cable | Percentage and charging status |
| HyperX Cloud III Wireless | USB receiver | Percentage and cable connection |
| Xbox / XInput | Windows player slots 1 to 4 | Bluetooth percentage when available, otherwise one of four levels |

The INZONE, the Viper, the standard DualSense over USB and Bluetooth, and an Xbox controller over Bluetooth were tested on real devices. Support for the DualSense Edge, the DualShock 4, and the Cloud III was tested only with simulated reports.

## Meter

Each model has one row. The row shows the lowest available reading for that model.

| Segments | Color | Battery percentage | XInput level |
| --- | --- | --- | --- |
| 4 | Green | 66% to 100% | Full |
| 3 | Yellow | 41% to 65% | Medium |
| 2 | Orange | 21% to 40% | Low |
| 1 | Red | 0% to 20% | Empty |

Gray segments are the empty part of the charge. A row with only gray segments has no reading.

A lightning bolt means that the device is charging. Below 100%, a highlight also moves across the filled segments, unless **Animation effects** is off in Windows Settings. A plus sign means that a cable is connected and the device doesn't say whether it charges, as on the Cloud III.

If no model on the icon has a reading, the Tray Battery logo replaces the meter.

## Multiple devices

When two devices share a model, the menu and tooltip add numbers to their names, such as `Sony DualSense (#1)` and `Sony DualSense (#2)`. Xbox numbers match Windows player slots when available. Other numbers follow the current scan order. The numbers can change after you reconnect a device.

Windows can list several interfaces for one device. Tray Battery groups readings by Windows device container and prefers USB within each group. For PlayStation controllers, Tray Battery matches the USB serial report to the Bluetooth address. If Windows supplies neither a shared container nor a matching address, the device can appear twice.

Windows limits the tooltip to 127 characters. If the readings don't fit, Tray Battery leaves out the connection and most power states, and then the time estimates. An ellipsis means the menu has more readings.

## Time estimates

Tray Battery measures how long each percentage point takes, and multiplies that by the points that are left. Draining and charging have separate speeds. An estimate appears after three measured points. The first change only starts the measurement, so that takes four points of use. PlayStation controllers report in steps of ten points, so their estimate appears after the second step.

Newer measurements count more than older ones, so the estimate follows a battery that ages. Charging slows down near 100%, and the estimate doesn't account for that.

These devices have no estimate:

- Controllers that report only a level, such as **Low**.
- Two or more connected devices of the same model. Tray Battery can't tell which reading belongs to which device from one check to the next.
- Devices on a USB cable that don't say that they charge, such as the Cloud III.

## Low battery alerts

An alert appears when a device on battery power reports 20% or less, or the XInput level **Empty**. Each model gets one alert, and then none until you charge the device or its reading is back at 30% or **Medium**. If a device is **Off**, it gets no alert.

## Xbox controllers

Tray Battery checks for connected Xbox Bluetooth Low Energy devices even when XInput reports no active players. If Windows reports a battery percentage for one connected controller, Tray Battery displays that value. Windows can retain a disconnected controller's last reading. Tray Battery ignores those readings.

With multiple active slots, Tray Battery uses XInput for every player. Windows doesn't identify which slot belongs to each Bluetooth device.

[XInput](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_battery_information) reports four battery levels. It supplies no percentage or charging status. The meter skips slots with no usable battery data.

Some Bluetooth drivers report a wired connection or an unknown battery type. Other XInput devices, including virtual controllers, can also appear in the Xbox list.

## PlayStation controllers

DualSense, DualSense Edge, and DualShock 4 controllers report charge in ten-point intervals. For example, `~65%` means 60% to 69%. Basic Bluetooth reports omit battery data. A USB data cable lets Tray Battery read the charge without changing the controller's Bluetooth mode.

**Settings** → **Enhanced DualSense Bluetooth reports** applies to the standard DualSense only. The setting starts off. When enabled, Tray Battery requests enhanced reports from each DualSense in basic Bluetooth mode, unless the model is **Off**. It asks again after a controller reconnects.

Turning the setting off stops future requests. Controllers already in enhanced mode can stay there until they reconnect. Games can also request enhanced reports. Tray Battery reads those reports even when the setting is off.

## Razer Viper V3 Pro

A sleeping mouse can report zero over the receiver. Tray Battery retries the request and hides a wireless zero. A wired zero is valid. A mouse connected by cable can report **Not charging**.

## Status messages

| Message | Meaning |
| --- | --- |
| **Not detected** | Windows listed no matching HID device, or neither Bluetooth nor XInput found an Xbox controller. |
| **Unavailable** | Windows listed a matching device, but Tray Battery received no usable reading. |
| **Basic mode, no battery data** | A PlayStation controller on Bluetooth sends reports without a battery level. |
| **HID scan failed** | Windows couldn't list the HID interfaces. |
| **Wired · No battery data** | XInput reported a wired controller and supplied no usable battery level. |
| **Connection unknown · No battery data** | Tray Battery couldn't determine the connection or battery level from XInput. |

[Return to the setup guide](../README.md)
