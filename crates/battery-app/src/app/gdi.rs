//! Turns drawings into Windows icons and bitmaps.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HBITMAP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO,
};

use crate::drawing::Image;

/// A bitmap that is deleted when dropped.
pub(super) struct Bitmap(HBITMAP);

impl Bitmap {
    /// For a menu, which wants colors multiplied by alpha.
    pub(super) fn for_menu(image: &Image) -> Option<Self> {
        Self::new(image.side, &image.to_menu_bytes())
    }

    /// Creates a square bitmap from rows that start at the top.
    fn new(side: usize, bgra: &[u8]) -> Option<Self> {
        let length = i32::try_from(side).ok()?;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).ok()?,
                biWidth: length,
                // Negative means that the first row is the top one.
                biHeight: -length,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..BITMAPINFOHEADER::default()
            },
            ..BITMAPINFO::default()
        };
        let mut pixels = null_mut();
        // SAFETY: `info` describes the bitmap, and `pixels` is writable.
        let handle = unsafe {
            CreateDIBSection(
                null_mut(),
                &raw const info,
                DIB_RGB_COLORS,
                &raw mut pixels,
                null_mut(),
                0,
            )
        };
        if handle.is_null() || pixels.is_null() {
            return None;
        }
        let bitmap = Self(handle);
        assert_eq!(bgra.len(), side * side * 4, "four bytes per pixel");
        // SAFETY: the new bitmap has the asserted number of bytes, and nothing
        // else uses it yet.
        unsafe {
            pixels
                .cast::<u8>()
                .copy_from_nonoverlapping(bgra.as_ptr(), bgra.len());
        };
        Some(bitmap)
    }

    /// Creates the mask of an icon. Windows ignores it for an icon with alpha,
    /// but does not accept an icon without one.
    fn mask(side: usize) -> Option<Self> {
        let length = i32::try_from(side).ok()?;
        // Rows of one bit per pixel, padded to 16 bits.
        let bits = vec![0u8; side.div_ceil(16) * 2 * side];
        // SAFETY: `bits` covers the whole bitmap.
        let handle = unsafe { CreateBitmap(length, length, 1, 1, bits.as_ptr().cast()) };
        (!handle.is_null()).then_some(Self(handle))
    }

    pub(super) fn handle(&self) -> HBITMAP {
        self.0
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: this owns the bitmap, and no menu or icon uses it any more.
        unsafe { DeleteObject(self.0) };
    }
}

/// An icon that is destroyed when dropped.
pub(super) struct Icon(HICON);

impl Icon {
    pub(super) fn new(image: &Image) -> Option<Self> {
        let color = Bitmap::new(image.side, &image.to_icon_bytes())?;
        let mask = Bitmap::mask(image.side)?;
        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask.0,
            hbmColor: color.0,
        };
        // SAFETY: both bitmaps are alive. Windows copies them.
        let handle = unsafe { CreateIconIndirect(&raw const info) };
        (!handle.is_null()).then_some(Self(handle))
    }

    pub(super) fn handle(&self) -> HICON {
        self.0
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: this owns the icon.
        unsafe { DestroyIcon(self.0) };
    }
}
