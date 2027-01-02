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
| Sony INZONE Buds | USB receiver | No |
| Razer BlackShark V2 Pro (2020) | USB receiver | No |
| Razer BlackShark V3 | USB receiver or USB cable | No |
| Razer BlackShark V3 Pro | USB receiver or USB cable | No |
| Razer BlackShark V3 X HyperSpeed | USB receiver or USB cable | No |
| Razer Barracuda X (2021) | USB receiver | No |
| Logitech G533 | USB receiver | No |
| Logitech G535 | USB receiver | No |
| Logitech G733 | USB receiver | No |
| Logitech G933 | USB receiver | No |
| Logitech G935 | USB receiver | No |
| Logitech G PRO Headset | USB receiver | No |
| Logitech PRO X Wireless Headset | USB receiver | No |
| Logitech G PRO X 2 LIGHTSPEED | USB receiver | No |
| Logitech G522 LIGHTSPEED | USB receiver | No |
| Logitech G325 LIGHTSPEED | USB receiver | No |
| Logitech ASTRO A20 X | USB receiver | No |
| ASTRO Gaming A50 Gen 4 | USB receiver | No |
| Logitech ASTRO A50 Gen 5 | USB receiver | No |
| Logitech ASTRO A50 X | USB receiver | No |
| ASUS ROG Delta II | USB receiver | No |
| ASUS ROG Pelta | USB receiver or USB cable | No |
| HyperX Cloud III Wireless | USB receiver | No |
| HyperX Cloud II Core Wireless | USB receiver | No |
| HyperX Cloud Flight 2 Wireless | USB receiver | No |
| HyperX Cloud III S Wireless | USB receiver | No |
| HyperX Cloud II Wireless | USB receiver | No |
| HyperX Cloud Alpha Wireless | USB receiver | No |
| HyperX Cloud Alpha 2 Wireless | USB receiver | No |
| HyperX Cloud Stinger 3 Wireless | USB receiver | No |
| SteelSeries Arctis 1 Wireless | USB receiver | No |
| SteelSeries Arctis 7 | USB receiver | No |
| SteelSeries Arctis 7+ | USB receiver | No |
| SteelSeries Arctis 9 | USB receiver | No |
| SteelSeries Arctis Pro | USB receiver | No |
| SteelSeries Arctis Pro Wireless | USB receiver | No |
| SteelSeries Arctis Nova 3P Wireless | USB receiver | No |
| SteelSeries Arctis Nova 5 | USB receiver | No |
| SteelSeries Arctis Nova 7 | USB receiver | No |
| SteelSeries Arctis Nova 7 Gen 2 | USB receiver | No |
| SteelSeries Arctis Nova Pro Wireless | USB receiver | No |
| Corsair Void RGB Wireless | USB receiver | No |
| Corsair Void Pro | USB receiver | No |
| Corsair Void Elite | USB receiver | No |
| Corsair HS70 | USB receiver | No |
| Corsair HS70 Pro | USB receiver | No |
| Corsair HS80 RGB Wireless | USB receiver or USB cable | No |
| Corsair HS80 MAX Wireless | USB receiver or USB cable | No |
| Corsair HS80 MAX Wireless V2 | USB receiver or USB cable | No |
| Corsair Virtuoso RGB Wireless | USB receiver or USB cable | No |
| Corsair Virtuoso RGB Wireless SE | USB receiver or USB cable | No |
| Corsair Virtuoso RGB Wireless XT | USB receiver or USB cable | No |
| Corsair Virtuoso MAX Wireless | USB receiver or USB cable | No |
| Corsair Void Wireless V2 | USB receiver or USB cable | No |
| Alienware AW920H | USB receiver | No |
| Alienware Pro Wireless Headset | USB receiver | No |
| Audeze Maxwell | USB receiver or USB cable | No |
| Audeze Maxwell 2 | USB receiver | No |
| JBL Quantum 350 Wireless | USB receiver | No |
| JBL Quantum 360 Wireless | USB receiver | No |
| JBL Quantum 520 Wireless | USB receiver or USB cable | No |
| JBL Quantum 520X Wireless | USB receiver or USB cable | No |
| JBL Quantum 600 Wireless | USB receiver | No |
| JBL Quantum 610 Wireless | USB receiver | No |
| JBL Quantum 650 Wireless | USB receiver or USB cable | No |
| JBL Quantum 650X Wireless | USB receiver or USB cable | No |
| JBL Quantum 800 Wireless | USB receiver | No |
| JBL Quantum 810 Wireless | USB receiver | No |
| JBL Quantum 850 Wireless | USB receiver or USB cable | No |
| JBL Quantum 910 Wireless | USB receiver | No |
| JBL Quantum 950 Wireless | USB receiver or USB cable | No |
| JBL Quantum 950X Wireless | USB receiver or USB cable | No |
| Turtle Beach Stealth 700 Gen 3 | USB receiver or USB cable | No |

