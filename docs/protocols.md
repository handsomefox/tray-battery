# Battery protocols

Tray Battery recognizes devices by these vendor and product IDs, which are hexadecimal. The code for each model is in a file under [drivers](../crates/battery-app/src/drivers).

| Model | Vendor | Product | Battery source |
| --- | --- | --- | --- |
| Sony INZONE H9 II | `054C` | `0FA8` | Audio status request in PC mode, with a percentage and a charging flag |
| Sony DualSense | `054C` | `0CE6` | USB input reports and enhanced Bluetooth input reports |
| Sony DualSense Edge | `054C` | `0DF2` | The same reports as the DualSense |
| Sony DualShock 4 | `054C` | `05C4`, `09CC` | USB input reports and enhanced Bluetooth input reports |
| Razer Viper V3 Pro | `1532` | `00C0` cable, `00C1` receiver | Feature reports, with a charge from 0 to 255 |
| HyperX Cloud III Wireless | `03F0` | `05B7`, `0C9D`, `0FCC` | 62-byte reports of the receiver, with a percentage and a cable flag |
| Xbox Controller | `045E` | `0B13`, `0B20`, `0B22` | XInput, and the Windows battery property for these Bluetooth Low Energy products |

## Headsets and mouse

The INZONE and Viper tests include readings from local PowerShell probes. The INZONE audio status request follows [zoneout](https://github.com/marcinjakubowski/zoneout). The Viper feature reports follow [viper-tray](https://github.com/damianyoko/viper-tray) and [OpenRazer](https://github.com/openrazer/openrazer).

The Cloud III queries follow the [Linux driver](https://github.com/yaroslavtarasov2019/hx-cloud3-wireless-linux-driver) and [HyperXWM](https://github.com/Medprj/HyperXWM). On the receiver `05B7`, interface 3 takes them. [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor) lists the receivers `0C9D` and `0FCC`, and its author tested `0C9D`. Nobody has tried either one with Tray Battery.

Each receiver has its own way to say that it can't reach the device:

- The Viper receiver answers with the status `04`, or keeps answering with a charge of zero.
- The Cloud III receiver answers the connection query with zero.
- The INZONE receiver sends `FF` as the percentage. [HeadsetControl](https://github.com/Sapd/HeadsetControl) documents this for the battery event, and Tray Battery expects the same in the audio status.

## Controllers

SDL documents the battery fields for [DualShock 4](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps4.c) and [DualSense and Edge](https://github.com/libsdl-org/SDL/blob/bdebed7eaaecc31638cdb0d27dbd445be01a9a70/src/joystick/hidapi/SDL_hidapi_ps5.c). The Linux [hid-playstation driver](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c) also decodes these reports.

The [Xbox GIP status field](https://github.com/medusalix/xone/blob/3484f603484782dd7551c64e5a33fc602b127051/bus/protocol.c#L20) uses two bits for charge. Some firmware exposes a separate [Bluetooth Battery Service](https://github.com/atar-axis/xpadneo/blob/b4af7636ed62c952e8ac1c7e224cc57709afc01c/docs/TROUBLESHOOTING.md#gamepad-battery-is-missing-in-sysfs). Tray Battery reads the percentage Windows stores for that service. The app never converts a four-level reading into a percentage.
