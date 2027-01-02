//! Scans on a thread of its own, because a device can take a second to answer.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::drivers::bluetooth::units as bluetooth_units;
use crate::drivers::microsoft::xbox;
use crate::drivers::{self, Device, Source, by_key, catalog};
use crate::platform::{bluetooth, hid, xinput};

use super::Readings;
use super::window::Waker;
use crate::reading::Reading;
use crate::scan;
use crate::settings::{Settings, Visibility};

const INTERVAL: Duration = Duration::from_secs(30);

/// What to scan for.
struct Request {
    /// The catalog and the devices with a name of their own that the app
    /// remembers, without those that are off. Each gets a reading.
    devices: Vec<&'static Device>,
    /// A scan can find more devices, and must not read these.
    off: Vec<&'static Device>,
}

pub(super) struct Monitor {
    requests: Sender<Request>,
    results: Receiver<Scan>,
    /// Shared with the scan, so that turning off the setting or the model
    /// stops a request that a running scan has not sent yet.
    enhanced_reports: Arc<AtomicBool>,
}

impl Monitor {
    /// Starts the thread. It waits for the first call to [`scan`](Self::scan).
    /// After each scan it calls `waker`.
    pub(super) fn start(waker: Waker) -> io::Result<Self> {
        let (requests, incoming) = mpsc::channel();
        let (outgoing, results) = mpsc::channel();
        let enhanced_reports = Arc::new(AtomicBool::new(false));
        let worker = Worker {
            requests: incoming,
            results: outgoing,
            waker,
            enhanced_reports: Arc::clone(&enhanced_reports),
        };
        thread::Builder::new()
            .name("scan".to_owned())
            .spawn(move || worker.run())?;
        Ok(Self {
            requests,
            results,
            enhanced_reports,
        })
    }

    /// Scans now, and then at intervals, for every device that is not off.
    pub(super) fn scan(&self, settings: &Settings) {
        let is_off = |device| settings.visibility(device) == Some(Visibility::Off);
        // A running scan can still have a device that is off now.
        let may_switch = settings.enhanced_reports && !by_key(super::DUALSENSE).is_some_and(is_off);
        self.enhanced_reports.store(may_switch, Ordering::Relaxed);
        let is_in_catalog = |device: &&Device| catalog().any(|known| known == *device);
        let named = settings.devices().filter(|device| !is_in_catalog(device));
        let (off, devices) = catalog().chain(named).partition(|device| is_off(device));
        // Fails only if the thread panicked. The last readings stay.
        let _ = self.requests.send(Request { devices, off });
    }

    /// Returns the newest finished scan that was not returned before.
    pub(super) fn latest(&self) -> Option<Scan> {
        self.results.try_iter().last()
    }
}

/// A finished scan.
pub(super) struct Scan {
    pub(super) started: Instant,
    pub(super) readings: Readings,
}

struct Worker {
    requests: Receiver<Request>,
    results: Sender<Scan>,
    waker: Waker,
    enhanced_reports: Arc<AtomicBool>,
}

impl Worker {
    fn run(self) {
        let Ok(mut request) = self.requests.recv() else {
            return;
        };
        loop {
            // Several requests during one scan need only one more.
            if let Some(newest) = self.requests.try_iter().last() {
                request = newest;
            }
            let started = Instant::now();
            let readings = scan_all(&request, &self.enhanced_reports);
            if self.results.send(Scan { started, readings }).is_err() {
                return;
            }
            self.waker.wake();
            match self.requests.recv_timeout(INTERVAL) {
                Ok(newest) => request = newest,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn scan_all(request: &Request, enhanced_reports: &AtomicBool) -> Readings {
    #[cfg(debug_assertions)]
    if super::demo::is_on() {
        return super::demo::readings(&request.devices);
    }
    let interfaces = hid::interfaces();
    let bluetooth = bluetooth::peripherals(xbox::is_bluetooth_service);
    let read = |device: &Device| match (device.source, &interfaces) {
        (Source::Hid(_) | Source::Logitech, Err(_)) => Reading::ScanFailed,
        (Source::Hid(driver), Ok(list)) => {
            Reading::Scanned(scan::scan(device, driver, list, enhanced_reports))
        }
        (Source::Xbox, _) => Reading::Scanned(xbox::units(xinput::slots(), &bluetooth)),
        // The scans below find these.
        (Source::Logitech | Source::Bluetooth, _) => Reading::Scanned(Vec::new()),
    };
    let mut readings: Readings = request
        .devices
        .iter()
        .map(|&device| (device, read(device)))
        .collect();
    let is_off = |device: &Device| request.off.contains(&device);
    let list = interfaces.as_deref().unwrap_or_default();
    let shared = drivers::on_shared_receivers(list, &is_off);
    for (device, unit) in shared
        .into_iter()
        .chain(bluetooth_units(&bluetooth, &is_off))
    {
        let reading = readings
            .entry(device)
            .or_insert_with(|| Reading::Scanned(Vec::new()));
        if let Reading::Scanned(units) = reading {
            scan::add_shared(units, unit);
        }
    }
    readings
}