Not every headset gives the same information:

- The HyperX Cloud III, Cloud II Core, and Cloud Flight 2 say that a cable is connected and not whether they charge.
- These headsets don't say whether they charge: the SteelSeries Arctis 1, 7, Pro, and Pro Wireless, the Sony INZONE Buds, the Turtle Beach Stealth 700 Gen 3, and the JBL models that work only on their receiver.
- The Logitech G533, G535, G733, G933, G935, G PRO, and PRO X Wireless report a voltage, so their percentage is an estimate.
- The SteelSeries Arctis 7+, Arctis Pro Wireless, and the first Arctis Nova 7 report in steps of 25%, and the Arctis Nova Pro Wireless in steps of 12.5%.
- The Sony INZONE Buds show the lower of the two earbuds. Tray Battery doesn't show the case.
- The Razer BlackShark V3, V3 Pro, and V3 X lose their connection if a program asks for the battery too often. Tray Battery asks them once in five minutes.
- While a Corsair Void or HS70 charges, its percentage is an estimate.

The Razer BlackShark V2 Pro from 2023 and the Barracuda X from 2022 aren't supported, because reading their battery can make the headset go silent.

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
| HyperX Pulsefire Haste Wireless | USB receiver or USB cable | No |
| HyperX Pulsefire Haste 2 Wireless | USB receiver or USB cable | No |
| HyperX Pulsefire Haste 2 Mini Wireless | USB receiver | No |
| HyperX Pulsefire Haste 2 Core Wireless | USB receiver | No |
| SteelSeries Aerox 3 Wireless | USB receiver or USB cable | No |
| SteelSeries Aerox 3 Wireless Gen 2 | USB receiver or USB cable | No |
| SteelSeries Aerox 5 Wireless | USB receiver or USB cable | No |
| SteelSeries Aerox 9 Wireless | USB receiver or USB cable | No |
| SteelSeries Prime Wireless | USB receiver or USB cable | No |
| SteelSeries Prime Mini Wireless | USB receiver or USB cable | No |
| SteelSeries Rival 3 Wireless | USB receiver | No |
| SteelSeries Rival 3 Wireless Gen 2 | USB receiver | No |
| Corsair Dark Core RGB Pro | USB receiver or USB cable | No |
| Corsair Dark Core RGB Pro SE | USB receiver or USB cable | No |
| Corsair Darkstar Wireless | USB receiver or USB cable | No |
| Corsair Harpoon RGB Wireless | USB receiver or USB cable | No |
| Corsair Harpoon V2 Wireless | USB receiver or USB cable | No |
| Corsair Ironclaw RGB Wireless | USB receiver or USB cable | No |
| Corsair Ironclaw Wireless SE | USB receiver or USB cable | No |
| Corsair Katar Pro Wireless | USB receiver | No |
| Corsair M55 Wireless | USB receiver or USB cable | No |
| Corsair M65 RGB Ultra Wireless | USB receiver or USB cable | No |
| Corsair M75 Wireless | USB receiver or USB cable | No |
| Corsair M75 Air Wireless | USB receiver or USB cable | No |
| Corsair Nightsabre Wireless | USB receiver or USB cable | No |
| Corsair Nightsword V2 Wireless | USB receiver or USB cable | No |
| Corsair Sabre RGB Pro Wireless | USB receiver or USB cable | No |
| Corsair Sabre v3 Pro Wireless | USB receiver or USB cable | No |
| Corsair Scimitar Elite Wireless | USB receiver or USB cable | No |
| Corsair Scimitar Elite Wireless SE | USB receiver or USB cable | No |
| Corsair Sabre v2 Pro Wireless | USB receiver or USB cable | No |
| Glorious Model D Wireless | USB receiver or USB cable | No |
| Glorious Model D- Wireless | USB receiver or USB cable | No |
| Glorious Model D 2 PRO | USB receiver or USB cable | No |
| Glorious Model O Wireless | USB receiver or USB cable | No |
| Glorious Model O- Wireless | USB receiver or USB cable | No |
| Glorious Model O 2 Wireless | USB receiver | No |
| Hitscan Hyperlight | USB receiver | No |
| Kysona M600 | USB receiver or USB cable | No |
| Kysona M600 V2 or Redragon G49 | USB receiver | No |
| LAMZU Atlantis Mini | USB receiver or USB cable | No |
| LAMZU Atlantis OG Champion | USB receiver or USB cable | No |
| LAMZU Inca | USB receiver or USB cable | No |
| LAMZU Maya | USB receiver or USB cable | No |
| LAMZU Maya M | USB cable | No |
| LAMZU Maya X | USB receiver or USB cable | No |
| LAMZU Maya X V2 | USB receiver or USB cable | No |
| LAMZU Mini | USB receiver or USB cable | No |
| LAMZU Orcus | USB cable | No |
| LAMZU Paro | USB receiver or USB cable | No |
| LAMZU Tachi | USB receiver or USB cable | No |
| LAMZU Tachi Lite | USB receiver or USB cable | No |
| LAMZU Thorn | USB receiver or USB cable | No |
| LAMZU Thorn V2 | USB receiver or USB cable | No |
| Pulsar CrazyLight | USB receiver or USB cable | No |
| Pulsar X2 V2, X2H, X2A, or Xlite V3 | USB receiver or USB cable | No |
| Redragon M916 Pro | USB receiver or USB cable | No |
| VXE Dragonfly R1 | USB receiver or USB cable | No |
| VXE Dragonfly R1 SE+ | USB receiver or USB cable | No |
| VXE Mad R | USB receiver or USB cable | No |
| WLMouse Beast G | USB receiver or USB cable | No |
| WLMouse Beast MAX | USB receiver or USB cable | No |
| WLMouse Beast X 8K | USB receiver or USB cable | No |
| WLMouse Beast X Mini | USB receiver or USB cable | No |
| WLMouse Beast X Mini Pro | USB receiver or USB cable | No |
| WLMouse Beast X Pro | USB receiver or USB cable | No |
| WLMouse Beast X V2 | USB receiver | No |
| WLMouse HUAN | USB receiver or USB cable | No |
| WLMouse HUAN M | USB cable | No |
| WLMouse STRIDER | USB receiver or USB cable | No |
| WLMouse Sword X 8K | USB receiver or USB cable | No |
| WLMouse YING | USB receiver or USB cable | No |
| WLMouse (1K receiver) | USB receiver | No |
| ZOWIE EC-CW | USB receiver or USB cable | No |
| ZOWIE DW | USB receiver | No |
| ZOWIE U2 | USB receiver | No |

