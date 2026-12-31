# Tray Battery

## Writing

Use the technical-writing and unslop skills for documentation, commit messages, and release notes. Write for the person who needs to act on the text. Name the exact menu command, device, or file. Keep setup in the README, hardware limits in [the device reference](docs/devices.md), and report details in [the protocol reference](docs/protocols.md). Keep the README contents table in sync with its headings. The release ZIP includes only the executable, README, and license. Use full GitHub URLs for other files in the README. Keep the repository description current when hardware support changes. Distinguish tests on physical hardware from simulated reports.

## Design

Keep this a lightweight native Windows tray app. Reuse the shared app-instance, app-autostart and app-update crates. Keep update checks user-initiated. Pin dependencies exactly and keep the workspace lints, resource build script and license aligned with the other Rust apps.

- Register each model in `drivers/mod.rs`. Keep its settings key stable. Keep protocol details with the driver, Windows HID access in `hid.rs`, scans in `monitor.rs`, labels in `presentation.rs`, and notification area behavior in `tray.rs` and `tray/`. Share decoders across models that use the same protocol.
- Use Rust types to distinguish measured percentages, estimates, coarse levels, connection and power state. Name report fields, masks, units and timeouts. Explain device quirks where they affect the code.
- Keep HID and XInput work off the message thread. Limit HID requests to matching interfaces. Read PlayStation serial reports over USB to match the controller across transports. Never store or log controller addresses. Preserve report IDs, lengths, timeouts, retries and wired preference. Keep Bluetooth scans passive by default. Only request enhanced reports for a monitored standard DualSense after the user opts in under Settings. HyperX support is limited to battery monitoring.
- Preserve the per-model choices **Icon and tooltip**, **Tooltip only** and **Off**. Off skips polling. Omit undetected devices from the tooltip and keep them in the menu. Users can keep just the headset and mouse on the icon and see controllers on hover.
- List each connected unit separately. Append ` (#1)`, ` (#2)` and so on only when a model has multiple instances. Use Windows player slots for Xbox when available. Otherwise use scan order. Group duplicate interfaces by device container.
- Keep one segmented meter row per selected model in menu order. Limit the meter to five rows. Keep **Tooltip only** available when the meter is full. Show its lowest available reading. Use green at full charge, then yellow, orange and red as charge falls. Keep the static charging marker when animations are disabled. Animate only confirmed charging below full. A cable alone does not prove charging.

## Protocol research

Keep local probes and third-party source checkouts in the ignored `ref/` directory. Clone repositories there instead of fetching individual files with curl or the GitHub API. Treat these references as read-only. Never build or run code from them.

- DualSense and DualSense Edge share a decoder. DualShock 4 uses different power flags. Basic Bluetooth reports omit battery data. A physical DualSense returned report ID `0x01` in a 78-byte Windows buffer. Never decode this as a USB battery report.
- Xbox One and Series controllers expose four levels through XInput. Never convert those levels into percentages. Read connected Bluetooth controllers independently when XInput reports no slots. With one active slot and one connected controller, prefer its Bluetooth percentage. With multiple slots, keep the XInput levels. Paired devices can retain stale percentages when disconnected.
- A read-only check on a Series controller with firmware 5.23.6.0 confirmed the HID service parent chain and Windows battery property. This check did not run the app on the host.

## DualSense compatibility

Battlefield 6 worked with passive scans. The controller began sending enhanced reports during play. The test did not identify which program switched modes. The user also reported success in two games after enabling the experimental command, including Elden Ring Nightreign.

Keep enhanced Bluetooth reports off by default. Explain the compatibility risk before saving the opt-in. Turning the setting off stops further requests. After a fresh scan, advise reconnecting if a monitored DualSense still sends enhanced reports.

## Verification and scope

Use the windows-vm skill for Windows checks. Host hardware access requires specific permission for that task. Never change the host Windows installation. Set `TRAY_BATTERY_DEMO=1` only for synthetic readings in debug builds. For physical checks, use captures supplied by the user or an explicitly authorized test machine. Compare against the known Sony and Razer probe results. Check sleep, charging, unplugging, switching to USB and multiple instances.

Run the [build and test checks](docs/development.md), including `cargo machete`. List Windows tests before running them. In the VM check the build, tests, menu with receivers absent, refresh, second launch and exit. Check that upgrades preserve device selections.

Keep work scoped to Tray Battery. Leave Dependabot PRs, Save Guard, other apps and the GitHub profile alone unless explicitly requested. Coordinate shared library releases separately.

Update the workspace version and CHANGELOG.md before tagging vX.Y.Z. Keep the release binary name tray-battery.

## CI and releases

`.github/workflows/ci.yml` and `release.yml` only call the shared workflows in [handsomefox/app-workflows](https://github.com/handsomefox/app-workflows), pinned by commit. The checks, the release steps, and the CI tool pins live there, and its `AGENTS.md` covers changing them. Dependabot moves the pin when that repository releases.

CI runs actionlint and `zizmor --persona pedantic` on every push. Run both before you push a workflow change.
