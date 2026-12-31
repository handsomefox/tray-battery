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

use crate::protocol::{self, Battery};

fn paths() -> Option<Vec<Vec<u16>>> {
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

fn open(path: &[u16], sony: bool) -> Option<(OwnedHandle, HIDP_CAPS)> {
    let (access, flags) = if sony {
        (GENERIC_READ | GENERIC_WRITE, FILE_FLAG_OVERLAPPED)
    } else {
        (0, 0)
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

fn transfer(handle: &OwnedHandle, report: &mut [u8; 64], write: bool, timeout: u32) -> Option<u32> {
    let h = handle.as_raw_handle();
    // One operation at a time on a private handle, so the file itself signals completion.
    let mut op = OVERLAPPED::default();
    let started = if write {
        // SAFETY: report and op remain alive and untouched until completion below.
        unsafe { WriteFile(h, report.as_ptr(), 64, null_mut(), &raw mut op) }
    } else {
        // SAFETY: the full 64-byte buffer is writable until completion below.
        unsafe { ReadFile(h, report.as_mut_ptr(), 64, null_mut(), &raw mut op) }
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

fn headset(handle: &OwnedHandle, caps: &HIDP_CAPS) -> Option<Battery> {
    if caps.InputReportByteLength != 64 || caps.OutputReportByteLength != 64 {
        return None;
    }
    if transfer(handle, &mut protocol::sony_request(), true, 1000)? != 64 {
        return None;
    }
    let deadline = Instant::now() + Duration::from_millis(1200);
    let mut report = [0; 64];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let count = transfer(
            handle,
            &mut report,
            false,
            u32::try_from(left.as_millis()).ok()?,
        )?;
        if count == 0 {
            break;
        }
        if let Some(battery) = protocol::sony_reply(&report[..count as usize]) {
            return Some(battery);
        }
    }
    None
}

fn mouse(handle: &OwnedHandle, caps: &HIDP_CAPS, wired: bool) -> Option<Battery> {
    if caps.UsagePage != 1 || caps.Usage != 2 {
        return None;
    }
    let h = handle.as_raw_handle();
    let len = u32::from(caps.FeatureReportByteLength);
    protocol::razer(len as usize, wired, |packet, delay| {
        // SAFETY: packet is a full feature report for this open collection.
        let sent = unsafe { HidD_SetFeature(h, packet.as_ptr().cast(), len) };
        std::thread::sleep(Duration::from_millis(delay));
        packet.fill(0);
        // SAFETY: the zeroed output has len bytes and selects report ID zero.
        sent && unsafe { HidD_GetFeature(h, packet.as_mut_ptr().cast(), len) }
    })
}

pub(super) fn poll() -> [String; 2] {
    let Some(paths) = paths() else {
        return ["HID scan failed".into(), "HID scan failed".into()];
    };
    let mut status = ["Not detected".into(), "Not detected".into()];
    for (index, id, connection) in [
        (0, "vid_054c&pid_0fa8", ""),
        (1, "vid_1532&pid_00c0", "USB · "),
        (1, "vid_1532&pid_00c1", "Wireless · "),
    ] {
        for path in &paths {
            if !String::from_utf16_lossy(path)
                .to_ascii_lowercase()
                .contains(id)
            {
                continue;
            }
            status[index] = "Unavailable".into();
            let Some((handle, caps)) = open(path, index == 0) else {
                continue;
            };
            let battery = if index == 0 {
                headset(&handle, &caps)
            } else {
                mouse(&handle, &caps, id.ends_with("00c0"))
            };
            if let Some(battery) = battery {
                status[index] = format!("{connection}{}", battery.label());
                if index == 1 {
                    return status;
                }
                break;
            }
        }
    }
    status
}
