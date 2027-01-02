//! The HID operations that drivers need, as traits.
//!
//! Report buffers start with the report ID, and lengths include it, as in the
//! Windows HID API.

use std::io;
use std::time::{Duration, Instant};

use crate::reading::Connection;

/// The IDs in an interface path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PathIds {
    bus: Bus,
    vendor: u16,
    product: u16,
    /// Set for a USB device that has several interfaces.
    usb_interface: Option<u8>,
    /// Set for an interface that has several collections. Counts from 1.
    collection: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bus {
    Usb,
    Bluetooth,
}

impl PathIds {
    /// Reads the IDs from a path such as `\\\\?\\hid#vid_054c&pid_0ce6&mi_03#...`, or
    /// from `..._vid&0002054c_pid&0ce6#...` for Bluetooth Classic. Returns
    /// `None` for other devices, such as a laptop's touchpad.
    pub(crate) fn parse(path: &str) -> Option<Self> {
        let path = path.to_ascii_lowercase();
        let after = |key: &str| path.split_once(key).map(|(_, rest)| rest);
        let (bus, vendor, product) = match after("vid_") {
            Some(vendor) => (Bus::Usb, vendor, after("&pid_")?),
            // 0002 says that the USB Implementers Forum assigned the vendor ID.
            None => (Bus::Bluetooth, after("vid&0002")?, after("_pid&")?),
        };
        let number =
            |key| after(key).and_then(|number| u8::from_str_radix(number.get(..2)?, 16).ok());
        Some(Self {
            bus,
            vendor: u16::from_str_radix(vendor.get(..4)?, 16).ok()?,
            product: u16::from_str_radix(product.get(..4)?, 16).ok()?,
            usb_interface: number("&mi_"),
            collection: number("&col"),
        })
    }
}

impl PathIds {
    pub(crate) fn is_bluetooth(self) -> bool {
        self.bus == Bus::Bluetooth
    }

    /// The product ID of a USB device from `vendor`.
    pub(crate) fn usb_product(self, vendor: u16) -> Option<u16> {
        (self.bus == Bus::Usb && self.vendor == vendor).then_some(self.product)
    }
}

/// A product that a driver looks for, and how it is connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HardwareId {
    pub(crate) connection: Connection,
    ids: PathIds,
}

impl HardwareId {
    /// A device on a USB cable.
    pub(crate) const fn usb(vendor: u16, product: u16) -> Self {
        Self::new(Connection::Usb, Bus::Usb, vendor, product)
    }

    /// The USB receiver of a wireless device.
    pub(crate) const fn receiver(vendor: u16, product: u16) -> Self {
        Self::new(Connection::Wireless, Bus::Usb, vendor, product)
    }

    /// A Bluetooth Classic device.
    pub(crate) const fn bluetooth(vendor: u16, product: u16) -> Self {
        Self::new(Connection::Bluetooth, Bus::Bluetooth, vendor, product)
    }

    const fn new(connection: Connection, bus: Bus, vendor: u16, product: u16) -> Self {
        Self {
            connection,
            ids: PathIds {
                bus,
                vendor,
                product,
                usb_interface: None,
                collection: None,
            },
        }
    }

    /// Matches only one interface of a USB device that has several.
    pub(crate) const fn on_interface(mut self, number: u8) -> Self {
        self.ids.usb_interface = Some(number);
        self
    }

    /// Matches only one collection of an interface that has several.
    pub(crate) const fn in_collection(mut self, number: u8) -> Self {
        self.ids.collection = Some(number);
        self
    }

    pub(crate) fn collection(self) -> Option<u8> {
        self.ids.collection
    }

    pub(crate) fn product(self) -> u16 {
        self.ids.product
    }

    pub(crate) fn matches(self, found: PathIds) -> bool {
        let Self { ids, .. } = self;
        (ids.bus, ids.vendor, ids.product) == (found.bus, found.vendor, found.product)
            && ids
                .usb_interface
                .is_none_or(|number| found.usb_interface == Some(number))
            && ids
                .collection
                .is_none_or(|number| found.collection == Some(number))
    }
}

