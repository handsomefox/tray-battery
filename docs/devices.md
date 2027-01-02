# Supported devices and battery readings

## Supported devices

Tray Battery supports the models in the tables below. It also supports Logitech mice and keyboards, and every Bluetooth device whose battery level Windows shows.

**Yes** under **Tested** means that the model was used with Tray Battery. **No** means that only simulated devices were tested. If you own one of these, [say whether it works](https://github.com/handsomefox/tray-battery/issues).

- [Bluetooth devices](#bluetooth-devices)
- [Logitech mice and keyboards](#logitech-mice-and-keyboards)
- [Headsets](#headsets)
- [Mice](#mice)
- [Keyboards](#keyboards)
- [Controllers](#controllers)

### Bluetooth devices

If **Bluetooth & devices** in Windows Settings shows a battery level for a connected device, Tray Battery shows it too, under the name that the device has in Windows. Windows doesn't say whether the device is charging. Many devices report in steps of 10%.

Headsets, mice, and keyboards start on the icon. Other devices, such as phones, start only in the panel. Nobody has tested this with a real device yet. Xbox controllers [have their own rules](#xbox-controllers).

### Logitech mice and keyboards

Tray Battery reads the wireless mice and keyboards on a Lightspeed, Logi Bolt, Unifying, or Nano receiver, or on a USB cable. It asks the receiver which devices are paired with it, so a model works even if it isn't in this table. These are the best-known ones:

| Kind | Models | Tested |
| --- | --- | --- |
| Gaming mice | G PRO Wireless, G PRO X SUPERLIGHT, G PRO X SUPERLIGHT 2, PRO X2 SUPERSTRIKE, G304, G305, G305 X, G502 LIGHTSPEED, G502 X PLUS, G604, G703, G903 | No |
| Other mice | MX Master, MX Master 2S, 3, 3S, and 4, MX Anywhere 2, 2S, and 3, MX Vertical, MX Ergo, ERGO M575, Lift, Signature M550 and M650, Pebble M350, M720 Triathlon, M705 Marathon, M585, M590, M510, M325, M185 | No |
| Gaming keyboards | G915, G915 TKL, G515 LIGHTSPEED TKL, G613 | No |
| Other keyboards | MX Keys, MX Keys S, MX Keys Mini, MX Mechanical, MX Mechanical Mini, Craft, POP Keys, Alto Keys K98M, K780, K800, K400 Plus, K380, K270 | No |

Some names are shorter in the panel, because the receiver stores its own. For example, the G PRO X SUPERLIGHT appears as **Logitech PRO X**, and the G PRO X SUPERLIGHT 2 as **Logitech PRO X 2**. A device that connects over Bluetooth appears if Windows shows its battery level.

The small receiver `046D:C542`, which comes with some basic mice, has no way to ask for the battery.

Most models report a percentage. Some gaming mice report a voltage, which Tray Battery turns into an estimate. Some older models report only one of four levels.

### Headsets

| Model | Connection | Tested |
| --- | --- | --- |
| Sony INZONE H9 II | USB receiver | Yes |
| Sony INZONE H5 | USB receiver | No |
| Logitech G533 | USB receiver | No |
| Logitech G535 | USB receiver | No |
| Logitech G733 | USB receiver | No |
| Logitech G933 | USB receiver | No |
| Logitech G935 | USB receiver | No |
| Logitech G PRO Headset | USB receiver | No |
| Logitech PRO X Wireless Headset | USB receiver | No |
| ASUS ROG Delta II | USB receiver | No |
| ASUS ROG Pelta | USB receiver or USB cable | No |
| HyperX Cloud III Wireless | USB receiver | No |
| HyperX Cloud II Core Wireless | USB receiver | No |
| HyperX Cloud Flight 2 Wireless | USB receiver | No |

The Cloud III, the Cloud II Core, and the Cloud Flight 2 say that a cable is connected and not whether they charge. The Logitech headsets report a voltage, so their percentage is an estimate.

### Mice

| Model | Connection | Tested |
| --- | --- | --- |
| Razer Viper V3 Pro | USB receiver or USB cable | Yes |
| Razer Lancehead | USB receiver or USB cable | No |
| Razer Lancehead Wireless | USB receiver or USB cable | No |
| Razer Mamba 2012 | USB receiver or USB cable | No |
| Razer Mamba | USB receiver or USB cable | No |
| Razer Mamba Wireless | USB receiver or USB cable | No |
| Razer Ouroboros | USB receiver | No |
| Razer Atheris | USB receiver | No |
| Razer Orochi V2 | USB receiver | No |
| Razer Orochi V2 2026 | USB receiver | No |
| Razer Basilisk X HyperSpeed | USB receiver | No |
| Razer Basilisk Ultimate | USB receiver or USB cable | No |
| Razer Basilisk V3 X HyperSpeed | USB receiver | No |
| Razer Basilisk V3 Pro | USB receiver or USB cable | No |
| Razer Basilisk V3 Pro 35K | USB receiver or USB cable | No |
| Razer Basilisk Mobile | USB receiver or USB cable | No |
| Razer Cobra HyperSpeed | USB receiver or USB cable | No |
| Razer Cobra Pro | USB receiver or USB cable | No |
| Razer DeathAdder V2 X HyperSpeed | USB receiver | No |
| Razer DeathAdder V2 Pro | USB receiver or USB cable | No |
| Razer DeathAdder V3 HyperSpeed | USB receiver or USB cable | No |
| Razer DeathAdder V3 Pro | USB receiver or USB cable | No |
| Razer DeathAdder V4 Pro | USB receiver or USB cable | No |
| Razer Naga Epic | USB receiver | No |
| Razer Naga Epic Chroma | USB receiver or USB cable | No |
| Razer Naga Pro | USB receiver or USB cable | No |
| Razer Naga V2 HyperSpeed | USB receiver | No |
| Razer Naga V2 Pro | USB receiver or USB cable | No |
| Razer Pro Click | USB receiver or USB cable | No |
| Razer Pro Click Mini | USB receiver | No |
| Razer Pro Click V2 | USB receiver or USB cable | No |
| Razer Pro Click V2 Vertical Edition | USB receiver or USB cable | No |
| Razer Viper Ultimate | USB receiver or USB cable | No |
| Razer Viper Mini Signature Edition | USB receiver or USB cable | No |
| Razer Viper V2 Pro | USB receiver or USB cable | No |
| Razer Viper V3 HyperSpeed | USB receiver | No |
| Razer Viper V3 Pro SE | USB receiver or USB cable | No |
| Razer Viper V4 Pro | USB receiver or USB cable | No |
| Razer HyperPolling Wireless Dongle | USB receiver | No |
| ASUS ROG Chakram | USB receiver or USB cable | No |
| ASUS ROG Chakram X | USB receiver or USB cable | No |
| ASUS ROG Gladius II Wireless | USB receiver | No |
| ASUS ROG Gladius III Wireless | USB receiver or USB cable | No |
| ASUS ROG Gladius III Aimpoint | USB receiver or USB cable | No |
| ASUS ROG Gladius III Aimpoint EVA-02 | USB receiver or USB cable | No |
| ASUS ROG Harpe Ace Aim Lab Edition | USB receiver or USB cable | No |
| ASUS ROG Harpe Ace Extreme | USB receiver or USB cable | No |
| ASUS ROG Harpe Ace Mini | USB receiver or USB cable | No |
| ASUS ROG Harpe II Ace | USB receiver or USB cable | No |
| ASUS ROG Keris Wireless | USB receiver or USB cable | No |
| ASUS ROG Keris Wireless EVA Edition | USB receiver or USB cable | No |
| ASUS ROG Keris Wireless Aimpoint | USB receiver or USB cable | No |
| ASUS ROG Keris II Ace | USB receiver or USB cable | No |
| ASUS ROG Keris II Origin | USB receiver or USB cable | No |
| ASUS ROG Keris II Origin KJP | USB receiver or USB cable | No |
| ASUS ROG Pugio II | USB receiver or USB cable | No |
| ASUS ROG Spatha X | USB receiver or USB cable | No |
| ASUS ROG Strix Carry | USB receiver | No |
| ASUS ROG Strix Impact II Wireless | USB receiver or USB cable | No |
| ASUS ROG Strix Impact III Wireless | USB receiver | No |
| ASUS TUF Gaming M4 Wireless | USB receiver | No |
| ASUS TUF Gaming Mini Miku Edition | USB receiver or USB cable | No |
| ASUS TX Gaming Mouse | USB receiver | No |
| ASUS TX Gaming Mouse Mini | USB receiver or USB cable | No |

Logitech mice have [their own table](#logitech-mice-and-keyboards).

The Razer HyperPolling Wireless Dongle has its own entry, because the mouse on it doesn't say which model it is. A Razer mouse and keyboard that share one receiver appear as two devices. So do an ASUS mouse and keyboard that share a ROG Omni Receiver.

The ROG Pugio II, the ROG Strix Carry, and other older ASUS mice report their charge in steps of 25%.

### Keyboards

| Model | Connection | Tested |
| --- | --- | --- |
| Razer BlackWidow V3 Mini HyperSpeed | USB receiver or USB cable | No |
| Razer BlackWidow V3 Pro | USB receiver or USB cable | No |
| Razer BlackWidow V4 Mini HyperSpeed | USB receiver or USB cable | No |
| Razer BlackWidow V4 Tenkeyless HyperSpeed | USB receiver or USB cable | No |
| Razer BlackWidow V4 Low-profile Tenkeyless HyperSpeed | USB receiver or USB cable | No |
| Razer DeathStalker V2 Pro | USB receiver or USB cable | No |
| Razer DeathStalker V2 Pro TKL | USB receiver or USB cable | No |
| Razer Joro | USB cable | No |
| ASUS ROG Azoth | USB receiver or USB cable | No |
| ASUS ROG Azoth 96 HE | USB cable | No |
| ASUS ROG Azoth Extreme | USB receiver or USB cable | No |
| ASUS ROG Azoth Extreme SE | USB receiver or USB cable | No |
| ASUS ROG Azoth X | USB receiver or USB cable | No |
| ASUS ROG Falchion | USB receiver or USB cable | No |
| ASUS ROG Falchion RX | USB receiver | No |
| ASUS ROG Falchion RX Low Profile | USB receiver | No |
| ASUS ROG Strix Scope II 96 | USB receiver or USB cable | No |
| ASUS ROG Strix Scope II 96 RX | USB receiver or USB cable | No |
| ASUS ROG Strix Scope RX TKL | USB receiver | No |
| AJAZZ AK820 MAX or AULA F108 Pro | USB receiver | No |
| AJAZZ AK820 Pro | USB receiver | No |
| AJAZZ AK980 V2 | USB receiver | No |
| Akko Gem 01 VIA | USB receiver | No |
| ATK A87 Pro | USB receiver | No |
| ATK A98 Pro | USB receiver | No |
| ATK YOGO 75 Pro | USB receiver | No |
| CIDOO QK61 | USB receiver | No |
| CIDOO QK75 | USB receiver | No |
| CIDOO QK104 Pro | USB receiver | No |
| EPOMAKER Galaxy100 | USB receiver | No |
| EPOMAKER P75 | USB receiver | No |
| EPOMAKER TIDE 75 | USB receiver | No |
| Evoworks EVO75 | USB receiver | No |
| Evoworks EVO80 | USB receiver | No |
| IQUNIX EV63 | USB receiver | No |
| James Donkey A3 HE | USB receiver | No |
| Lemokey Keyboard | Lemokey Link receiver | No |
| Meletrix Zoom64 | USB receiver | No |
| Meletrix Zoom75 | USB receiver | No |
| MonsGeek M1 V5 VIA | USB receiver | No |
| MonsGeek M2 V5 VIA | USB receiver | No |
| MSI FORGE GK600 TKL WIRELESS | USB receiver | No |
| MSI FORGE TKL W Frieren Edition | USB receiver | No |
| NuPhy Air75 V2 | USB receiver | No |
| NuPhy Air96 V2 | USB receiver | No |
| NuPhy Halo75 V2 | USB receiver | No |
| Qwertykeys QK80 MK2 | USB receiver | No |
| Redragon K742B Arlokks | USB receiver | No |
| REKT Hiro 60 | USB receiver | No |
| Royal Kludge R75 | USB receiver | No |
| Vortex NS75 | USB receiver | No |
| WEIKAV Lucky65 V2 | USB receiver | No |
| WEIKAV Lucky65 V3 | USB receiver | No |
| WEIKAV MAX102 | USB receiver | No |
| WEIKAV NUT65 | USB receiver | No |
| WEIKAV NUT108 | USB receiver | No |

Logitech keyboards have [their own table](#logitech-mice-and-keyboards).

The keyboards that are not from ASUS or Razer report their battery only while they use their USB receiver in the 2.4 GHz mode. Over Bluetooth, they appear if Windows shows their battery level. They don't say whether they charge.

Every Lemokey keyboard comes with the same receiver, the Lemokey Link, so they share one entry. The AJAZZ AK820 MAX and the AULA F108 Pro share one for the same reason.

### Controllers

| Model | Connection | Tested |
| --- | --- | --- |
| Sony DualSense | USB cable, or Bluetooth in enhanced mode | Yes |
| Sony DualSense Edge | USB cable, or Bluetooth in enhanced mode | No |
| Sony DualShock 4 | USB cable, Sony's USB wireless adapter, or Bluetooth in enhanced mode | No |
| Xbox Controller | Windows player slots 1 to 4, or Bluetooth | Yes, over Bluetooth |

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

A lightning bolt means that the device is charging. Below 100%, a highlight also moves across the charge, unless **Animation effects** is off in Windows Settings. A plus sign means that a cable is connected and the device doesn't say whether it charges, as on the HyperX headsets.

If no model on the icon has a reading, the Tray Battery logo replaces the meter.

## Panel

Devices with a low battery come first, and devices without a reading come last. The order stays the same while the panel is open. If the devices don't fit, scroll to see the others.

A device that is switched off or unplugged shows its last reading in gray. Tray Battery saves that reading, so it is still there after a restart.

## Multiple devices

When two devices share a model, the panel and the tooltip add numbers to their names, such as `Sony DualSense (#1)` and `Sony DualSense (#2)`. Xbox numbers match Windows player slots when available. Other numbers follow the current scan order. The numbers can change after you reconnect a device.

Windows can list several interfaces for one device. Tray Battery groups readings by Windows device container and prefers USB within each group. For PlayStation controllers, Tray Battery matches the USB serial report to the Bluetooth address. If Windows supplies neither a shared container nor a matching address, the device can appear twice.

Windows limits the tooltip to 127 characters. If the readings don't fit, the tooltip shows only the charge of each device. An ellipsis means that the panel has more readings.

## Time estimates

Tray Battery measures how long each percentage point takes, and multiplies that by the points that are left. Draining and charging have separate speeds, and so does every tenth of the battery, because many batteries charge slower near 100%. An estimate appears after three measured points. The first change only starts the measurement, so that takes four points of use. PlayStation controllers report in steps of ten points, so their estimate appears after the second step.

While a device stays in use, the time goes down and not up, unless a new estimate is more than a quarter longer. Until Tray Battery has seen a tenth of the battery drain or charge, it uses the average of the others. So the first **Full in** estimate can be too short. Newer measurements count more than older ones, so the estimate follows a battery that ages.

These devices have no estimate:

- Devices that report only a level, such as **Low**.
- Two or more connected devices of the same model. Tray Battery can't tell which reading belongs to which device from one check to the next.
- Devices on a USB cable that don't say that they charge, such as the HyperX headsets.

## Notifications

A low battery notification appears when a device on battery power reports the **Low battery level** or less, or the XInput level **Empty**. Each model gets one notification, and then none until you charge the device or its reading is back at **Medium** or ten points above the limit.

If you switch on **Fully charged**, a notification appears when a device that you plugged in below 95% reaches 100%. Tray Battery has to see the device charge first, so a device that is already full when the app starts gets none. If several devices of one model are connected, the notification waits until all of them are full. Devices that report only a level get none.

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

## Razer mice and keyboards

A sleeping device can report zero over the receiver. Tray Battery retries the request, and if the zero stays, shows **Off or asleep**. Zero over the cable is a valid reading. A device on its cable can report that it isn't charging.

While the mouse is on its cable, the receiver stays plugged in and has no mouse to answer for. Tray Battery shows only the mouse on the cable. If you have two mice of the same model, and one is on its cable while the other sleeps, the sleeping one can be missing until its receiver answers.

## Status messages

| Message | Meaning |
| --- | --- |
| **Not connected** | Windows listed no matching HID device, the Bluetooth device is disconnected, or neither Bluetooth nor XInput found an Xbox controller. |
| **Off or asleep** | The receiver is plugged in and says that it can't reach the headset, the mouse, or the keyboard. |
| **Not responding** | Windows listed a matching device, but Tray Battery received no usable reading. |
| **Basic mode, no battery data** | A PlayStation controller on Bluetooth sends reports without a battery level. |
| **HID scan failed** | Windows couldn't list the HID interfaces. |
| **Wired, no battery data** | XInput reported a wired controller and supplied no usable battery level. |
| **No battery data** | Tray Battery couldn't determine the connection or battery level from XInput. |

If the message ends with **last reading**, the gray charge next to it is from the last time that the device answered.

[Return to the setup guide](../README.md)
