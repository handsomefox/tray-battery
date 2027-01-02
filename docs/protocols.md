# Battery protocols

Tray Battery recognizes a device by its vendor and product IDs, which are hexadecimal. The code for each vendor is in a folder under [drivers](../crates/battery-app/src/drivers). [Supported devices](devices.md) says which models were tested.

Several sections below cite [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor), which tests its devices with real hardware. Tray Battery takes only facts from it, such as IDs and byte positions, and shares no code with it.

## Sony

The vendor ID is `054C`.

| Model | Product |
| --- | --- |
| Sony INZONE H9 II | `0FA8` |
| Sony INZONE H5 | `0EBF` |
| Sony DualSense | `0CE6` |
| Sony DualSense Edge | `0DF2` |
| Sony DualShock 4 | `05C4`, `09CC` cable, `0BA0` receiver |

The INZONE headsets answer an audio status request with a percentage and a charging flag. The H9 II has to be in PC mode. The request follows [zoneout](https://github.com/marcinjakubowski/zoneout) and was checked with a PowerShell probe on an H9 II. [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor) lists the H5 with the same request. While the headset is off, the receiver sends `FF` as the percentage. [HeadsetControl](https://github.com/Sapd/HeadsetControl) documents this for the battery event, and Tray Battery expects the same in the audio status.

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

Headsets report a voltage with the feature `1F20`. The product IDs and the discharge curves come from [HeadsetControl](https://github.com/Sapd/HeadsetControl) and [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

| Model | Product |
| --- | --- |
| Logitech G533 | `0A66` |
| Logitech G535 | `0AC4` |
| Logitech G733 | `0AB5`, `0AFE` |
| Logitech G933 | `0A5B` |
| Logitech G935 | `0A87` |
| Logitech G PRO Headset | `0AA7`, `0AFB` |
| Logitech PRO X Wireless Headset | `0AAA`, `0ABA` |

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

The devices answer feature reports, with a charge from 0 to 255. The Viper V3 Pro follows [viper-tray](https://github.com/damianyoko/viper-tray) and was checked with a PowerShell probe. The other models follow [OpenRazer](https://github.com/openrazer/openrazer). They differ in their IDs and in the transaction number that a request carries.

If the receiver can't reach the device, it answers with the status `04`, or keeps answering with a charge of zero. A receiver that a mouse and a keyboard share lists the product IDs of both, which the command `BF` of the class `00` returns.

## HyperX

The vendor ID is `03F0`.

| Model | Product |
| --- | --- |
| HyperX Cloud III Wireless | `05B7`, `0C9D`, `0FCC` |
| HyperX Cloud II Core Wireless | `069F`, `0995`, `0795` |
| HyperX Cloud Flight 2 Wireless | `0AC1` |

The receivers take 62-byte reports, or up to 64 bytes on the Cloud II Core, and return a percentage and a cable flag. They answer the connection query with zero if the headset is off. The queries follow the [Linux driver](https://github.com/yaroslavtarasov2019/hx-cloud3-wireless-linux-driver) and [HyperXWM](https://github.com/Medprj/HyperXWM). On the receiver `05B7`, interface 3 takes them. The IDs other than `05B7` come from [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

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