/// What a collection is for, from the HID usage tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Usage {
    pub(crate) page: u16,
    pub(crate) id: u16,
}

impl Usage {
    pub(crate) const MOUSE: Self = Self { page: 1, id: 2 };
    pub(crate) const GAMEPAD: Self = Self { page: 1, id: 5 };

    /// Whether the vendor decides what the collection is for.
    pub(crate) fn is_vendor_defined(self) -> bool {
        self.page >= 0xff00
    }
}

/// The usage and the report sizes of a collection. A size is zero when the
/// collection has no report of that kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Capabilities {
    pub(crate) usage: Usage,
    pub(crate) input_size: usize,
    pub(crate) output_size: usize,
    pub(crate) feature_size: usize,
}

/// The rights to open an interface with. Ask for no more than the driver uses,
/// because Windows refuses to share some collections for reading or writing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Access {
    FeatureReports,
    Read,
    ReadWrite,
}

/// The ID that Windows gives to every interface of one physical device.
pub(crate) type ContainerId = [u8; 16];

/// A controller's Bluetooth address, which it also reports over USB. Use it
/// only to recognize the same controller on both. Never store or log it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Address([u8; 6]);

impl Address {
    /// Returns `None` for the placeholders that a device without an address
    /// sends.
    pub(crate) fn new(bytes: [u8; 6]) -> Option<Self> {
        (bytes != [0x00; 6] && bytes != [0xff; 6]).then_some(Self(bytes))
    }

    /// Parses the 12 hex digits that Windows stores for a paired device.
    pub(crate) fn parse(digits: &str) -> Option<Self> {
        if digits.len() != 12 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let value = u64::from_str_radix(digits, 16).ok()?;
        let [_, _, bytes @ ..] = value.to_be_bytes();
        Self::new(bytes)
    }
}

/// An interface that Windows lists. Nothing here talks to the device except
/// [`open`](Self::open).
pub(crate) trait Interface {
    fn ids(&self) -> PathIds;

    fn container(&self) -> Option<ContainerId>;

    /// Windows can keep listing a Bluetooth device after it disconnects.
    /// Returns `true` if nothing says that it did.
    fn is_connected(&self) -> bool;

    /// The address that Windows stores for a paired Bluetooth device.
    fn bluetooth_address(&self) -> Option<Address>;

    /// Returns the Windows error, such as access denied while another program
    /// holds the collection.
    fn open(&self, access: Access) -> io::Result<Box<dyn Handle + '_>>;
}

/// An open collection.
pub(crate) trait Handle {
    fn capabilities(&self) -> Capabilities;

    /// Waits for the next input report and returns its length.
    /// Returns an error when no report arrives in time or the device is gone.
    fn read(&mut self, report: &mut [u8], timeout: Duration) -> io::Result<usize>;
    /// Returns an error when the device does not take the whole report.
    fn write(&mut self, report: &[u8]) -> io::Result<()>;

    /// Reads the feature report whose ID is in the first byte.
    /// Returns an error when the device rejects the request.
    fn get_feature(&mut self, report: &mut [u8]) -> io::Result<()>;

    /// Sends a feature report.
    /// Returns an error when the device rejects it.
    fn set_feature(&mut self, report: &[u8]) -> io::Result<()>;

    /// Sends a feature report, gives the device `delay` to prepare the answer,
    /// and replaces the contents of `report` with it.
    /// Returns an error when the device rejects either report.
    fn exchange_feature(&mut self, report: &mut [u8], delay: Duration) -> io::Result<()>;

    /// Asks for the input report whose ID is in the first byte, instead of
    /// waiting until the device sends it.
    /// Returns an error when the device rejects the request.
    fn get_input(&mut self, report: &mut [u8]) -> io::Result<()>;

