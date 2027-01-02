//! The HID interfaces that Windows lists, and transfers with time limits.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};
use std::thread;
use std::time::Duration;

use crate::hid::{Access, Address, Capabilities, ContainerId, Handle, Interface, PathIds, Usage};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_PropertyW, CR_BUFFER_SMALL, CR_SUCCESS,
    MAX_DEVICE_ID_LEN,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    GUID_DEVINTERFACE_HID, HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetFeature,
    HidD_GetInputReport, HidD_GetPreparsedData, HidD_SetFeature, HidD_SetOutputReport,
    HidP_GetCaps,
};
use windows_sys::Win32::Devices::Properties::{DEVPKEY_Device_InstanceId, DEVPROP_TYPE_STRING};
use windows_sys::Win32::Foundation::{
    DEVPROPKEY, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, GetLastError, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
    WriteFile,
};
use windows_sys::Win32::System::IO::{
    CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
};
use windows_sys::core::GUID;

use super::bluetooth;
use super::devnode::DevNode;

const WRITE_TIMEOUT: Duration = Duration::from_secs(1);

/// `DEVPKEY_Bluetooth_DeviceAddress` from the Windows Driver Kit.
const BLUETOOTH_ADDRESS: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a),
    pid: 1,
};

/// Lists the connected interfaces whose path has a vendor and a product ID.
/// This does not open any device.
/// Returns an error when Windows cannot list its HID interfaces.
pub(crate) fn interfaces() -> io::Result<Vec<HidInterface>> {
    let paths = paths()?;
    let mut interfaces: Vec<_> = paths
        .split_inclusive(|unit| *unit == 0)
        .filter_map(|path| {
            Some(HidInterface {
                ids: PathIds::parse(&String::from_utf16_lossy(path))?,
                path: path.to_vec(),
            })
        })
        .collect();
    // Keeps units of the same model in the same order from scan to scan.
    interfaces.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    Ok(interfaces)
}

/// Returns every path, each ending with NUL.
fn paths() -> io::Result<Vec<u16>> {
    // A device can arrive between the two calls.
    const ATTEMPTS: usize = 3;
    for _ in 0..ATTEMPTS {
        let mut length = 0;
        // SAFETY: `length` is writable, and a null filter selects every device.
        let result = unsafe {
            CM_Get_Device_Interface_List_SizeW(
                &raw mut length,
                &GUID_DEVINTERFACE_HID,
                null(),
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            )
        };
        if result != CR_SUCCESS {
            break;
        }
        let mut paths = vec![0; length as usize];
        // SAFETY: `paths` has room for `length` units.
        let result = unsafe {
            CM_Get_Device_Interface_ListW(
                &GUID_DEVINTERFACE_HID,
                null(),
                paths.as_mut_ptr(),
                length,
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            )
        };
        match result {
            CR_SUCCESS => return Ok(paths),
            CR_BUFFER_SMALL => {}
            _ => break,
        }
    }
    Err(io::Error::other(
        "Windows could not list the HID interfaces",
    ))
}

pub(crate) struct HidInterface {
    /// Ends with NUL.
    path: Vec<u16>,
    ids: PathIds,
}

impl HidInterface {
    fn devnode(&self) -> Option<DevNode> {
        let mut instance_id = [0u16; MAX_DEVICE_ID_LEN as usize];
        let mut size = u32::try_from(size_of_val(&instance_id)).ok()?;
        let mut kind = 0;
        // SAFETY: the path ends with NUL, and the buffer has `size` bytes.
        let result = unsafe {
            CM_Get_Device_Interface_PropertyW(
                self.path.as_ptr(),
                &DEVPKEY_Device_InstanceId,
                &raw mut kind,
                instance_id.as_mut_ptr().cast(),
                &raw mut size,
                0,
            )
        };
        if result != CR_SUCCESS || kind != DEVPROP_TYPE_STRING {
            return None;
        }
        DevNode::locate(instance_id.get(..size as usize / size_of::<u16>())?)
    }
}

impl Interface for HidInterface {
    fn ids(&self) -> PathIds {
        self.ids
    }

    fn container(&self) -> Option<ContainerId> {
        self.devnode()?.container()
    }

    fn is_connected(&self) -> bool {
        !self.ids.is_bluetooth()
            || self
                .container()
                .and_then(bluetooth::is_connected)
                .unwrap_or(true)
    }

    fn bluetooth_address(&self) -> Option<Address> {
        /// 12 hex digits and NUL, in UTF-16.
        const SIZE: usize = 13 * size_of::<u16>();
        // The address is on the HID service, the parent of the collection.
        let digits: [u8; SIZE] = self
            .devnode()?
            .parent()?
            .property(&BLUETOOTH_ADDRESS, DEVPROP_TYPE_STRING)?;
        let digits = String::from_utf16le(&digits).ok()?;
        Address::parse(digits.strip_suffix('\0')?)
    }

