//! Finds the units of one model among the HID interfaces that Windows lists.

use std::sync::atomic::AtomicBool;

use crate::drivers::Driver;
use crate::hid::{Address, ContainerId, Interface};
use crate::reading::{Connection, Status, Unit};

/// How to tell that two interfaces belong to the same device. One device can
/// have several collections, and be connected in two ways at once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Identity {
    /// Windows uses a separate container for each connection of a controller.
    Container(ContainerId),
    /// The same for both connections of a controller.
    Address(Address),
}

/// Reads every connected unit that `driver` recognizes. See [`Driver::read`]
/// for `enhanced_reports`.
pub(crate) fn scan(
    driver: &dyn Driver,
    interfaces: &[impl Interface],
    enhanced_reports: &AtomicBool,
) -> Vec<Unit> {
    let mut found = Found::default();
    let mut unsupported = None;
    for hardware in driver.hardware() {
        let connection = hardware.connection;
        for interface in interfaces
            .iter()
            .filter(|interface| hardware.matches(interface.ids()))
        {
            let container = interface.container().map(Identity::Container);
            let Ok(mut handle) = interface.open(driver.access()) else {
                found.add(container, connection, || Status::Unavailable);
                continue;
            };
            if !driver.supports(handle.capabilities()) {
                unsupported.get_or_insert(connection);
                continue;
            }
            // Asking a controller for its address over Bluetooth can change how
            // it sends input. Windows already knows the address there.
            let address = if connection == Connection::Bluetooth {
                interface.bluetooth_address()
            } else {
                driver.usb_address(&mut *handle)
            };
            let identity = address.map(Identity::Address).or(container);
            found.add(identity, connection, || {
                driver.read(connection, &mut *handle, enhanced_reports)
            });
        }
    }
    // The device is connected, but not in a mode that reports its battery. That
    // is worth more to the user than "Not connected".
    if let Some(connection) = unsupported.filter(|_| found.units.is_empty()) {
        found.add(None, connection, || Status::Unavailable);
    }
    let mut units = found.units.into_iter().map(|(_, unit)| unit).collect();
    remove_idle_receivers(&mut units);
    units
}

/// A device on its cable stops answering through its receiver, which stays
/// listed. Windows gives the two separate containers, so nothing says that they
/// belong together. Removes one silent receiver for each device on a cable. Any
/// other receiver belongs to another device.
fn remove_idle_receivers(units: &mut Vec<Unit>) {
    let mut cables = units
        .iter()
        .filter(|unit| unit.connection == Connection::Usb)
        .count();
    units.retain(|unit| {
        let idle = cables > 0
            && unit.connection == Connection::Wireless
            && unit.status == Status::Unavailable;
        cables -= usize::from(idle);
        !idle
    });
}

#[derive(Default)]
struct Found {
    units: Vec<(Option<Identity>, Unit)>,
}

