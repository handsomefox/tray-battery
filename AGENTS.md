# Tray Battery

Keep the native Windows tray app small. Use the shared app-instance guard. Pin dependencies exactly and keep the workspace lints, resource build script and license aligned with the other Rust apps.

The battery-app crate keeps one module per model under drivers/, registered in drivers/mod.rs, HID access in hid.rs, scan coordination in monitor.rs and notification area behavior in tray.rs. Keep HID and XInput work off the message thread. Only send status requests to matching interfaces. Preserve the report ID, lengths, timeouts, retry behavior and wired preference. Keep the meter rows and the device menu in the same order. TRAY_BATTERY_DEMO=1 shows synthetic readings in debug builds only. Local PowerShell probes in ref/ stay out of Git.

Run the checks in README.md and cargo machete. Check the Windows build and tests in the Windows VM, including the menu with receivers absent, refresh, second launch and exit. List Windows tests before running them. For hardware changes compare with the probes on an explicitly authorized machine with the devices attached. Check sleeping, charging, unplugging and switching the mouse to USB.

Update the workspace version and CHANGELOG.md before tagging vX.Y.Z. Keep the release binary name tray-battery.

## CI and releases

`.github/workflows/ci.yml` and `release.yml` only call the shared workflows in [handsomefox/app-workflows](https://github.com/handsomefox/app-workflows), pinned by commit. The checks, the release steps, and the CI tool pins live there, and its `AGENTS.md` covers changing them. Dependabot moves the pin when that repository releases.

CI runs actionlint and `zizmor --persona pedantic` on every push. Run both before you push a workflow change.
