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
    drivers::{Battery, Probe, Target},
    monitor::{Reading, Sample},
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

// Multiple top-level HID collections can belong to a single receiver.
// Resolve the container only for matching paths. If the driver exposes no
// container, keep that path separate instead of merging unrelated devices.
fn container(path: &[u16]) -> Option<[u8; 16]> {
    use windows_sys::Win32::Devices::{
        DeviceAndDriverInstallation::{
            CM_Get_DevNode_PropertyW, CM_Get_Device_Interface_PropertyW, CM_Locate_DevNodeW,
            MAX_DEVICE_ID_LEN,
        },
        Properties::{
            DEVPKEY_Device_ContainerId, DEVPKEY_Device_InstanceId, DEVPROP_TYPE_GUID,
            DEVPROP_TYPE_STRING,
        },
    };
    let mut instance = [0u16; MAX_DEVICE_ID_LEN as usize];
    let mut bytes = u32::try_from(size_of_val(&instance)).ok()?;
    let mut kind = 0;
    // SAFETY: paths() retains the NUL terminator. bytes is the writable buffer size.
    let status = unsafe {
        CM_Get_Device_Interface_PropertyW(
            path.as_ptr(),
            &DEVPKEY_Device_InstanceId,
            &raw mut kind,
            instance.as_mut_ptr().cast(),
            &raw mut bytes,
            0,
        )
    };
    if status != CR_SUCCESS || kind != DEVPROP_TYPE_STRING || !instance.contains(&0) {
        return None;
    }
    let mut node = 0;
    // SAFETY: instance contains a terminated device ID and node is writable.
    if unsafe { CM_Locate_DevNodeW(&raw mut node, instance.as_ptr(), 0) } != CR_SUCCESS {
        return None;
    }
    let mut id = [0; 16];
    bytes = u32::try_from(id.len()).ok()?;
    // SAFETY: id is a GUID-sized byte buffer and node came from Configuration Manager.
    let status = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            &DEVPKEY_Device_ContainerId,
            &raw mut kind,
            id.as_mut_ptr(),
            &raw mut bytes,
            0,
        )
    };
    (status == CR_SUCCESS
        && kind == DEVPROP_TYPE_GUID
        && bytes as usize == id.len()
        && id != [0; 16])
        .then_some(id)
}

fn sample(probe: &Probe, path: &[u16]) -> Option<Battery> {
    let (handle, caps) = open(path, probe)?;
    match probe {
        Probe::Input {
            usage,
            timeout,
            decode,
        } => {
            if (caps.UsagePage, caps.Usage) != *usage {
                return None;
            }
            Reports { handle, caps }.receive(*timeout, decode)
        }
        Probe::Reports(read) => read(&Reports { handle, caps }),
        Probe::Feature(read) => read(&Feature { handle, caps }),
    }
}

pub(crate) fn probe_device(targets: &[Target], interfaces: &[(String, &[u16])]) -> Reading {
    let mut samples = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut missing = Reading::Missing;
    for target in targets {
        for (id, path) in interfaces {
            if !id.contains(target.id) {
                continue;
            }
            missing = Reading::Unavailable;
            let group = container(path);
            if group.is_some_and(|key| seen.contains(&key)) {
                continue;
            }
            if let Some(battery) = sample(&target.probe, path) {
                seen.extend(group);
                samples.push(Sample {
                    battery,
                    connection: target.connection,
                });
            }
        }
    }
    if samples.is_empty() {
        missing
    } else {
        Reading::Devices(samples)
    }
}