impl Found {
    /// Records a unit, or a second way to reach one that is already there. Then
    /// `read` runs only if the first way gave no battery level. An interface
    /// without an identity counts as a unit of its own.
    fn add(
        &mut self,
        identity: Option<Identity>,
        connection: Connection,
        read: impl FnOnce() -> Status,
    ) {
        let known = self
            .units
            .iter_mut()
            .find(|(known, _)| identity.is_some() && *known == identity);
        if let Some((_, unit)) = known {
            if unit.status.battery().is_none() {
                let status = read();
                if status != Status::Unavailable {
                    unit.connection = connection;
                    unit.status = status;
                }
            }
            return;
        }
        let unit = Unit {
            player: None,
            connection,
            status: read(),
        };
        self.units.push((identity, unit));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::{Source, by_key};
    use crate::hid::fake::Fake;
    use crate::hid::{Capabilities, Usage};

    const USB: &str = "hid#vid_054c&pid_0ce6&mi_03";
    const BLUETOOTH: &str = "hid#{00001124}_vid&0002054c_pid&0ce6";
    const VIPER_CABLE: &str = "hid#vid_1532&pid_00c0&mi_00";
    const VIPER_RECEIVER: &str = "hid#vid_1532&pid_00c1&mi_00";

    const GAMEPAD: Capabilities = Capabilities {
        usage: Usage::GAMEPAD,
        input_size: 78,
        output_size: 0,
        feature_size: 64,
    };
    const MOUSE: Capabilities = Capabilities {
        usage: Usage::MOUSE,
        input_size: 0,
        output_size: 0,
        feature_size: 91,
    };

    const DUALSENSE: &str = "dualsense";
    const VIPER: &str = "viper-v3-pro";

    fn run(key: &str, interfaces: &[Fake]) -> Vec<String> {
        let Some(Source::Hid(driver)) = by_key(key).map(|device| device.source) else {
            panic!("{key} has no HID driver");
        };
        scan(driver, interfaces, &AtomicBool::new(false))
            .iter()
            .map(|unit| match unit.status {
                Status::Battery(battery) => format!("{} {battery}", unit.connection),
                status => format!("{} {status:?}", unit.connection),
            })
            .collect()
    }

    /// A `DualSense` on a cable, which reports 100% and its address.
    fn wired(address: u8) -> Fake {
        let mut report = vec![0; 64];
        report[0] = 1;
        report[53] = 0x2a;
        Fake::new(USB, GAMEPAD)
            .sending([report])
            .responding(move |report, _| {
                report[1..7].fill(address);
                Ok(())
            })
    }

    /// A `DualSense` on Bluetooth, in basic mode.
    fn bluetooth(address: u8) -> Fake {
        let mut report = vec![0; 78];
        report[0] = 1;
        Fake::new(BLUETOOTH, GAMEPAD)
            .with_address(address)
            .sending([report])
    }

    fn mouse(path: &str, charge: u8) -> Fake {
        Fake::new(path, MOUSE).responding(move |report, _| {
            report[1] = 2;
            report[10] = if report[8] == 0x80 { charge } else { 0 };
            Ok(())
        })
    }

    #[test]
    fn a_controller_on_cable_and_bluetooth_is_one_unit() {
        let interfaces = [bluetooth(1), bluetooth(2), wired(1)];
        assert_eq!(
            run(DUALSENSE, &interfaces),
            ["USB 100% · Full", "Bluetooth BasicReports"]
        );
        // The cable gave a level, so nothing was read over Bluetooth.
        assert_eq!(interfaces[0].state.borrow().input.len(), 1);
    }

    #[test]
    fn no_request_goes_to_a_controller_over_bluetooth() {
        let interfaces = [bluetooth(1)];
        run(DUALSENSE, &interfaces);
        assert_eq!(interfaces[0].state.borrow().feature_requests, 0);
    }

    #[test]
    fn controllers_without_an_address_stay_apart() {
        let unknown = || Fake::new(BLUETOOTH, GAMEPAD);
        assert_eq!(
            run(DUALSENSE, &[unknown(), unknown()]),
            ["Bluetooth Unavailable", "Bluetooth Unavailable"]
        );
    }

    #[test]
    fn the_cable_wins_and_the_receiver_fills_in() {
        let receiver = || mouse(VIPER_RECEIVER, 255).in_container(1);
        assert_eq!(
            run(
                VIPER,
                &[receiver(), mouse(VIPER_CABLE, 128).in_container(1)]
            ),
            ["USB 50% · Not charging"]
        );
        let broken_cable = Fake::new(VIPER_CABLE, MOUSE).in_container(1);
        assert_eq!(
            run(VIPER, &[receiver(), broken_cable]),
            ["Wireless 100% · Not charging"]
        );
    }

    #[test]
    fn a_silent_receiver_belongs_to_the_mouse_on_the_cable() {
        let cable = || mouse(VIPER_CABLE, 255).in_container(1);
        let silent = |container| mouse(VIPER_RECEIVER, 0).in_container(container);
        assert_eq!(
            run(VIPER, &[silent(2), cable()]),
            ["USB 100% · Not charging"]
        );
        // The second receiver has a mouse of its own.
        assert_eq!(
            run(VIPER, &[silent(2), cable(), silent(3)]),
            ["USB 100% · Not charging", "Wireless Unavailable"]
        );
        let other = mouse(VIPER_RECEIVER, 128).in_container(2);
        assert_eq!(
            run(VIPER, &[other, cable()]),
            ["USB 100% · Not charging", "Wireless 50% · Not charging"]
        );
    }

    #[test]
    fn a_failed_unit_stays_next_to_a_working_one() {
        let refused = Fake::new(VIPER_RECEIVER, MOUSE)
            .in_container(1)
            .refusing_to_open();
        let working = mouse(VIPER_RECEIVER, 255).in_container(2);
        assert_eq!(
            run(VIPER, &[refused, working]),
            ["Wireless Unavailable", "Wireless 100% · Not charging"]
        );
    }

    #[test]
    fn other_collections_count_only_when_nothing_else_is_there() {
        let keyboard = || Fake::new(VIPER_RECEIVER, Capabilities::default());
        assert_eq!(
            run(VIPER, &[keyboard(), keyboard()]),
            ["Wireless Unavailable"]
        );
        assert_eq!(
            run(VIPER, &[keyboard(), mouse(VIPER_RECEIVER, 255)]),
            ["Wireless 100% · Not charging"]
        );
        assert_eq!(run(VIPER, &[wired(1)]), [""; 0]);
    }
}
