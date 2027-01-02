# Battery protocols

Tray Battery recognizes a device by its vendor and product IDs, which are hexadecimal. The code for each vendor is in a folder under [drivers](../crates/battery-app/src/drivers). [Supported devices](devices.md) says which models were tested.

Several sections below cite [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor), which tests its devices with real hardware. Tray Battery takes only facts from it, such as IDs and byte positions, and shares no code with it.

## Sony

The vendor ID is `054C`.

| Model | Product |
| --- | --- |
| Sony INZONE H9 II | `0FA8` |
| Sony INZONE H5 | `0EBF` |
| Sony INZONE Buds | `0EC2` |
| Sony DualSense | `0CE6` |
| Sony DualSense Edge | `0DF2` |
| Sony DualShock 4 | `05C4`, `09CC` cable, `0BA0` receiver |

The INZONE headsets answer an audio status request with a percentage and a charging flag. The H9 II has to be in PC mode. The request follows [zoneout](https://github.com/marcinjakubowski/zoneout) and was checked with a PowerShell probe on an H9 II. [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor) lists the H5 with the same request. While the headset is off, the receiver sends `FF` as the percentage. [HeadsetControl](https://github.com/Sapd/HeadsetControl) documents this for the battery event, and Tray Battery expects the same in the audio status.

The INZONE Buds take the same packet with the topic `04` in place of the audio status. The reply has a percentage for each bud, and `FF` for a bud in the case. Tray Battery shows the lower one. If both are in the case, nothing answers.

The controllers put their battery in the USB input reports and in the enhanced Bluetooth input reports. SDL documents the fields for [DualShock 4](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps4.c) and [DualSense and Edge](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps5.c). The Linux [hid-playstation driver](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c) also decodes these reports. Sony's USB wireless adapter sends the USB reports of the DualShock 4, with a bit that says whether a controller is connected.

## Xbox

| Model | Product |
| --- | --- |
| Xbox Controller | `0B13`, `0B20`, `0B22` |

These are the Bluetooth Low Energy products of the vendor `045E`. XInput covers the others.

The [Xbox GIP status field](https://github.com/medusalix/xone/blob/3484f603484782dd7551c64e5a33fc602b127051/bus/protocol.c#L20) uses two bits for charge. Some firmware exposes a separate [Bluetooth Battery Service](https://github.com/atar-axis/xpadneo/blob/b4af7636ed62c952e8ac1c7e224cc57709afc01c/docs/TROUBLESHOOTING.md#gamepad-battery-is-missing-in-sysfs). Tray Battery reads the percentage that Windows stores for that service. It never converts a four-level reading into a percentage.

## Bluetooth devices

Windows keeps the battery level of a Bluetooth device as a property of one of its device nodes. Tray Battery reads that property and the connection state, and sends nothing to the device. The Class of Device tells headsets, mice, and keyboards apart. Bluetooth Low Energy has no such class, so there the HID collections decide.

## Logitech

The vendor ID is `046D`. Logitech devices speak HID++, which [Solaar](https://github.com/pwr-Solaar/Solaar) documents. Newer devices have numbered features, and older devices and all receivers have registers.

Mice and keyboards need no product ID. Tray Battery reads the names and serial numbers of the paired devices from the registers of the receiver. It then asks each device for its battery with the feature `1004`, `1000`, or `1001`, or with the registers `0D` and `07`. A receiver answers with an error for a device that is off or asleep. A mouse on its cable has the serial number that its receiver knows, so Tray Battery shows it once. It doesn't store serial numbers. The receiver of the PRO X2 SUPERSTRIKE, `C54F`, has no such registers. It passes requests for the first slot on to its mouse.

Most headsets up to the PRO X Wireless report a voltage with the feature `1F20`. The product IDs and the discharge curves come from [HeadsetControl](https://github.com/Sapd/HeadsetControl) and [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

| Model | Product |
| --- | --- |
| Logitech G533 | `0A66` |
| Logitech G535 | `0AC4` |
| Logitech G733 | `0AB5`, `0AFE` |
| Logitech G933 | `0A5B` |
| Logitech G935 | `0A87` |
| Logitech G PRO Headset | `0AA7`, `0AFB` |
| Logitech PRO X Wireless Headset | `0AAA`, `0ABA` |
| Logitech G PRO X 2 LIGHTSPEED | `0AF7` |
| Logitech G522 LIGHTSPEED | `0B18` |
| Logitech G325 LIGHTSPEED | `0B21` |
| Logitech ASTRO A20 X | `0B35` |
| ASTRO Gaming A50 Gen 4 | `002C`, `002D`, `002A` |
| Logitech ASTRO A50 Gen 5 | `0B1C` |
| Logitech ASTRO A50 X | `0B0B` |

The PRO X 2, the G522, the G325, and the A20 X speak Centurion, a newer protocol with the same idea of features. The receiver has the feature `0003`, a bridge that passes requests on to the headset. Behind it, the feature `0104` has the percentage and the charging state. An early PRO X 2 has no such feature and answers a fixed request instead. The facts come from HeadsetControl, [Solaar](https://github.com/pwr-Solaar/Solaar), and Wireless Device Battery Monitor.

The base station of the ASTRO A50 Gen 4 still has the vendor ID `9886` of ASTRO Gaming. It answers `54` with whether the headset is on or docked, and `7C` with the charge. The A50 Gen 5 and the A50 X answer one request with a percentage and a charging flag.

## Razer

The vendor ID is `1532`.

| Model | Product |
| --- | --- |
| Razer Viper V3 Pro | `00C0` cable, `00C1` receiver |
| Razer Lancehead | `0059` cable, `005A` receiver |
| Razer Lancehead Wireless | `0070` cable, `006F` receiver |
| Razer Mamba 2012 | `0024` cable, `0025` receiver |
| Razer Mamba | `0044` cable, `0045` receiver |
| Razer Mamba Wireless | `0073` cable, `0072` receiver |
| Razer Ouroboros | `0032` |
| Razer Atheris | `0062` |
| Razer Orochi V2 | `0094` |
| Razer Orochi V2 2026 | `00E0` |
| Razer Basilisk X HyperSpeed | `0083` |
| Razer Basilisk Ultimate | `0086` cable, `0088` receiver |
| Razer Basilisk V3 X HyperSpeed | `00B9` |
| Razer Basilisk V3 Pro | `00AA` cable, `00AB` receiver |
| Razer Basilisk V3 Pro 35K | `00CC`, `00D6` cable, `00CD`, `00D7` receiver |
| Razer Basilisk Mobile | `00D3` cable, `00D4` receiver |
| Razer Cobra HyperSpeed | `00DA` cable, `00DB` receiver |
| Razer Cobra Pro | `00AF` cable, `00B0` receiver |
| Razer DeathAdder V2 X HyperSpeed | `009C` |
| Razer DeathAdder V2 Pro | `007C` cable, `007D` receiver |
| Razer DeathAdder V3 HyperSpeed | `00C4` cable, `00C5` receiver |
| Razer DeathAdder V3 Pro | `00B6`, `00C2` cable, `00B7`, `00C3` receiver |
| Razer DeathAdder V4 Pro | `00BE` cable, `00BF` receiver |
| Razer Naga Epic | `001F` |
| Razer Naga Epic Chroma | `003E` cable, `003F` receiver |
| Razer Naga Pro | `008F` cable, `0090` receiver |
| Razer Naga V2 HyperSpeed | `00B4` |
| Razer Naga V2 Pro | `00A7` cable, `00A8` receiver |
| Razer Pro Click | `0080` cable, `0077` receiver |
| Razer Pro Click Mini | `009A` |
| Razer Pro Click V2 | `00D0` cable, `00D1` receiver |
| Razer Pro Click V2 Vertical Edition | `00C7` cable, `00C8` receiver |
| Razer Viper Ultimate | `007A` cable, `007B` receiver |
| Razer Viper Mini Signature Edition | `009E` cable, `009F` receiver |
| Razer Viper V2 Pro | `00A5` cable, `00A6` receiver |
| Razer Viper V3 HyperSpeed | `00B8` |
| Razer Viper V3 Pro SE | `00DE` cable, `00DF` receiver |
| Razer Viper V4 Pro | `00E5` cable, `00E6` receiver |
| Razer HyperPolling Wireless Dongle | `00B3` |
| Razer BlackWidow V3 Mini HyperSpeed | `0258` cable, `0271` receiver |
| Razer BlackWidow V3 Pro | `025A` cable, `025C` receiver |
| Razer BlackWidow V4 Mini HyperSpeed | `02B9` cable, `02BA` receiver |
| Razer BlackWidow V4 Tenkeyless HyperSpeed | `02D7` cable, `02D5` receiver |
| Razer BlackWidow V4 Low-profile Tenkeyless HyperSpeed | `02D4` cable, `02D2` receiver |
| Razer DeathStalker V2 Pro | `0292` cable, `0290` receiver |
| Razer DeathStalker V2 Pro TKL | `0298` cable, `0296` receiver |
| Razer Joro | `02CD` |
| Razer BlackShark V2 Pro (2020) | `0528` |
| Razer BlackShark V3 | `0579`, `0A51` cable, `057A`, `0A58`, `101E` receiver |
| Razer BlackShark V3 Pro | `0576`, `0A4E`, `101C` cable, `0577`, `0A55`, `101B` receiver |
| Razer BlackShark V3 X HyperSpeed | `057C` cable, `057D`, `0A5B`, `1021` receiver |
| Razer Barracuda X (2021) | `0536` |

The devices answer feature reports, with a charge from 0 to 255. The Viper V3 Pro follows [viper-tray](https://github.com/damianyoko/viper-tray) and was checked with a PowerShell probe. The other models follow [OpenRazer](https://github.com/openrazer/openrazer). They differ in their IDs and in the transaction number that a request carries.

If the receiver can't reach the device, it answers with the status `04`, or keeps answering with a charge of zero. A receiver that a mouse and a keyboard share lists the product IDs of both, which the command `BF` of the class `00` returns.

The BlackShark V2 Pro (2020) and the Barracuda X (2021) answer a feature report of 64 bytes on interface 3, with a voltage, a percentage, and a charging state. The BlackShark V2 Pro from 2023 and the Barracuda X from 2022 are not supported, because a request can switch the mode of their receivers.

The BlackShark V3 headsets drop their radio link when a program asks for the battery every few seconds. Tray Battery asks them once in five minutes and shows that answer in between. The facts about these headsets come from Wireless Device Battery Monitor.

## HyperX

The vendor ID is `03F0`.

| Model | Product |
| --- | --- |
| HyperX Cloud III Wireless | `05B7`, `0C9D`, `0FCC` |
| HyperX Cloud II Core Wireless | `069F`, `0995`, `0795` |
| HyperX Cloud Flight 2 Wireless | `0AC1` |
| HyperX Cloud III S Wireless | `06BE`, `02CC` |
| HyperX Cloud II Wireless | `0696`, `018B`, `1718` |
| HyperX Cloud Alpha Wireless | `098D` |
| HyperX Cloud Alpha 2 Wireless | `08BE` |
| HyperX Cloud Stinger 3 Wireless | `03C6` |
| HyperX Pulsefire Haste Wireless | `048E` cable, `028E` receiver |
| HyperX Pulsefire Haste 2 Wireless | `0D97` cable, `0F98` receiver |
| HyperX Pulsefire Haste 2 Mini Wireless | `0DA0` |
| HyperX Pulsefire Haste 2 Core Wireless | `0AB5` |

The receivers take 62-byte reports, or up to 64 bytes on the Cloud II Core, and return a percentage and a cable flag. They answer the connection query with zero if the headset is off. The queries follow the [Linux driver](https://github.com/yaroslavtarasov2019/hx-cloud3-wireless-linux-driver) and [HyperXWM](https://github.com/Medprj/HyperXWM). On the receiver `05B7`, interface 3 takes them. The IDs other than `05B7` come from [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

The other headsets and the Pulsefire mice have requests of their own, which come from Wireless Device Battery Monitor and HeadsetControl. Each one is in a file with the name of its model. The first Cloud II receiver is from Kingston, with the vendor ID `0951`. It takes one request each time a program opens it, so Tray Battery can't ask whether that headset charges.

## ASUS

The vendor ID is `0B05`.

| Model | Product |
| --- | --- |
| ASUS ROG Chakram | `18E3` cable, `18E5` receiver |
| ASUS ROG Chakram X | `1A18` cable, `1A1A` receiver |
| ASUS ROG Gladius II Wireless | `18A0` |
| ASUS ROG Gladius III Wireless | `197D` cable, `197F` receiver |
| ASUS ROG Gladius III Aimpoint | `1A70` cable, `1A72` receiver |
| ASUS ROG Gladius III Aimpoint EVA-02 | `1B0A` cable, `1B0C` receiver |
| ASUS ROG Harpe Ace Aim Lab Edition | `1A92` cable, `1A94` receiver |
| ASUS ROG Harpe Ace Extreme | `1B67` cable, `1B68`, `1B69` receiver |
| ASUS ROG Harpe Ace Mini | `1B63` cable, `1B65` receiver |
| ASUS ROG Harpe II Ace | `1C69` cable, `1AD0` receiver |
| ASUS ROG Keris Wireless | `195E` cable, `1960` receiver |
| ASUS ROG Keris Wireless EVA Edition | `1A57` cable, `1A59` receiver |
| ASUS ROG Keris Wireless Aimpoint | `1A66` cable, `1A68`, `1A6A` receiver |
| ASUS ROG Keris II Ace | `1B16` cable, `1B18`, `1B1A` receiver |
| ASUS ROG Keris II Origin | `1C0C` cable, `1C0E` receiver |
| ASUS ROG Keris II Origin KJP | `1D4C` cable, `1D4E` receiver |
| ASUS ROG Pugio II | `1906` cable, `1908` receiver |
| ASUS ROG Spatha X | `1977` cable, `1979` receiver |
| ASUS ROG Strix Carry | `18B4` |
| ASUS ROG Strix Impact II Wireless | `1947` cable, `1949` receiver |
| ASUS ROG Strix Impact III Wireless | `1AD7` |
| ASUS TUF Gaming M4 Wireless | `19F4` |
| ASUS TUF Gaming Mini Miku Edition | `1C56` cable, `1C57` receiver |
| ASUS TX Gaming Mouse | `1A8D` |
| ASUS TX Gaming Mouse Mini | `1AF3` cable, `1AF5` receiver |
| ASUS ROG Azoth | `1A83` cable, `1A85` receiver |
| ASUS ROG Azoth 96 HE | `1C10` |
| ASUS ROG Azoth Extreme | `1B3F` cable, `1B42` receiver |
| ASUS ROG Azoth Extreme SE | `1CEF` cable, `1CF1` receiver |
| ASUS ROG Azoth X | `1C24` cable, `1C25` receiver |
| ASUS ROG Falchion | `193C` cable, `193E` receiver |
| ASUS ROG Falchion RX | `1B04` |
| ASUS ROG Falchion RX Low Profile | `1B06` |
| ASUS ROG Strix Scope II 96 | `1AAE` cable, `1AB0` receiver |
| ASUS ROG Strix Scope II 96 RX | `1B78` cable, `1B7A` receiver |
| ASUS ROG Strix Scope RX TKL | `1A07` |
| ASUS ROG Delta II | `1AFA`, `1E6B` |
| ASUS ROG Pelta | `1B82` cable, `1B84` receiver |

Mice and keyboards answer the command `12` with their charge and a charging flag. If the receiver can't reach the device, the reply starts with `FF AA`. The byte positions and the IDs come from [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

The ROG Omni Receiver, `1ACE`, takes several devices. It numbers its reports and lists the product IDs of the devices that are paired with it. Each one then answers on the collection for its kind.

## SteelSeries

The vendor ID is `1038`.

| Model | Product |
| --- | --- |
| SteelSeries Arctis 1 Wireless | `12B3`, `12B6`, `12D7` |
| SteelSeries Arctis 7 | `1260`, `12AD` |
| SteelSeries Arctis 7+ | `220E`, `2212`, `2216`, `2236` |
| SteelSeries Arctis 9 | `12C2` |
| SteelSeries Arctis Pro | `1252` |
| SteelSeries Arctis Pro Wireless | `1290` |
| SteelSeries Arctis Nova 3P Wireless | `2269`, `226D` |
| SteelSeries Arctis Nova 5 | `2232`, `2253`, `2255`, `2264` |
| SteelSeries Arctis Nova 7 | `2202`, `2206`, `22A4`, `220A`, `223A`, `227A` |
| SteelSeries Arctis Nova 7 Gen 2 | `22A1`, `227E`, `2258`, `229E`, `22AD`, `22A5`, `22A7`, `22A9`, `22AB` |
| SteelSeries Arctis Nova Pro Wireless | `12E0`, `12E5`, `225D` |
| SteelSeries Aerox 3 Wireless | `183A`, `187A` cable, `1838`, `1878` receiver |
| SteelSeries Aerox 3 Wireless Gen 2 | `1892` cable, `1890` receiver |
| SteelSeries Aerox 5 Wireless | `1854`, `185E` cable, `1852`, `185C`, `1860` receiver |
| SteelSeries Aerox 9 Wireless | `185A` cable, `1858`, `1874` receiver |
| SteelSeries Prime Wireless | `1842` cable, `1840` receiver |
| SteelSeries Prime Mini Wireless | `184A` cable, `1848` receiver |
| SteelSeries Rival 3 Wireless | `1830` |
| SteelSeries Rival 3 Wireless Gen 2 | `1872` |

Each generation of headsets has its own request, and one or two replies hold the whole answer. The Arctis 7+, the Arctis Pro Wireless, and the first Arctis Nova 7 report a level from 0 to 4, and the Arctis Nova Pro Wireless one from 0 to 8. Tray Battery shows these as estimates. The requests and the IDs come from [HeadsetControl](https://github.com/Sapd/HeadsetControl), [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor), and the Linux driver [hid-steelseries-arctis](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-steelseries-arctis.c).

The Aerox and Prime mice answer the command `92`, and their receivers `D2`. The receiver answers only its last request, and the software from SteelSeries sends requests all the time, so Tray Battery repeats the request. The facts come from [rivalcfg](https://github.com/flozz/rivalcfg) and Wireless Device Battery Monitor.

## Corsair

The vendor ID is `1B1C`.

| Model | Product |
| --- | --- |
| Corsair Void RGB Wireless | `0A2B`, `1B23`, `1B25`, `1B27`, `0A0C` |
| Corsair Void Pro | `0A14`, `0A16`, `0A1A` |
| Corsair Void Elite | `0A51`, `0A55`, `0A75` |
| Corsair HS70 | `0A38` |
| Corsair HS70 Pro | `0A4F` |
| Corsair HS80 RGB Wireless | `0A69`, `0A71` |
| Corsair HS80 MAX Wireless | `0A96`, `2A0E`, `2A0B` |
| Corsair HS80 MAX Wireless V2 | `2A1B` |
| Corsair Virtuoso RGB Wireless | `0A41`, `0A43` |
| Corsair Virtuoso RGB Wireless SE | `0A3D`, `0A3F` |
| Corsair Virtuoso RGB Wireless XT | `0A62` |
| Corsair Virtuoso MAX Wireless | `2A00`, `2A01` |
| Corsair Void Wireless V2 | `2A07`, `2A09`, `2A10` |
| Corsair Dark Core RGB Pro | `1B80` |
| Corsair Dark Core RGB Pro SE | `1B7E` |
| Corsair Darkstar Wireless | `1BB2` |
| Corsair Harpoon RGB Wireless | `1B5E` |
| Corsair Harpoon V2 Wireless | `2B2E` |
| Corsair Ironclaw RGB Wireless | `1B4C` |
| Corsair Ironclaw Wireless SE | `2B32` |
| Corsair Katar Pro Wireless | `1B94` |
| Corsair M55 Wireless | `1BFB` |
| Corsair M65 RGB Ultra Wireless | `1BB5`, `1BD6` |
| Corsair M75 Wireless | `1BF1`, `2B08` |
| Corsair M75 Air Wireless | `1BF2` |
| Corsair Nightsabre Wireless | `1BB8` |
| Corsair Nightsword V2 Wireless | `2B1C` |
| Corsair Sabre RGB Pro Wireless | `1B98` |
| Corsair Sabre v3 Pro Wireless | `2B43` |
| Corsair Scimitar Elite Wireless | `1BDB` |
| Corsair Scimitar Elite Wireless SE | `2B22` |
| Corsair K57 RGB Wireless | `1B6E` |
| Corsair K65 Plus Wireless | `2B10`, `2B11`, `2B23` |
| Corsair K70 Core TKL Wireless | `2B02` |
| Corsair K70 Pro Mini Wireless | `1BB6` |
| Corsair K100 Air Wireless | `1BAB` |
| Corsair MAKR 75 | `2B04` |
| Corsair Vanguard 96 Wireless | `2B0F` |
| Corsair Vanguard 99 Air Wireless | `2B21` |

The first Void headsets and the HS70 answer the request `C9 64` with a level and a state. The level reads 54 points too high while the headset charges, so Tray Battery subtracts that and shows an estimate. The facts come from the Linux driver [hid-corsair-void](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-corsair-void.c).

All the others speak Bragi, where every device has numbered properties. Tray Battery reads the product ID (`12`), the devices behind a receiver (`36`), the charge in tenths of a percent (`0F`), and the charging state (`10`). It never writes a property. The facts come from [ckb-next](https://github.com/ckb-next/ckb-next), [OpenLinkHub](https://github.com/jurkovic-nikola/OpenLinkHub), and Wireless Device Battery Monitor.

The table has the product IDs on a cable. A receiver says which devices are on, and each of them reports the ID from this table. Up to seven devices can share a receiver, and the receiver of a headset can also take a mouse. Tray Battery asks these receivers:

- Slipstream: `1B62`, `1B65`, `1B66`, `1B7F`, `1B81`, `1BA6`, `1BDC`, `2B00`, `2B07`, `2B1B`, `2B42`.
- Receivers of headsets: `0A3E`, `0A40`, `0A42`, `0A44`, `0A64`, `0A6B`, `0A73`, `0A97`, `2A02`, `2A03`, `2A05`, `2A08`, `2A0C`, `2A0F`, `2A12`, `2A1A`.

## Audeze

The vendor ID is `3329`.

| Model | Product |
| --- | --- |
| Audeze Maxwell | `4B1A`, `4B1E` cable, `4B19`, `4B18` receiver |
| Audeze Maxwell 2 | `4B29`, `4B28`, `4BA9`, `4BA8` |

The chip from Airoha takes a request as an output report and keeps the answer in the input report `07`. Tray Battery reads only the bytes that the report marks as new, because older answers stay behind them. The facts come from [HeadsetControl](https://github.com/Sapd/HeadsetControl) and Wireless Device Battery Monitor.

## JBL

The vendor ID is `0ECB`.

| Model | Product |
| --- | --- |
| JBL Quantum 350 Wireless | `206B` |
| JBL Quantum 360 Wireless | `2115` |
| JBL Quantum 520 Wireless | `218E` cable, `218D` receiver |
| JBL Quantum 520X Wireless | `21A9` cable, `21A7` receiver |
| JBL Quantum 600 Wireless | `203C` |
| JBL Quantum 610 Wireless | `205C` |
| JBL Quantum 650 Wireless | `2126` cable, `2125` receiver |
| JBL Quantum 650X Wireless | `213D` cable, `213B` receiver |
| JBL Quantum 800 Wireless | `203E` |
| JBL Quantum 810 Wireless | `2069` |
| JBL Quantum 850 Wireless | `219B` cable, `219A` receiver |
| JBL Quantum 910 Wireless | `2088` |
| JBL Quantum 950 Wireless | `2128` cable, `2127` receiver |
| JBL Quantum 950X Wireless | `2140` cable, `213E` receiver |

The older receivers keep the state of the headset in feature reports of one byte: `68` says whether it is on, and `49` is the percentage. The newer ones take a feature report and send an input report with the percentage and a charging flag. They are the models that also work on a cable. The facts come from Wireless Device Battery Monitor.

## Turtle Beach

The vendor ID is `10F5`.

| Model | Product |
| --- | --- |
| Turtle Beach Stealth 700 Gen 3 | `2253` cable, `2251`, `2262`, `2267`, `226B` receiver |

The chip from Airoha answers requests in the web format CoAP. The headset describes its state in a JSON document, and the key `240` is the percentage. The facts come from Wireless Device Battery Monitor.

## Alienware

The vendor ID is `413C`, which belongs to Dell.

| Model | Product |
| --- | --- |
| Alienware AW920H | `A515` |
| Alienware Pro Wireless Headset | `A529` |

The receivers answer the command `C0 0A` with a percentage, a charging flag, and a checksum. The facts come from Wireless Device Battery Monitor.

## Mice with a Compx chip

| Model | Vendor | Product |
| --- | --- | --- |
| Corsair Sabre v2 Pro Wireless | `1B1C` | `2B28`, `2B29`, `2B25` cable, `2B2A`, `2B34`, `2B35` receiver |
| Hitscan Hyperlight | `3770` | `0200` |
| Kysona M600 | `3554` | `F57D` cable, `F57C` receiver |
| Kysona M600 V2 or Redragon G49 | `3554` | `F5D5` |
| Pulsar CrazyLight | `3710` | `3510` cable, `5406` receiver |
| Pulsar X2 V2, X2H, X2A, or Xlite V3 | `3554` | `F507` cable, `F508`, `F509` receiver |
| Redragon M916 Pro | `3554` | `F55E` cable, `F55D` receiver |
| VXE Dragonfly R1 | `3554`, `373B` | `F58C`, `F506`, `1272` cable, `F58A`, `F58E`, `F505` receiver |
| VXE Dragonfly R1 SE+ | `3554`, `373B` | `F58F` cable, `1085` receiver |
| VXE Mad R | `373B` | `103F` cable, `104D` receiver |

Several brands use this chip and its protocol. A request has 17 bytes, and the last one is a checksum. The command `03` says whether the mouse is on, and `04` returns the percentage and a charging flag. The facts come from the Linux driver [hid-pulsar](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-pulsar.c) and from Wireless Device Battery Monitor.

Other products with the vendor ID `3554` take other requests, so add one only when its maker is known to use this protocol. Never send anything to the Pulsar receivers `5402` and `5403` of the X2 V3, because they can get stuck.

## Glorious, LAMZU, and WLMouse

| Model | Vendor | Product |
| --- | --- | --- |
| Glorious Model D Wireless | `258A` | `2012` cable, `2023` receiver |
| Glorious Model D- Wireless | `258A` | `2014` cable, `2025` receiver |
| Glorious Model D 2 PRO | `258A` | `201A` cable, `2034`, `2036` receiver |
| Glorious Model O Wireless | `258A` | `2011` cable, `2022` receiver |
| Glorious Model O- Wireless | `258A` | `2013` cable, `2024` receiver |
| Glorious Model O 2 Wireless | `258A` | `2033` |
| LAMZU Atlantis Mini | `37B0` | `0028`, `003E` cable, `002B`, `002A`, `003F` receiver |
| LAMZU Atlantis OG Champion | `37B0` | `0025` cable, `0027` receiver |
| LAMZU Inca | `37B0` | `0009` cable, `000F`, `0010` receiver |
| LAMZU Maya | `37B0` | `0011`, `003C`, `0050` cable, `0013`, `0015` receiver |
| LAMZU Maya M | `37B0` | `002C`, `0052` |
| LAMZU Maya X | `37B0`, `373E` | `003A`, `0044`, `001C` cable, `003B`, `001D`, `001E` receiver |
| LAMZU Maya X V2 | `37B0`, `373E` | `001F` cable, `0016` receiver |
| LAMZU Mini | `37B0` | `0046` cable, `0054` receiver |
| LAMZU Orcus | `37B0` | `0042`, `0056` |
| LAMZU Paro | `37B0` | `0007` cable, `000D`, `000E` receiver |
| LAMZU Tachi | `37B0` | `0005` cable, `000B`, `000C` receiver |
| LAMZU Tachi Lite | `37B0` | `001C` cable, `001E` receiver |
| LAMZU Thorn | `37B0` | `0017` cable, `0019`, `001B` receiver |
| LAMZU Thorn V2 | `37B0` | `0021`, `0030`, `0040` cable, `0003`, `0023`, `0032` receiver |
| WLMouse Beast G | `36A7` | `A861` cable, `A860` receiver |
| WLMouse Beast MAX | `36A7` | `A881` cable, `A880` receiver |
| WLMouse Beast X 8K | `36A7` | `A884` cable, `A883` receiver |
| WLMouse Beast X Mini | `36A7` | `A886` cable, `A885` receiver |
| WLMouse Beast X Mini Pro | `36A7` | `A869` cable, `A868` receiver |
| WLMouse Beast X Pro | `36A7` | `A871` cable, `A870` receiver |
| WLMouse Beast X V2 | `36A7` | `A856` |
| WLMouse HUAN | `36A7` | `A864` cable, `A863` receiver |
| WLMouse HUAN M | `36A7` | `A859` |
| WLMouse STRIDER | `36A7` | `A873` cable, `A872` receiver |
| WLMouse Sword X 8K | `36A7` | `A879` cable, `A878` receiver |
| WLMouse YING | `36A7` | `A875` cable, `A874` receiver |
| WLMouse (1K receiver) | `36A7` | `A882` |

These mice answer the command `83` in a feature report of 64 bytes, with a percentage and a charging flag. The first byte of the reply says whether the mouse is awake. The facts come from the web drivers of LAMZU and WLMouse, [glorious-indicator](https://github.com/ikajdan/glorious-indicator), and Wireless Device Battery Monitor.

## ZOWIE

The vendor ID is `04A5`, which belongs to BenQ.

| Model | Product |
| --- | --- |
| ZOWIE EC-CW | `8005` cable, `8006` receiver |
| ZOWIE DW | `800A` |
| ZOWIE U2 | `8008` |

The mice report a voltage. The receivers of the DW and the U2 take the request on one collection and answer on another. Never send them another request, because some restart the receiver or make it forget its mouse. The facts come from [zowie-battery](https://github.com/yleshchuk/zowie-battery) and [zowie-battery-tray](https://github.com/IgnacioBarb/zowie-battery-tray).

## 8BitDo

The vendor ID is `2DC8`.

| Model | Product |
| --- | --- |
| 8BitDo Ultimate | `3012`, `3013`, `3109`, `202F`, `202E` |
| 8BitDo Ultimate 2 Wireless | `310B`, `6012` |
| 8BitDo Ultimate 2C Wireless | `310A` |
| 8BitDo Pro 2 | `6003`, `6006` cable, `6006` Bluetooth |
| 8BitDo Pro 3 | `6009` cable, `6009` Bluetooth |
| 8BitDo SN30 Pro | `6001` cable, `6101` Bluetooth |

In the mode for Xbox games, the receivers of the Ultimate controllers have a collection that answers requests for the link and the battery. In the other modes, the battery is in the input reports, which [SDL](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_8bitdo.c) documents.

The Pro 2, the Pro 3, and the SN30 Pro leave the battery out until a program reads their feature report `06`. That changes what the controller sends to every program, so Tray Battery never reads it.

## Valve

The vendor ID is `28DE`.

| Model | Product |
| --- | --- |
| Valve Steam Controller (2015) | `1142` |
| Valve Steam Controller (2026) | `1302` cable, `1304`, `1305` receiver |

The controllers send their battery level every few seconds, and Tray Battery only listens. The layouts come from [SDL](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_steam.c) and the Linux driver [hid-steam](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-steam.c). Over Bluetooth, Windows reads the battery.

## Keyboards with a SONiX receiver

| Model | Vendor | Product |
| --- | --- | --- |
| AJAZZ AK820 MAX or AULA F108 Pro | `05AC` | `024F` |
| AJAZZ AK820 Pro | `0C45` | `FDFD` |
| AJAZZ AK980 V2 | `0C45` | `FEFE` |
| Akko Gem 01 VIA | `342D` | `E4E3` |
| ATK A87 Pro | `373B` | `111F` |
| ATK A98 Pro | `373B` | `1151` |
| ATK YOGO 75 Pro | `373B` | `11FF` |
| CIDOO QK61 | `36B0` | `3035` |
| CIDOO QK75 | `36B0` | `30CC` |
| CIDOO QK104 Pro | `36B0` | `3122` |
| EPOMAKER Galaxy100 | `342D` | `E489` |
| EPOMAKER P75 | `342D` | `E479` |
| EPOMAKER TIDE 75 | `342D` | `E471` |
| Evoworks EVO75 | `36B0` | `30A9` |
| Evoworks EVO80 | `36B0` | `300E` |
| IQUNIX EV63 | `3869` | `63E1`, `7C18` |
| James Donkey A3 HE | `362D` | `150C` |
| Lemokey Keyboard | `362D` | `D030` |
| Meletrix Zoom64 | `6D66` | `8572` |
| Meletrix Zoom75 | `6D66` | `8888`, `CED3` |
| MonsGeek M1 V5 VIA | `342D` | `E4C2`, `E4C5`, `E4D2` |
| MonsGeek M2 V5 VIA | `342D` | `E4D3` |
| MSI FORGE GK600 TKL WIRELESS | `0DB0` | `8A8F` |
| MSI FORGE TKL W Frieren Edition | `0DB0` | `0CA0` |
| NuPhy Air75 V2 | `19F5` | `3245` |
| NuPhy Air96 V2 | `19F5` | `3265` |
| NuPhy Halo75 V2 | `19F5` | `32F5` |
| Qwertykeys QK80 MK2 | `514B` | `4D02` |
| Redragon K742B Arlokks | `342D` | `E4BC` |
| REKT Hiro 60 | `373B` | `1193` |
| Royal Kludge R75 | `342D` | `E485` |
| Vortex NS75 | `FFFE` | `0047` |
| WEIKAV Lucky65 V2 | `342D` | `E407` |
| WEIKAV Lucky65 V3 | `342D` | `E538` |
| WEIKAV MAX102 | `342D` | `E537` |
| WEIKAV NUT65 | `342D` | `E51A` |
| WEIKAV NUT108 | `342D` | `E554` |

The receivers take a 32-byte request that starts with `20 01 00` and ends with the sum of the other bytes. The fourth byte of the reply is the percentage, and zero means that the keyboard isn't on the receiver. The request and the IDs come from [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

Some of these keyboards use the vendor ID of another company, or one that belongs to nobody. That is why the tables name both IDs.
