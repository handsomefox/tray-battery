//! What Windows knows about paired Bluetooth devices: whether they are
//! connected, and the battery levels of those with Bluetooth Low Energy.

use crate::battery::Percentage;
use crate::drivers::bluetooth::Peripheral;
use crate::hid::ContainerId;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_List_SizeW,
    CM_Get_Device_ID_ListW, CR_BUFFER_SMALL, CR_SUCCESS,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_Class, DEVPKEY_Device_FriendlyName, DEVPROP_TYPE_BOOLEAN, DEVPROP_TYPE_BYTE,
    DEVPROP_TYPE_UINT32,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::{GUID, PCWSTR, w};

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

/// `DEVPKEY_Bluetooth_ClassOfDevice` from the Windows Driver Kit.
const CLASS_OF_DEVICE: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a),
    pid: 10,
};

/// What starts the ID of a device. The IDs of its services start otherwise.
const CLASSIC_DEVICE: &str = r"bthenum\dev_";
const LOW_ENERGY_DEVICE: &str = r"bthle\dev_";

/// Lists the connected devices. `is_xbox_service` recognizes an Xbox controller
/// by the lowercase ID of one of its services.
pub(crate) fn peripherals(is_xbox_service: impl Fn(&str) -> bool) -> Vec<Peripheral> {
    // One device can have a node for each kind of Bluetooth, and headphones
    // keep their level on a service. The container holds them together.
    let mut devices: Vec<(ContainerId, Peripheral)> = Vec::new();
    let mut levels = Vec::new();
    for (id, node) in nodes(w!("BTHENUM")).chain(nodes(w!("BTHLE"))) {
        let Some(container) = node.container() else {
            continue;
        };
        if let Some([percent]) = node.property(&BATTERY_LEVEL, DEVPROP_TYPE_BYTE) {
            levels.push((container, Percentage::new(percent)));
        }
        let is_device = id.starts_with(CLASSIC_DEVICE) || id.starts_with(LOW_ENERGY_DEVICE);
        let is_known = devices.iter().any(|(known, _)| *known == container);
        if is_device && !is_known && connection(node) == Some(true) {
            let class = node.property(&CLASS_OF_DEVICE, DEVPROP_TYPE_UINT32);
            let device = Peripheral {
                name: node.text(&DEVPKEY_Device_FriendlyName).unwrap_or_default(),
                class: class.map(u32::from_le_bytes),
                ..Peripheral::default()
            };
            devices.push((container, device));
        }
    }
    for (container, percent) in levels {
        if let Some(device) = find(&mut devices, Some(container)) {
            device.percent = device.percent.max(percent);
        }
    }
    for (id, node) in nodes(w!("BTHLEDevice")) {
        if is_xbox_service(&id)
            && let Some(device) = find(&mut devices, node.container())
        {
            device.is_xbox = true;
        }
    }
    for (id, node) in nodes(w!("HID")) {
        /// The HID service of a Bluetooth Low Energy device.
        const LOW_ENERGY: &str = "{00001812-";
        if !id.contains(LOW_ENERGY) {
            continue;
        }
        // The names of the setup classes are the same in every language.
        let class = node.text(&DEVPKEY_Device_Class);
        if let Some(device) = find(&mut devices, node.container()) {
            device.keyboards += usize::from(class.as_deref() == Some("Keyboard"));
            device.mice += usize::from(class.as_deref() == Some("Mouse"));
        }
    }
    devices.into_iter().map(|(_, device)| device).collect()
}

fn find(
    devices: &mut [(ContainerId, Peripheral)],
    container: Option<ContainerId>,
) -> Option<&mut Peripheral> {
    devices
        .iter_mut()
        .find(|(known, _)| Some(*known) == container)
        .map(|(_, device)| device)
}

/// Whether the Bluetooth Classic device in `container` is connected. Returns
/// `None` if Windows does not say. The HID nodes of a device can have an old
/// answer, so this asks the node of the device itself.
pub(crate) fn is_connected(container: ContainerId) -> Option<bool> {
    nodes(w!("BTHENUM"))
        .filter(|(id, _)| id.starts_with(CLASSIC_DEVICE))
        .map(|(_, node)| node)
        .find(|node| node.container() == Some(container))
        .and_then(connection)
}

fn connection(device: DevNode) -> Option<bool> {
    device
        .property(&IS_CONNECTED, DEVPROP_TYPE_BOOLEAN)
        .map(|[flag]| flag != 0)
}

/// Returns every device that `enumerator` lists, with its ID in lowercase.
fn nodes(enumerator: PCWSTR) -> impl Iterator<Item = (String, DevNode)> {
    let ids = instance_ids(enumerator);
    let nodes: Vec<_> = ids
        .split_inclusive(|unit| *unit == 0)
        .filter_map(|id| {
            let node = DevNode::locate(id)?;
            Some((String::from_utf16_lossy(id).to_ascii_lowercase(), node))
        })
        .collect();
    nodes.into_iter()
}

/// Returns the instance ID of every device that `enumerator` lists, each ending
/// with NUL.
fn instance_ids(enumerator: PCWSTR) -> Vec<u16> {
    const FLAGS: u32 = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    // A device can arrive between the two calls. If that happens twice, the
    // next scan finds it.
    for _ in 0..2 {
        let mut length = 0;
        // SAFETY: every caller passes a string that ends with NUL, and `length` is writable.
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
