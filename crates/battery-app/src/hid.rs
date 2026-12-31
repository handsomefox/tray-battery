mod properties;
pub(crate) use properties::xbox_batteries;

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::{
    Devices::{
        DeviceAndDriverInstallation::{
            CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW, CR_SUCCESS,
        },
        HumanInterfaceDevice::{
            GUID_DEVINTERFACE_HID, HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData,
            HidD_GetFeature, HidD_GetPreparsedData, HidD_SetFeature, HidP_GetCaps,
        },
    },
    Foundation::{
        ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, GetLastError, INVALID_HANDLE_VALUE,
    },
    Storage::FileSystem::{
        CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        ReadFile, WriteFile,
    },
    System::IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED},
};

use crate::{
    drivers::{Connection, Probe, Target, playstation},
    monitor::{Identity, Reading, Samples, Status},
};

pub(crate) fn paths() -> Option<Vec<Vec<u16>>> {
    let mut len = 0;
    // SAFETY: the class GUID and output length are valid, null selects all devices.
    if unsafe {
        CM_Get_Device_Interface_List_SizeW(&raw mut len, &GUID_DEVINTERFACE_HID, null(), 0)
    } != CR_SUCCESS
        || len == 0
    {
        return None;
    }
    let mut list = vec![0; len as usize];
    // SAFETY: list has the requested number of UTF-16 code units.
    if unsafe {
        CM_Get_Device_Interface_ListW(&GUID_DEVINTERFACE_HID, null(), list.as_mut_ptr(), len, 0)
    } != CR_SUCCESS
    {
        return None;
    }
    Some(
        list.split_inclusive(|&c| c == 0)
            .filter(|s| s.len() > 1 && s.ends_with(&[0]))
            .map(<[u16]>::to_vec)
            .collect(),
    )
}

fn open(path: &[u16], probe: &Probe) -> Option<(OwnedHandle, HIDP_CAPS)> {
    let (access, flags) = match probe {
        Probe::Input { .. } => (GENERIC_READ, FILE_FLAG_OVERLAPPED),
        Probe::Reports(_) => (GENERIC_READ | GENERIC_WRITE, FILE_FLAG_OVERLAPPED),
        Probe::Feature(_) => (0, 0),
    };
    // SAFETY: paths retains the terminator and OPEN_EXISTING only opens this interface.
    let raw = unsafe {
        CreateFileW(
            path.as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            flags,
            null_mut(),
        )
    };
    if raw == INVALID_HANDLE_VALUE {
        return None;
    }
    // SAFETY: CreateFileW transferred a new handle to this caller.
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut data = 0;
    // SAFETY: handle remains live and data is writable.
    if !unsafe { HidD_GetPreparsedData(raw, &raw mut data) } {
        return None;
    }
    let mut caps = HIDP_CAPS::default();
    // SAFETY: data came from this device and caps is writable.
    let status = unsafe { HidP_GetCaps(data, &raw mut caps) };
    // SAFETY: release the successful allocation exactly once after reading it.
    unsafe { HidD_FreePreparsedData(data) };
    (status == HIDP_STATUS_SUCCESS).then_some((handle, caps))
}

enum Operation<'a> {
    Read(&'a mut [u8]),
    Write(&'a [u8]),
}

fn transfer(handle: &OwnedHandle, operation: Operation<'_>, timeout: Duration) -> Option<u32> {
    let h = handle.as_raw_handle();
    let timeout = u32::try_from(timeout.as_millis()).ok()?;
    // One operation at a time on a private handle, so the file itself signals completion.
    let mut op = OVERLAPPED::default();
    let started = match operation {
        Operation::Write(report) => {
            let len = u32::try_from(report.len()).ok()?;
            // SAFETY: the report and op stay alive until the operation is drained.
            unsafe { WriteFile(h, report.as_ptr(), len, null_mut(), &raw mut op) }
        }
        Operation::Read(report) => {
            let len = u32::try_from(report.len()).ok()?;
            // SAFETY: the writable borrow lasts through completion below.
            unsafe { ReadFile(h, report.as_mut_ptr(), len, null_mut(), &raw mut op) }
        }
    };
    // SAFETY: read this thread's last error immediately after the I/O call.
    if started == 0 && unsafe { GetLastError() } != ERROR_IO_PENDING {
        return None;
    }
    let mut count = 0;
    // SAFETY: same open handle and OVERLAPPED as the operation above.
    if unsafe { GetOverlappedResultEx(h, &raw const op, &raw mut count, timeout, 0) } != 0 {
        return Some(count);
    }
    // SAFETY: cancel only this operation. Cancellation can race with completion.
    unsafe { CancelIoEx(h, &raw const op) };
    // SAFETY: drain the operation before either stack buffer can be reused.
    unsafe { GetOverlappedResult(h, &raw const op, &raw mut count, 1) };
    None
}

pub(crate) struct Reports {
    handle: OwnedHandle,
    caps: HIDP_CAPS,
}

impl Reports {
    pub(crate) fn input_size(&self) -> usize {
        usize::from(self.caps.InputReportByteLength)
    }

    pub(crate) fn query<T, const N: usize>(
        &self,
        request: [u8; N],
        timeout: Duration,
        parse: impl Fn(&[u8]) -> Option<T>,
    ) -> Option<T> {
        const WRITE_TIMEOUT: Duration = Duration::from_secs(1);
        if N != usize::from(self.caps.OutputReportByteLength) {
            return None;
        }
        if transfer(&self.handle, Operation::Write(&request), WRITE_TIMEOUT)? as usize != N {
            return None;
        }
        self.receive(timeout, parse)
    }

    fn receive<T>(&self, timeout: Duration, parse: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
        let deadline = Instant::now() + timeout;
        let mut report = vec![0; self.input_size()];
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            let n = transfer(&self.handle, Operation::Read(&mut report), left)?;
            if n == 0 {
                break;
            }
            if let Some(result) = parse(&report[..n as usize]) {
                return Some(result);
            }
        }
        None
    }
}

