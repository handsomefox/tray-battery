# Battery protocols

The HID drivers match the following vendor and product IDs. All IDs are hexadecimal.

| Model | Vendor | Product | Report |
| --- | --- | --- | --- |
| Sony INZONE H9 II | `054C` | `0FA8` | PC mode receiver, percentage and charging flag |
| Razer Viper V3 Pro | `1532` | `00C1` wireless, `00C0` USB | Raw charge from 0 to 255, rounded to the nearest percent |
| HyperX Cloud III Wireless | `03F0` | `05B7` | Receiver interface 3, percentage and cable flag |
| Sony DualSense | `054C` | `0CE6` | USB or extended Bluetooth input |
| Sony DualSense Edge | `054C` | `0DF2` | Same battery field as DualSense |
| Sony DualShock 4 | `054C` | `05C4`, `09CC` | USB or extended Bluetooth input |
| Xbox Bluetooth Low Energy | `045E` | `0B13`, `0B20`, `0B22` | Windows battery property on the connected Bluetooth device |

## Headsets and mouse

The INZONE and Viper tests include readings from local PowerShell probes. The INZONE audio status request follows [zoneout](https://github.com/marcinjakubowski/zoneout). The Viper feature reports follow [viper-tray](https://github.com/damianyoko/viper-tray) and [OpenRazer](https://github.com/openrazer/openrazer).

The Cloud III queries follow the [Linux driver](https://github.com/yaroslavtarasov2019/hx-cloud3-wireless-linux-driver) and [HyperXWM](https://github.com/Medprj/HyperXWM).

## Controllers

SDL documents the battery fields for [DualShock 4](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps4.c) and [DualSense and Edge](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps5.c). The Linux [hid-playstation driver](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c) also decodes these reports.

The [Xbox GIP status field](https://github.com/medusalix/xone/blob/3484f603484782dd7551c64e5a33fc602b127051/bus/protocol.c#L20) uses two bits for charge. Some firmware exposes a separate [Bluetooth Battery Service](https://github.com/atar-axis/xpadneo/blob/b4af7636ed62c952e8ac1c7e224cc57709afc01c/docs/TROUBLESHOOTING.md#gamepad-battery-is-missing-in-sysfs). Tray Battery reads the percentage Windows stores for that service. The app never converts a four-level reading into a percentage.
