//! Device nodes and their properties, which Windows answers without opening the
//! device.

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_Parent, CM_Locate_DevNodeW, CR_SUCCESS,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_ContainerId, DEVPROP_TYPE_GUID, DEVPROP_TYPE_STRING, DEVPROPTYPE,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;

use crate::hid::ContainerId;

/// A device in the Windows device tree.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct DevNode(u32);

impl DevNode {
    /// Finds a connected device by its instance ID, which must end with NUL.
    pub(crate) fn locate(instance_id: &[u16]) -> Option<Self> {
        if instance_id.last() != Some(&0) {
            return None;
        }
        let mut node = 0;
        // SAFETY: the ID ends with NUL, and `node` is writable.
        let result = unsafe { CM_Locate_DevNodeW(&raw mut node, instance_id.as_ptr(), 0) };
        (result == CR_SUCCESS).then_some(Self(node))
    }

    pub(crate) fn parent(self) -> Option<Self> {
        let mut parent = 0;
        // SAFETY: `parent` is writable, and Windows validates the node.
        let result = unsafe { CM_Get_Parent(&raw mut parent, self.0, 0) };
        (result == CR_SUCCESS).then_some(Self(parent))
    }

    /// Reads a property of `SIZE` bytes. Returns `None` if the device does not
    /// have it, or has it with another type or size.
    pub(crate) fn property<const SIZE: usize>(
        self,
        key: &DEVPROPKEY,
        expected: DEVPROPTYPE,
    ) -> Option<[u8; SIZE]> {
        let mut value = [0; SIZE];
        (self.read(key, expected, &mut value)? == SIZE).then_some(value)
    }

    /// Reads a text property. Returns `None` if it is missing or very long.
    pub(crate) fn text(self, key: &DEVPROPKEY) -> Option<String> {
        const LONGEST: usize = 256;
        let mut bytes = [0; LONGEST * size_of::<u16>()];
        let size = self.read(key, DEVPROP_TYPE_STRING, &mut bytes)?;
        let text = String::from_utf16le_lossy(bytes.get(..size)?);
        Some(text.trim_end_matches('\0').to_owned())
    }

    /// The physical device that the node belongs to.
    pub(crate) fn container(self) -> Option<ContainerId> {
        self.property(&DEVPKEY_Device_ContainerId, DEVPROP_TYPE_GUID)
            .filter(|id| *id != [0; 16])
    }

    /// Returns the size of the property in bytes.
    fn read(self, key: &DEVPROPKEY, expected: DEVPROPTYPE, value: &mut [u8]) -> Option<usize> {
        let mut size = u32::try_from(value.len()).ok()?;
        let mut kind = 0;
        // SAFETY: `value` has `size` writable bytes.
        let result = unsafe {
            CM_Get_DevNode_PropertyW(
                self.0,
                key,
                &raw mut kind,
                value.as_mut_ptr(),
                &raw mut size,
                0,
            )
        };
        (result == CR_SUCCESS && kind == expected).then_some(size as usize)
    }
}
