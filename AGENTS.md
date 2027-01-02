# Tray Battery

## Writing

Use the technical-writing and unslop skills for documentation, commit messages, and release notes. Write for the person who needs to act on the text. Name the exact menu command, device, or file. Keep setup in the README, hardware limits in [the device reference](docs/devices.md), and report details in [the protocol reference](docs/protocols.md). Keep the README contents table in sync with its headings. The release ZIP includes only the executable, README, and license. Use full GitHub URLs for other files in the README. Keep the repository description current when hardware support changes. Distinguish tests on physical hardware from simulated reports.

## Design

Keep this a small native Windows tray app in one crate. Before you add a layer, a type, or a crate, check that it removes more code than it adds. Reuse the shared `app-*` crates, and keep update checks user-initiated. Pin dependencies exactly, and keep the workspace lints, `build.rs`, and the license aligned with the other Rust apps.

- The list of models is meant to grow. Each vendor has a folder. A protocol that many models speak has one file, and its models are lines in a table, such as `razer/mice.rs`. A model with its own protocol has a file with its exact name. [Add a model](docs/development.md#add-a-model) has the steps. Nothing outside `drivers/` may name a model, except the DualSense notice in `app.rs` and the simulated readings in `app/demo.rs`.
- Never change a model's `key`. It is the model's name in the settings file of every user. Devices that say their own name, over Bluetooth or on a Logitech receiver, get their key from `drivers/named.rs`, and the format of that key must not change either.
- Group devices by kind (headset, mouse, keyboard, controller) where the user sees them, and by vendor and protocol in the code.
- [Supported devices](docs/devices.md) says which models were tested. Write **No** there until someone has used the real device with Tray Battery.
- A receiver that several devices share, from Razer, ASUS, Logitech, or Corsair, has a scan of its own, which `on_receivers` in `drivers.rs` calls. So does a mouse that answers on another collection than it takes requests on, such as the ZOWIE DW. It must skip a device that Windows also lists by itself. Logitech serial numbers only match a mouse on its cable to its receiver. Never store or log them.
- Use Rust types to tell apart measured percentages, estimates, coarse levels, connections, and power states. Name report fields, masks, and timeouts. Explain device quirks where they affect the code.
- Only `platform/` and `app/` call Windows. Keep everything else free of it, so that its tests run on Linux.
- Keep HID and XInput work off the thread that owns the window. Never keep `App`'s state borrowed while a menu or a dialog is open, because both run a message loop that can call back into `App`.
- Limit HID requests to matching interfaces. Read the PlayStation address report over USB to match a controller across transports. Never store or log controller addresses. Drivers only read, apart from the opt-in enhanced reports. Never add a request that changes a setting of a device. That includes feature report `06` of the 8BitDo controllers, which changes their reports for every program.
- Keep Bluetooth scans passive by default. Request enhanced reports only from a standard DualSense that is not **Off**, and only after the user opts in on the settings page.
- Remember a device when a scan first finds it. Headsets, mice, and keyboards start on the icon. Controllers and other Bluetooth devices start only in the panel and the tooltip. Off stops polling. The tooltip skips undetected devices, and the panel keeps them with their last reading in gray.
- List each connected unit separately. Append ` (#1)`, ` (#2)` and so on only when a model has several. Use Windows player slots for Xbox when available, and scan order otherwise.
- Some devices suffer from frequent requests. Wrap their protocol in `Rarely` from `drivers/request.rs`, as the BlackShark V3 does. Never send anything to the Pulsar receivers `5402` and `5403`, or anything but the two known requests to a ZOWIE receiver.
- `settings.json` and `history.json` hold types that derive `serde`. A missing field takes its default, and unknown models are skipped. Add fields, and never rename one that was released.
- Estimates come from the rates in `history.json`. Each model has one for every tenth of its battery, for draining and for filling. Measure only steps that the app watched from start to end, so that hours switched off never count. The same file keeps the last reading. Do not store when a device was used. Skip XInput levels and models with several connected units.
- Show one low battery alert per discharge. The `low` list in `settings.json` remembers it, so a restart does not repeat it. The alert for a full battery is off by default, and it needs a model that the app saw charging below 95%. The low battery level sets the alert and the red color together.
- **Off or asleep** means that the receiver itself says so. Without that answer, a silent device is **Not responding**. For a silent Bluetooth device, ask the `BTHENUM\DEV_` node whether it is connected, because its HID nodes can keep an old answer. Never use that to hide a device that answers.
- The meter has one battery or bar per model on the icon, at most five, with the model's lowest reading. Its colors go from green through yellow and orange to red. Animate only confirmed charging below full, and keep the bolt when Windows animations are off. A cable alone does not prove charging.
- A left click opens the panel. Everything that the user can set belongs on a page of it, and the right-click menu holds only commands. The panel takes its measurements and neutral colors from the Windows 11 quick settings. Red means low, green means charging, and switches use the accent color of Windows. Rows keep their order while the panel is open.
- `pages.rs` says what each page contains, `drawing/panel.rs` lists what to draw, and `app/panel.rs` owns the window. Do not make that window layered: Windows then drops its shadow. The panel has one size for all pages, and a page that is too long scrolls. Do not resize the window while it is open, and keep a new one cloaked until `DwmFlush` returns. Windows shows a new or a grown window white until its first paint is on the screen.
- Show results where the user clicked, as the line for updates does. Open a dialog only to ask before something risky or to report an error that has no line of its own. A dialog belongs to the open panel, so never close the panel while it is blocked.
- Use full product names with the maker, such as Razer Viper V3 Pro, in the panel, the menu, the tooltip, and the alerts.
- A click on a notification does not say which one it was on, so never have two with different actions at the same time.
- `app.manifest` asks for version 6 of the common controls, unlike the other apps, because the dialogs need `TaskDialogIndirect`. In `app.rc`, the manifest's type must be the number 24. With the name `RT_MANIFEST`, the build succeeds and Windows ignores the manifest.

## Protocol research

Keep local probes and third-party source checkouts in the ignored `ref/` directory. Clone repositories there instead of fetching individual files with curl or the GitHub API. Treat these references as read-only. Never build or run code from them.

- DualSense and DualSense Edge share a decoder. DualShock 4 uses different power flags. Basic Bluetooth reports omit battery data. A physical DualSense returned report ID `0x01` in a 78-byte Windows buffer. Never decode this as a USB battery report.
- Xbox One and Series controllers expose four levels through XInput. Never convert those levels into percentages. Read connected Bluetooth controllers independently when XInput reports no slots. With one active slot and one connected controller, prefer its Bluetooth percentage. With multiple slots, keep the XInput levels. Paired devices can retain stale percentages when disconnected.
- Version 0.7.0 was checked on the owner's devices: the INZONE and the Viper through their receivers, an Xbox controller over Bluetooth, and a DualSense over USB, in basic Bluetooth mode, and in enhanced mode. Version 1.2.0 was checked with the INZONE, and with the Viper on its receiver and on its cable. Everything else has been tested only with simulated reports, including every device that 1.3.0 added.
- `ref/Wireless-Device-Battery-Monitor` is GPL-3.0, and Tray Battery is MIT. Take facts from it, such as IDs and byte positions, and never code. The same goes for Solaar, OpenRazer, HeadsetControl, ckb-next, OpenLinkHub, and the Linux drivers.
- Windows starts a Bluetooth battery level at zero and keeps the last one after a disconnect. Skip zero, and skip devices that are not connected.

## DualSense compatibility

Battlefield 6 worked with passive scans. The controller began sending enhanced reports during play. The test did not identify which program switched modes. The user also reported success in two games after enabling the experimental command, including Elden Ring Nightreign.

Keep enhanced Bluetooth reports off by default. Explain the compatibility risk before saving the opt-in. Turning the setting off stops further requests. After a fresh scan, advise reconnecting if a monitored DualSense still sends enhanced reports.

## Verification and scope

Use the windows-vm skill for Windows checks. Host hardware access requires specific permission for that task. Never change the host Windows installation. Set `TRAY_BATTERY_DEMO=1` only for synthetic readings in debug builds. For physical checks, use captures supplied by the user or an explicitly authorized test machine. Compare against the known Sony and Razer probe results. Check sleep, charging, unplugging, switching to USB and multiple instances.

Run the [build and test checks](docs/development.md), including `cargo machete`. List Windows tests before running them. In the VM check the build, tests, menu and panel with receivers absent, settings pages, second launch and exit. Check that upgrades preserve device selections.

Keep work scoped to Tray Battery. Leave Dependabot PRs, Save Guard, other apps and the GitHub profile alone unless explicitly requested. Coordinate shared library releases separately.

Update the workspace version and CHANGELOG.md before tagging vX.Y.Z. Keep the release binary name tray-battery.

## CI and releases

`.github/workflows/ci.yml` and `release.yml` only call the shared workflows in [handsomefox/app-workflows](https://github.com/handsomefox/app-workflows), pinned by commit. The checks, the release steps, and the CI tool pins live there, and its `AGENTS.md` covers changing them. Dependabot moves the pin when that repository releases.

CI runs actionlint and `zizmor --persona pedantic` on every push. Run both before you push a workflow change.