pub(crate) struct Feature {
    handle: OwnedHandle,
    caps: HIDP_CAPS,
}

impl Feature {
    pub(crate) fn usage(&self) -> (u16, u16) {
        (self.caps.UsagePage, self.caps.Usage)
    }
    pub(crate) fn size(&self) -> usize {
        usize::from(self.caps.FeatureReportByteLength)
    }

    pub(crate) fn exchange(&self, packet: &mut [u8], delay: Duration) -> bool {
        if packet.len() != self.size() {
            return false;
        }
        let h = self.handle.as_raw_handle();
        let len = u32::from(self.caps.FeatureReportByteLength);
        // SAFETY: packet is a full feature report for this open collection.
        let sent = unsafe { HidD_SetFeature(h, packet.as_ptr().cast(), len) };
        std::thread::sleep(delay);
        packet.fill(0);
        // SAFETY: the zeroed output has len bytes and selects report ID zero.
        sent && unsafe { HidD_GetFeature(h, packet.as_mut_ptr().cast(), len) }
    }
}

impl Reports {
    fn serial_report(&self, id: u8) -> Option<[u8; 6]> {
        let mut packet = vec![0u8; usize::from(self.caps.FeatureReportByteLength)];
        *packet.first_mut()? = id;
        let handle = self.handle.as_raw_handle();
        // SAFETY: packet is the complete feature buffer for this open gamepad.
        if !unsafe {
            HidD_GetFeature(
                handle,
                packet.as_mut_ptr().cast(),
                u32::from(self.caps.FeatureReportByteLength),
            )
        } {
            return None;
        }
        playstation::serial(id, &packet)
    }
}

fn controller(target: &Target, path: &[u16], samples: &mut Samples, enhance: &dyn Fn() -> bool) {
    let Probe::Input {
        serial,
        usage,
        timeout,
        decode,
    } = target.probe
    else {
        return;
    };
    let connection = target.connection;
    let Some((handle, caps)) = open(path, &target.probe) else {
        samples.probe(
            properties::container(path).map(Identity::Container),
            connection,
            || Status::Unavailable,
        );
        return;
    };
    if (caps.UsagePage, caps.Usage) != usage {
        return;
    }
    let io = Reports { handle, caps };
    // Never request a Bluetooth feature to identify a controller. That can change its input mode.
    let address = match connection {
        Connection::Usb => io.serial_report(serial),
        Connection::Bluetooth => properties::controller_address(path),
        Connection::Wireless => None,
    };
    let identity = address
        .map(Identity::Controller)
        .or_else(|| properties::container(path).map(Identity::Container));
    samples.probe(identity, connection, || {
        let first = io
            .receive(timeout, |packet| {
                if playstation::basic(connection, packet) {
                    Some(Status::BasicBluetooth)
                } else {
                    decode(connection, packet).map(Status::Battery)
                }
            })
            .unwrap_or(Status::Unavailable);
        if first == Status::BasicBluetooth && enhance() {
            // The user opted in to enhanced DualSense reports. Discard queued
            // basic packets and require a valid extended report before showing a level.
            let _ = io.serial_report(serial);
            return io
                .receive(Duration::from_secs(1), |p| decode(connection, p))
                .map_or(Status::BasicBluetooth, Status::Battery);
        }
        first
    });
}

pub(crate) fn probe_device(
    targets: &[Target],
    interfaces: &[(String, &[u16])],
    enhance: &dyn Fn() -> bool,
) -> Reading {
    let mut samples = Samples::default();
    for target in targets {
        for (id, path) in interfaces {
            if !id.contains(target.id) {
                continue;
            }
            if matches!(target.probe, Probe::Input { .. }) {
                controller(target, path, &mut samples, enhance);
                continue;
            }
            samples.probe(
                properties::container(path).map(Identity::Container),
                target.connection,
                || {
                    let Some((handle, caps)) = open(path, &target.probe) else {
                        return Status::Unavailable;
                    };
                    match target.probe {
                        Probe::Reports(read) => read(&Reports { handle, caps }),
                        Probe::Feature(read) => read(&Feature { handle, caps }),
                        Probe::Input { .. } => None,
                    }
                    .into()
                },
            );
        }
    }
    samples.finish()
}
