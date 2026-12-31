//! Read Windows device properties without opening the HID collections.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::CR_SUCCESS;

// Multiple top-level HID collections can belong to a single receiver.
// Resolve the container only for matching paths. If the driver exposes no
// container, keep that path separate instead of merging unrelated devices.
fn devnode(path: &[u16]) -> Option<u32> {
    use windows_sys::Win32::Devices::{
        DeviceAndDriverInstallation::{
            CM_Get_Device_Interface_PropertyW, CM_Locate_DevNodeW, MAX_DEVICE_ID_LEN,
        },
        Properties::{DEVPKEY_Device_InstanceId, DEVPROP_TYPE_STRING},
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
    Some(node)
}

pub(super) fn container(path: &[u16]) -> Option<[u8; 16]> {
    use windows_sys::Win32::Devices::{
        DeviceAndDriverInstallation::CM_Get_DevNode_PropertyW,
        Properties::{DEVPKEY_Device_ContainerId, DEVPROP_TYPE_GUID},
    };
    let node = devnode(path)?;
    let mut kind = 0;
    let mut id = [0; 16];
    let mut bytes = u32::try_from(id.len()).ok()?;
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

fn parent(node: u32) -> Option<u32> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::CM_Get_Parent;
    let mut parent = 0;
    // SAFETY: the output is writable and Configuration Manager validates the node.
    (unsafe { CM_Get_Parent(&raw mut parent, node, 0) } == CR_SUCCESS).then_some(parent)
}

fn byte_property(
    node: u32,
    key: &windows_sys::Win32::Foundation::DEVPROPKEY,
    expected: u32,
) -> Option<u8> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::CM_Get_DevNode_PropertyW;
    let mut kind = 0;
    let mut value = 0;
    let mut bytes = 1;
    // SAFETY: the buffer holds exactly one byte. Larger properties fail the size check.
    let result = unsafe {
        CM_Get_DevNode_PropertyW(node, key, &raw mut kind, &raw mut value, &raw mut bytes, 0)
    };
    (result == CR_SUCCESS && kind == expected && bytes == 1).then_some(value)
}

pub(crate) fn xbox_batteries(interfaces: &[(String, &[u16])]) -> Vec<crate::drivers::Percentage> {
    use crate::drivers::{Percentage, xbox::bluetooth_gamepad};
    use windows_sys::{
        Win32::{
            Devices::Properties::{DEVPROP_TYPE_BOOLEAN, DEVPROP_TYPE_BYTE},
            Foundation::DEVPROPKEY,
        },
        core::GUID,
    };
    // Windows keeps the battery property on paired devices after disconnect.
    // Only follow live HID gamepads through the HID service to their BLE device.
    const CONNECTED: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29),
        pid: 15,
    };
    const BATTERY: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
        pid: 2,
    };
    let mut seen = std::collections::HashSet::new();
    interfaces
        .iter()
        .filter(|(id, _)| bluetooth_gamepad(id))
        .filter_map(|(_, path)| {
            let node = parent(parent(devnode(path)?)?)?;
            if !seen.insert(node) || byte_property(node, &CONNECTED, DEVPROP_TYPE_BOOLEAN)? == 0 {
                return None;
            }
            Percentage::new(byte_property(node, &BATTERY, DEVPROP_TYPE_BYTE)?)
        })
        .collect()
}