    fn open(&self, access: Access) -> io::Result<Box<dyn Handle + '_>> {
        let (rights, flags) = match access {
            Access::FeatureReports => (0, 0),
            Access::Read => (GENERIC_READ, FILE_FLAG_OVERLAPPED),
            Access::ReadWrite => (GENERIC_READ | GENERIC_WRITE, FILE_FLAG_OVERLAPPED),
        };
        // SAFETY: the path ends with NUL, and OPEN_EXISTING creates nothing.
        let raw = unsafe {
            CreateFileW(
                self.path.as_ptr(),
                rights,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                flags,
                null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateFileW returned a handle that nothing else owns.
        let file = unsafe { OwnedHandle::from_raw_handle(raw) };
        let capabilities = capabilities(&file)?;
        Ok(Box::new(HidHandle { file, capabilities }))
    }
}

fn capabilities(file: &OwnedHandle) -> io::Result<Capabilities> {
    let mut preparsed = 0;
    // SAFETY: the handle is open, and `preparsed` is writable.
    if unsafe { HidD_GetPreparsedData(file.as_raw_handle(), &raw mut preparsed) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut caps = HIDP_CAPS::default();
    // SAFETY: `preparsed` is valid until it is freed below.
    let status = unsafe { HidP_GetCaps(preparsed, &raw mut caps) };
    // SAFETY: frees the data from HidD_GetPreparsedData once.
    unsafe { HidD_FreePreparsedData(preparsed) };
    if status != HIDP_STATUS_SUCCESS {
        return Err(io::Error::other(
            "Windows could not parse the HID descriptor",
        ));
    }
    Ok(Capabilities {
        usage: Usage {
            page: caps.UsagePage,
            id: caps.Usage,
        },
        input_size: caps.InputReportByteLength.into(),
        output_size: caps.OutputReportByteLength.into(),
        feature_size: caps.FeatureReportByteLength.into(),
    })
}

struct HidHandle {
    file: OwnedHandle,
    capabilities: Capabilities,
}

impl Handle for HidHandle {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn read(&mut self, report: &mut [u8], timeout: Duration) -> io::Result<usize> {
        let size = buffer_size(report)?;
        transfer(&self.file, timeout, |file, overlapped| {
            // SAFETY: `transfer` returns only after Windows is done with the
            // report and the OVERLAPPED.
            unsafe { ReadFile(file, report.as_mut_ptr(), size, null_mut(), overlapped) }
        })
    }

    fn write(&mut self, report: &[u8]) -> io::Result<()> {
        let size = buffer_size(report)?;
        let written = transfer(&self.file, WRITE_TIMEOUT, |file, overlapped| {
            // SAFETY: `transfer` returns only after Windows is done with the
            // report and the OVERLAPPED.
            unsafe { WriteFile(file, report.as_ptr(), size, null_mut(), overlapped) }
        })?;
        if written == report.len() {
            Ok(())
        } else {
            Err(io::ErrorKind::WriteZero.into())
        }
    }

    fn get_feature(&mut self, report: &mut [u8]) -> io::Result<()> {
        let size = buffer_size(report)?;
        // SAFETY: the handle is open, and `report` has `size` writable bytes.
        let done =
            unsafe { HidD_GetFeature(self.file.as_raw_handle(), report.as_mut_ptr().cast(), size) };
        succeeded(done != 0)
    }

    fn set_feature(&mut self, report: &[u8]) -> io::Result<()> {
        let size = buffer_size(report)?;
        // SAFETY: the handle is open, and `report` has `size` bytes.
        let done =
            unsafe { HidD_SetFeature(self.file.as_raw_handle(), report.as_ptr().cast(), size) };
        succeeded(done != 0)
    }

    fn exchange_feature(&mut self, report: &mut [u8], delay: Duration) -> io::Result<()> {
        let sent = self.set_feature(report);
        // A sleeping mouse can refuse. Give it time before the next try.
        thread::sleep(delay);
        sent?;
        if let [_id, contents @ ..] = report {
            contents.fill(0);
        }
        self.get_feature(report)
    }

    fn get_input(&mut self, report: &mut [u8]) -> io::Result<()> {
        let size = buffer_size(report)?;
        // SAFETY: the handle is open, and `report` has `size` writable bytes.
        let done = unsafe {
            HidD_GetInputReport(self.file.as_raw_handle(), report.as_mut_ptr().cast(), size)
        };
        succeeded(done != 0)
    }

    fn set_output(&mut self, report: &[u8]) -> io::Result<()> {
        let size = buffer_size(report)?;
        // SAFETY: the handle is open, and `report` has `size` bytes.
        let done = unsafe {
            HidD_SetOutputReport(self.file.as_raw_handle(), report.as_ptr().cast(), size)
        };
        succeeded(done != 0)
    }
}

/// Turns the result of a `HidD_` function into a [`Result`].
fn succeeded(done: bool) -> io::Result<()> {
    if done {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn buffer_size(report: &[u8]) -> io::Result<u32> {
    u32::try_from(report.len()).map_err(|_| io::ErrorKind::InvalidInput.into())
}

/// Runs one read or write, and cancels it when the time is up. `start` begins
/// the operation. By the time this returns, Windows has finished with every
/// buffer that `start` passed to it.
fn transfer(
    file: &OwnedHandle,
    timeout: Duration,
    start: impl FnOnce(*mut std::ffi::c_void, *mut OVERLAPPED) -> i32,
) -> io::Result<usize> {
    let timeout = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
    let file = file.as_raw_handle();
    // Without an event, the file handle itself signals the end. That works
    // because a driver runs one operation at a time on a handle of its own.
    let mut overlapped = OVERLAPPED::default();
    if start(file, &raw mut overlapped) == 0 {
        // SAFETY: only reads this thread's last error.
        let error = unsafe { GetLastError() };
        if error != ERROR_IO_PENDING {
            return Err(io::Error::from_raw_os_error(error.cast_signed()));
        }
    }
    let mut count = 0;
    // SAFETY: the same handle and OVERLAPPED as the operation above.
    let finished =
        unsafe { GetOverlappedResultEx(file, &raw const overlapped, &raw mut count, timeout, 0) };
    if finished != 0 {
        return Ok(count as usize);
    }
    let error = io::Error::last_os_error();
    // SAFETY: cancels only this operation, which may also finish meanwhile.
    unsafe { CancelIoEx(file, &raw const overlapped) };
    // SAFETY: waits until Windows no longer uses the buffers.
    unsafe { GetOverlappedResult(file, &raw const overlapped, &raw mut count, 1) };
    Err(error)
}