    /// Sends an output report over the control pipe, for a device that ignores
    /// what [`write`](Self::write) sends.
    /// Returns an error when the device rejects the report.
    fn set_output(&mut self, report: &[u8]) -> io::Result<()>;
}

/// Reads input reports until `parse` accepts one or `timeout` runs out.
pub(crate) fn wait_for<T>(
    handle: &mut dyn Handle,
    timeout: Duration,
    mut parse: impl FnMut(&[u8]) -> Option<T>,
) -> Option<T> {
    let deadline = Instant::now() + timeout;
    let mut report = vec![0; handle.capabilities().input_size];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let length = handle.read(&mut report, left).ok()?;
        if length == 0 {
            return None;
        }
        if let Some(value) = report.get(..length).and_then(&mut parse) {
            return Some(value);
        }
    }
    None
}

/// Scripted devices for the driver and scan tests.
#[cfg(test)]
pub(crate) mod fake {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    /// A path for tests that call a driver directly.
    pub(crate) const ANY: &str = "vid_0000&pid_0000";

    /// What the device does when a driver writes a report or asks for a feature
    /// report. It edits feature reports in place and can queue input reports.
    pub(crate) type Respond = Box<dyn FnMut(&mut [u8], &mut VecDeque<Vec<u8>>) -> io::Result<()>>;

    pub(crate) struct Fake {
        pub(crate) ids: PathIds,
        pub(crate) container: Option<ContainerId>,
        pub(crate) address: Option<Address>,
        pub(crate) is_connected: bool,
        pub(crate) capabilities: Capabilities,
        pub(crate) state: RefCell<State>,
    }

    pub(crate) struct State {
        pub(crate) refuses_to_open: bool,
        pub(crate) input: VecDeque<Vec<u8>>,
        pub(crate) respond: Respond,
        /// Every wait that the driver asked for between two feature reports.
        pub(crate) delays: Vec<Duration>,
        pub(crate) feature_requests: usize,
    }

    impl Fake {
        pub(crate) fn new(path: &str, capabilities: Capabilities) -> Self {
            Self {
                ids: PathIds::parse(path).expect("a path with IDs"),
                container: None,
                address: None,
                is_connected: true,
                capabilities,
                state: RefCell::new(State {
                    refuses_to_open: false,
                    input: VecDeque::new(),
                    respond: Box::new(|_, _| Err(io::ErrorKind::Unsupported.into())),
                    delays: Vec::new(),
                    feature_requests: 0,
                }),
            }
        }

        pub(crate) fn in_container(mut self, id: u8) -> Self {
            self.container = Some([id; 16]);
            self
        }

        pub(crate) fn with_address(mut self, id: u8) -> Self {
            self.address = Address::new([id; 6]);
            self
        }

        pub(crate) fn disconnected(mut self) -> Self {
            self.is_connected = false;
            self
        }

        pub(crate) fn sending(self, reports: impl IntoIterator<Item = Vec<u8>>) -> Self {
            self.state.borrow_mut().input.extend(reports);
            self
        }

        pub(crate) fn responding(
            self,
            respond: impl FnMut(&mut [u8], &mut VecDeque<Vec<u8>>) -> io::Result<()> + 'static,
        ) -> Self {
            self.state.borrow_mut().respond = Box::new(respond);
            self
        }

        pub(crate) fn refusing_to_open(self) -> Self {
            self.state.borrow_mut().refuses_to_open = true;
            self
        }
    }

    impl Interface for Fake {
        fn ids(&self) -> PathIds {
            self.ids
        }

        fn container(&self) -> Option<ContainerId> {
            self.container
        }

        fn is_connected(&self) -> bool {
            self.is_connected
        }

        fn bluetooth_address(&self) -> Option<Address> {
            self.address
        }

        fn open(&self, _: Access) -> io::Result<Box<dyn Handle + '_>> {
            if self.state.borrow().refuses_to_open {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(Box::new(self))
        }
    }

    impl Handle for &Fake {
        fn capabilities(&self) -> Capabilities {
            self.capabilities
        }