Logitech mice have [their own table](#logitech-mice-and-keyboards).

The Razer HyperPolling Wireless Dongle has its own entry, because the mouse on it doesn't say which model it is. A Razer mouse and keyboard that share one receiver appear as two devices. So do an ASUS mouse and keyboard that share a ROG Omni Receiver.

Some mice share a receiver that doesn't say which model it has. That is why there are entries such as **Pulsar CrazyLight** and **WLMouse (1K receiver)**.

Up to seven Corsair devices can share a Slipstream receiver, and the receiver of a Corsair headset can take a mouse too. Each device appears under its own name.

The ROG Pugio II, the ROG Strix Carry, and other older ASUS mice report their charge in steps of 25%. The SteelSeries Aerox 3, 5, and 9 and the Prime mice report in steps of 5%. The ZOWIE mice report a voltage, so their percentage is an estimate.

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
| Corsair K57 RGB Wireless | USB receiver or USB cable | No |
| Corsair K65 Plus Wireless | USB receiver or USB cable | No |
| Corsair K70 Core TKL Wireless | USB receiver or USB cable | No |
| Corsair K70 Pro Mini Wireless | USB receiver or USB cable | No |
| Corsair K100 Air Wireless | USB receiver or USB cable | No |
| Corsair MAKR 75 | USB receiver or USB cable | No |
| Corsair Vanguard 96 Wireless | USB receiver or USB cable | No |
| Corsair Vanguard 99 Air Wireless | USB receiver or USB cable | No |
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

The keyboards that are not from ASUS, Corsair, or Razer report their battery only while they use their USB receiver in the 2.4 GHz mode. Over Bluetooth, they appear if Windows shows their battery level. They don't say whether they charge.

Every Lemokey keyboard comes with the same receiver, the Lemokey Link, so they share one entry. The AJAZZ AK820 MAX and the AULA F108 Pro share one for the same reason.

### Controllers

| Model | Connection | Tested |
| --- | --- | --- |
| Sony DualSense | USB cable, or Bluetooth in enhanced mode | Yes |
| Sony DualSense Edge | USB cable, or Bluetooth in enhanced mode | No |
| Sony DualShock 4 | USB cable, Sony's USB wireless adapter, or Bluetooth in enhanced mode | No |
| Xbox Controller | Windows player slots 1 to 4, or Bluetooth | Yes, over Bluetooth |
| 8BitDo Ultimate | USB receiver | No |
| 8BitDo Ultimate 2 Wireless | USB receiver | No |
| 8BitDo Ultimate 2C Wireless | USB receiver | No |
| 8BitDo Pro 2 | USB cable or Bluetooth | No |
| 8BitDo Pro 3 | USB cable or Bluetooth | No |
| 8BitDo SN30 Pro | USB cable or Bluetooth | No |
| Valve Steam Controller (2015) | USB receiver | No |
| Valve Steam Controller (2026) | USB receiver or USB cable | No |

The Xbox Controller entry covers every controller that Windows lists for XInput. An 8BitDo Ultimate controller in the mode for Xbox games has its own entry, with a percentage. If you also have an Xbox controller, the Xbox entry can show the 8BitDo controller as **Wired, no battery data**. The 8BitDo Pro 2, Pro 3, and SN30 Pro send their battery only after a game or Steam asks for full reports. Until then, they show **Basic mode, no battery data**.

A Steam Controller over Bluetooth appears with [the other Bluetooth devices](#bluetooth-devices).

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
| **Basic mode, no battery data** | A PlayStation controller on Bluetooth, or an 8BitDo controller, sends reports without a battery level. |
| **HID scan failed** | Windows couldn't list the HID interfaces. |
| **Wired, no battery data** | XInput reported a wired controller and supplied no usable battery level. |
| **No battery data** | Tray Battery couldn't determine the connection or battery level from XInput. |

If the message ends with **last reading**, the gray charge next to it is from the last time that the device answered.

[Return to the setup guide](../README.md)
