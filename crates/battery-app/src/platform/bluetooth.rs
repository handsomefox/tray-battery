//! Battery levels that Windows reads from Bluetooth Low Energy devices.

use crate::battery::Percentage;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_List_SizeW,
    CM_Get_Device_ID_ListW, CR_BUFFER_SMALL, CR_SUCCESS,
};
use windows_sys::Win32::Devices::Properties::{DEVPROP_TYPE_BOOLEAN, DEVPROP_TYPE_BYTE};
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::{GUID, w};

use super::devnode::DevNode;

/// `DEVPKEY_Device_IsConnected` from the Windows SDK. Windows keeps the battery
/// level of a paired device that is off, so check this first.
const IS_CONNECTED: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29),
    pid: 15,
};

/// The percentage that Windows Settings shows. Microsoft does not document this
/// key.
const BATTERY_LEVEL: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};

/// Returns an entry for each connected device that has a service whose lowercase
/// ID `is_wanted` accepts. The entry is `None` while Windows has no level.
pub(crate) fn connected_batteries(is_wanted: impl Fn(&str) -> bool) -> Vec<Option<Percentage>> {
    let services = service_ids();
    let mut devices = Vec::new();
    for id in services.split_inclusive(|unit| *unit == 0) {
        if !is_wanted(&String::from_utf16_lossy(id).to_ascii_lowercase()) {
            continue;
        }
        // Windows keeps both properties on the device, the parent of a service.
        let Some(device) = DevNode::locate(id).and_then(DevNode::parent) else {
            continue;
        };
        let is_connected = device
            .property(&IS_CONNECTED, DEVPROP_TYPE_BOOLEAN)
            .is_some_and(|[flag]| flag != 0);
        if is_connected && !devices.contains(&device) {
            devices.push(device);
        }
    }
    devices
        .into_iter()
        .map(|device| {
            let [percent] = device.property(&BATTERY_LEVEL, DEVPROP_TYPE_BYTE)?;
            Percentage::new(percent)
        })
        .collect()
}

/// Returns the instance IDs of every Bluetooth Low Energy service, each ending
/// with NUL.
fn service_ids() -> Vec<u16> {
    const FLAGS: u32 = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let enumerator = w!("BTHLEDevice");
    // A device can arrive between the two calls. If that happens twice, the
    // next scan finds it.
    for _ in 0..2 {
        let mut length = 0;
        // SAFETY: the filter ends with NUL, and `length` is writable.
        let result = unsafe { CM_Get_Device_ID_List_SizeW(&raw mut length, enumerator, FLAGS) };
        if result != CR_SUCCESS {
            break;
        }
        let mut ids = vec![0; length as usize];
        // SAFETY: `ids` has room for `length` units.
        match unsafe { CM_Get_Device_ID_ListW(enumerator, ids.as_mut_ptr(), length, FLAGS) } {
            CR_SUCCESS => return ids,
            CR_BUFFER_SMALL => {}
            _ => break,
        }
    }
    Vec::new()
}