        fn read(&mut self, report: &mut [u8], _: Duration) -> io::Result<usize> {
            let next = self.state.borrow_mut().input.pop_front();
            let next = next.ok_or(io::ErrorKind::TimedOut)?;
            report[..next.len()].copy_from_slice(&next);
            Ok(next.len())
        }

        fn write(&mut self, report: &[u8]) -> io::Result<()> {
            let State { respond, input, .. } = &mut *self.state.borrow_mut();
            respond(&mut report.to_vec(), input)
        }

        fn get_feature(&mut self, report: &mut [u8]) -> io::Result<()> {
            let state = &mut *self.state.borrow_mut();
            state.feature_requests += 1;
            (state.respond)(report, &mut state.input)
        }

        fn set_feature(&mut self, report: &[u8]) -> io::Result<()> {
            self.write(report)
        }

        fn exchange_feature(&mut self, report: &mut [u8], delay: Duration) -> io::Result<()> {
            self.state.borrow_mut().delays.push(delay);
            self.get_feature(report)
        }

        fn get_input(&mut self, report: &mut [u8]) -> io::Result<()> {
            self.read(report, Duration::ZERO).map(|_| ())
        }

        fn set_output(&mut self, report: &[u8]) -> io::Result<()> {
            self.write(report)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_ids_match_windows_paths() {
        let parse = |path| PathIds::parse(path).unwrap();
        let usb =
            parse(r"\\?\HID#VID_054C&PID_0CE6&MI_03#8&1#{4d1e55b2-f16f-11cf-88cb-001111000030}");
        let bluetooth =
            parse(r"\\?\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&0ce6#8&1");
        assert!(HardwareId::usb(0x054c, 0x0ce6).matches(usb));
        assert!(!HardwareId::usb(0x054c, 0x0ce6).matches(bluetooth));
        assert!(HardwareId::bluetooth(0x054c, 0x0ce6).matches(bluetooth));
        assert!(!HardwareId::bluetooth(0x054c, 0x0ce6).matches(usb));
        assert!(!HardwareId::usb(0x054c, 0x0df2).matches(usb));
        let on_interface = |number| HardwareId::receiver(0x054c, 0x0ce6).on_interface(number);
        assert!(on_interface(3).matches(usb));
        assert!(!on_interface(0).matches(usb));
        let second = parse(r"\\?\hid#vid_0b05&pid_1a85&mi_02&col02#8&1&0001#{4d1e55b2}");
        let in_collection = |number| HardwareId::receiver(0x0b05, 0x1a85).in_collection(number);
        assert!(in_collection(2).matches(second));
        assert!(!in_collection(3).matches(second));
    }

    #[test]
    fn devices_without_ids_are_skipped() {
        for path in [
            r"\\?\hid#elan0001&col01#5&1",
            "hid#vid_05&pid_1",
            "vid_054c",
            "",
        ] {
            assert_eq!(PathIds::parse(path), None, "{path}");
        }
    }

    #[test]
    fn addresses_parse_and_placeholders_do_not() {
        assert_eq!(
            Address::parse("0102030405fF"),
            Address::new([1, 2, 3, 4, 5, 0xff])
        );
        for bad in [
            "000000000000",
            "ffffffffffff",
            "01020304050",
            "+10203040506",
            "",
        ] {
            assert_eq!(Address::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn waiting_skips_reports_that_do_not_parse() {
        let capabilities = Capabilities {
            input_size: 4,
            ..Capabilities::default()
        };
        let device = fake::Fake::new(fake::ANY, capabilities).sending([vec![1, 1], vec![2, 7, 9]]);
        let parse = |report: &[u8]| match report {
            [2, value, _] => Some(*value),
            _ => None,
        };
        let timeout = Duration::from_secs(1);
        assert_eq!(wait_for(&mut &device, timeout, parse), Some(7));
        assert_eq!(wait_for(&mut &device, timeout, parse), None);
    }
}
