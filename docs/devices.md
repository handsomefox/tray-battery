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
| Xbox Controller | Windows player slots 1 to 4 | Bluetooth percentage when available, otherwise one of four levels |

The INZONE, the Viper, the standard DualSense over USB and Bluetooth, and an Xbox controller over Bluetooth were tested on real devices. Support for the DualSense Edge, the DualShock 4, and the Cloud III was tested only with simulated reports. If you own one of these, [say whether it works](https://github.com/handsomefox/tray-battery/issues).

## Meter

The icon shows the lowest available reading of each model that you keep on it. One or two models appear as small batteries, and three to five appear as plain bars. The length of the colored part is the charge. An XInput level fills one to four quarters.

| Color | Battery percentage | XInput level |
| --- | --- | --- |
| Green | 66% to 100% | Full |
| Yellow | 41% to 65% | Medium |
| Orange | 21% to 40% | Low |
| Red | 0% to 20% | Empty |

**Settings** → **Notifications** → **Low battery level** moves the limit between orange and red to 10% or 30%.

A faint battery or bar has no reading.

A lightning bolt means that the device is charging. Below 100%, a highlight also moves across the charge, unless **Animation effects** is off in Windows Settings. A plus sign means that a cable is connected and the device doesn't say whether it charges, as on the Cloud III.

If no model on the icon has a reading, the Tray Battery logo replaces the meter.

## Panel

Devices with a low battery come first, and devices without a reading come last. The order stays the same while the panel is open. If the devices don't fit, scroll to see the others.

A device that is switched off or unplugged shows its last reading in gray. Tray Battery saves that reading, so it is still there after a restart.

## Multiple devices

When two devices share a model, the panel and the tooltip add numbers to their names, such as `Sony DualSense (#1)` and `Sony DualSense (#2)`. Xbox numbers match Windows player slots when available. Other numbers follow the current scan order. The numbers can change after you reconnect a device.

Windows can list several interfaces for one device. Tray Battery groups readings by Windows device container and prefers USB within each group. For PlayStation controllers, Tray Battery matches the USB serial report to the Bluetooth address. If Windows supplies neither a shared container nor a matching address, the device can appear twice.

Windows limits the tooltip to 127 characters. If the readings don't fit, the tooltip shows only the charge of each device. An ellipsis means that the panel has more readings.

## Time estimates

Tray Battery measures how long each percentage point takes, and multiplies that by the points that are left. Draining and charging have separate speeds. An estimate appears after three measured points. The first change only starts the measurement, so that takes four points of use. PlayStation controllers report in steps of ten points, so their estimate appears after the second step.

While a device stays in use, the time goes down and not up, unless a new estimate is more than a quarter longer. Newer measurements count more than older ones, so the estimate follows a battery that ages. Charging slows down near 100%, and the estimate doesn't account for that.

These devices have no estimate:

- Controllers that report only a level, such as **Low**.
- Two or more connected devices of the same model. Tray Battery can't tell which reading belongs to which device from one check to the next.
- Devices on a USB cable that don't say that they charge, such as the Cloud III.

## Notifications

A low battery notification appears when a device on battery power reports the **Low battery level** or less, or the XInput level **Empty**. Each model gets one notification, and then none until you charge the device or its reading is back at **Medium** or ten points above the limit.

If you switch on **Fully charged**, a notification appears when a device that you plugged in below 95% reaches 100%. Tray Battery has to see the device charge first, so a device that is already full when the app starts gets none. If several devices of one model are connected, the notification waits until all of them are full. Controllers that report only a level get none.

If a device is **Off**, it gets no notifications.

## Xbox controllers

Tray Battery checks for connected Xbox Bluetooth Low Energy devices even when XInput reports no active players. If Windows reports a battery percentage for one connected controller, Tray Battery displays that value. Windows can retain a disconnected controller's last reading. Tray Battery ignores those readings.

With multiple active slots, Tray Battery uses XInput for every player. Windows doesn't identify which slot belongs to each Bluetooth device.

[XInput](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_battery_information) reports four battery levels. It supplies no percentage or charging status. The meter skips slots with no usable battery data.

Some Bluetooth drivers report a wired connection or an unknown battery type. Other XInput devices, including virtual controllers, can also appear in the Xbox list.

## PlayStation controllers

Windows can keep listing a controller after its Bluetooth connection ends. If the controller is silent and Windows says that it is disconnected, Tray Battery shows **Not connected**.

DualSense, DualSense Edge, and DualShock 4 controllers report charge in ten-point intervals. For example, `~65%` means 60% to 69%. Basic Bluetooth reports omit battery data. A USB data cable lets Tray Battery read the charge without changing the controller's Bluetooth mode.

The setting **Enhanced DualSense reports** applies to the standard DualSense only. It starts off. When enabled, Tray Battery requests enhanced reports from each DualSense in basic Bluetooth mode, unless the model is **Off**. It asks again after a controller reconnects.

Turning the setting off stops future requests. Controllers already in enhanced mode can stay there until they reconnect. Games can also request enhanced reports. Tray Battery reads those reports even when the setting is off.

## Razer Viper V3 Pro

A sleeping mouse can report zero over the receiver. Tray Battery retries the request, and if the zero stays, shows **Off or asleep**. A wired zero is valid. A mouse connected by cable can report that it isn't charging.

While the mouse is on its cable, the receiver stays plugged in and has no mouse to answer for. Tray Battery shows only the mouse on the cable. If you have two of these mice, and one is on its cable while the other sleeps, the sleeping one can be missing until its receiver answers.

## Status messages

| Message | Meaning |
| --- | --- |
| **Not connected** | Windows listed no matching HID device, or neither Bluetooth nor XInput found an Xbox controller. |
| **Off or asleep** | The receiver is plugged in and says that it can't reach the headset or the mouse. |
| **Not responding** | Windows listed a matching device, but Tray Battery received no usable reading. |
| **Basic mode, no battery data** | A PlayStation controller on Bluetooth sends reports without a battery level. |
| **HID scan failed** | Windows couldn't list the HID interfaces. |
| **Wired, no battery data** | XInput reported a wired controller and supplied no usable battery level. |
| **No battery data** | Tray Battery couldn't determine the connection or battery level from XInput. |

If the message ends with **last reading**, the gray charge next to it is from the last time that the device answered.

[Return to the setup guide](../README.md)
