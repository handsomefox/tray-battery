//! Scans on a thread of its own, because a device can take a second to answer.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::drivers::microsoft::xbox;
use crate::drivers::{Device, Source, by_key, catalog};
use crate::platform::{bluetooth, hid, xinput};

use super::Readings;
use super::window::Waker;
use crate::reading::Reading;
use crate::scan;
use crate::settings::{Settings, Visibility};

const INTERVAL: Duration = Duration::from_secs(30);

pub(super) struct Monitor {
    requests: Sender<Vec<&'static Device>>,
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

    /// Scans now, and then at intervals, for every supported model that is not
    /// off.
    pub(super) fn scan(&self, settings: &Settings) {
        let is_off = |device| settings.visibility(device) == Some(Visibility::Off);
        // A running scan can still have a device that is off now.
        let may_switch = settings.enhanced_reports && !by_key(super::DUALSENSE).is_some_and(is_off);
        self.enhanced_reports.store(may_switch, Ordering::Relaxed);
        let devices = catalog().filter(|device| !is_off(device)).collect();
        // Fails only if the thread panicked. The last readings stay.
        let _ = self.requests.send(devices);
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
    requests: Receiver<Vec<&'static Device>>,
    results: Sender<Scan>,
    waker: Waker,
    enhanced_reports: Arc<AtomicBool>,
}

impl Worker {
    fn run(self) {
        let Ok(mut devices) = self.requests.recv() else {
            return;
        };
        loop {
            // Several requests during one scan need only one more.
            if let Some(newest) = self.requests.try_iter().last() {
                devices = newest;
            }
            let started = Instant::now();
            let readings = scan_all(&devices, &self.enhanced_reports);
            if self.results.send(Scan { started, readings }).is_err() {
                return;
            }
            self.waker.wake();
            match self.requests.recv_timeout(INTERVAL) {
                Ok(newest) => devices = newest,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn scan_all(devices: &[&'static Device], enhanced_reports: &AtomicBool) -> Readings {
    #[cfg(debug_assertions)]
    if super::demo::is_on() {
        return super::demo::readings(devices);
    }
    let interfaces = hid::interfaces();
    devices
        .iter()
        .map(|&device| {
            let reading = match device.source {
                Source::Hid(driver) => interfaces.as_ref().map_or(Reading::ScanFailed, |list| {
                    Reading::Scanned(scan::scan(driver, list, enhanced_reports))
                }),
                Source::Xbox => Reading::Scanned(xbox::units(
                    xinput::slots(),
                    &bluetooth::connected_batteries(xbox::is_bluetooth_service),
                )),
            };
            (device, reading)
        })
        .collect()
}
