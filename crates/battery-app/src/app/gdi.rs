//! Draws with the Windows graphics functions.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, AlphaBlend, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateBitmap,
    CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT,
    DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, EndPaint, FW_NORMAL, FillRect,
    GetTextExtentPoint32W, HBITMAP, HDC, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS, PAINTSTRUCT, SRCCOPY,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO,
};
use windows_sys::core::{PCWSTR, w};

use super::appearance;
use crate::drawing::panel::{Align, Area, Face, Item};
use crate::drawing::{Color, Image};

/// A bitmap that is deleted when dropped.
pub(super) struct Bitmap(HBITMAP);

impl Bitmap {
    /// Creates a bitmap from rows that start at the top.
    fn new(width: usize, height: usize, bgra: &[u8]) -> Option<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).ok()?,
                biWidth: i32::try_from(width).ok()?,
                // Negative means that the first row is the top one.
                biHeight: -i32::try_from(height).ok()?,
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
        assert_eq!(bgra.len(), width * height * 4, "four bytes per pixel");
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
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: this owns the bitmap, and nothing uses it any more.
        unsafe { DeleteObject(self.0) };
    }
}

/// An icon that is destroyed when dropped.
pub(super) struct Icon(HICON);

impl Icon {
    pub(super) fn new(image: &Image) -> Option<Self> {
        let color = Bitmap::new(image.width, image.height, &image.to_icon_bytes())?;
        let mask = Bitmap::mask(image.width)?;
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

struct Font(HFONT);

impl Font {
    fn new(family: PCWSTR, pixels: i32) -> Self {
        // SAFETY: the name is a static string that ends with NUL. Windows uses
        // another font if there is none with this name.
        Self(unsafe {
            CreateFontW(
                // Negative means the height of an em, without the space above.
                -pixels,
                0,
                0,
                0,
                FW_NORMAL.cast_signed(),
                0,
                0,
                0,
                DEFAULT_CHARSET.into(),
                OUT_DEFAULT_PRECIS.into(),
                CLIP_DEFAULT_PRECIS.into(),
                CLEARTYPE_QUALITY.into(),
                0,
                family,
            )
        })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: this owns the font, and no device context uses it any more.
        unsafe { DeleteObject(self.0) };
    }
}

/// The fonts of the panel at one display scale, in the order of [`Face::ALL`].
pub(super) struct Fonts([Font; Face::ALL.len()]);

impl Fonts {
    /// `scale` converts units to pixels.
    pub(super) fn new(scale: impl Fn(i32) -> i32) -> Self {
        let is_windows_11 = appearance::is_windows_11();
        Self(Face::ALL.map(|face| {
            let family = match face {
                Face::Name | Face::Detail if is_windows_11 => w!("Segoe UI Variable Text"),
                Face::Title if is_windows_11 => w!("Segoe UI Variable Text Semibold"),
                Face::Name | Face::Detail => w!("Segoe UI"),
                // Windows cuts the names of fonts after 31 characters.
                Face::Value if is_windows_11 => w!("Segoe UI Variable Display Semib"),
                Face::Title | Face::Value => w!("Segoe UI Semibold"),
                Face::Device | Face::Symbol | Face::Chevron if is_windows_11 => {
                    w!("Segoe Fluent Icons")
                }
                Face::Device | Face::Symbol | Face::Chevron => w!("Segoe MDL2 Assets"),
            };
            Font::new(family, scale(face.size()))
        }))
    }

    fn get(&self, face: Face) -> HFONT {
        let position = Face::ALL.iter().position(|known| *known == face);
        self.0[position.expect("every face is listed")].0
    }
}

/// Answers `WM_PAINT`. It draws everything into a bitmap first, so that nothing
/// flickers.
pub(super) fn paint(window: HWND, size: Area, fonts: &Fonts, items: &[Item]) {
    let mut paint = PAINTSTRUCT::default();
    // SAFETY: the window belongs to this thread, and `paint` is writable.
    let screen = unsafe { BeginPaint(window, &raw mut paint) };
    if let Some(memory) = Memory::new(screen) {
        // SAFETY: the context is valid until `EndPaint`.
        let bitmap = Bitmap(unsafe { CreateCompatibleBitmap(screen, size.width, size.height) });
        let selected = memory.select(bitmap.0);
        for item in items {
            memory.draw(item, fonts);
        }
        // SAFETY: both contexts are valid, and the bitmap has this size.
        unsafe {
            BitBlt(
                screen,
                0,
                0,
                size.width,
                size.height,
                memory.0,
                0,
                0,
                SRCCOPY,
            )
        };
        drop(selected);
    }
    // SAFETY: ends what `BeginPaint` started.
    unsafe { EndPaint(window, &raw const paint) };
}

/// A device context that draws into the selected bitmap.
struct Memory(HDC);

impl Memory {
    fn new(screen: HDC) -> Option<Self> {
        // SAFETY: Windows checks the context.
        let context = unsafe { CreateCompatibleDC(screen) };
        (!context.is_null()).then_some(Self(context))
    }

    /// Uses a bitmap or a font until the result is dropped.
    fn select(&self, object: HGDIOBJ) -> Selected<'_> {
        // SAFETY: the caller keeps the object alive longer than the result.
        let previous = unsafe { SelectObject(self.0, object) };
        Selected {
            memory: self,
            previous,
        }
    }

    fn draw(&self, item: &Item, fonts: &Fonts) {
        match item {
            Item::Fill(area, color) => self.fill(*area, *color),
            Item::Picture { left, top, image } => self.picture(*left, *top, image),
            Item::Text {
                area,
                face,
                align,
                color,
                text,
                mark,
            } => {
                let _font = self.select(fonts.get(*face));
                let text: Vec<u16> = text.encode_utf16().collect();
                self.text(*area, *align, *color, &text);
                if let Some(mark) = mark {
                    self.mark(*area, &text, mark);
                }
            }
        }
    }

    fn fill(&self, area: Area, color: Color) {
        // SAFETY: takes only a number.
        let brush = unsafe { CreateSolidBrush(color.to_colorref()) };
        let bounds = to_rect(area);
        // SAFETY: the context and the brush are valid.
        unsafe { FillRect(self.0, &raw const bounds, brush) };
        // SAFETY: the brush was created above, and nothing uses it.
        unsafe { DeleteObject(brush) };
    }

    fn text(&self, area: Area, align: Align, color: Color, text: &[u16]) {
        // SAFETY: the context is valid.
        unsafe { SetTextColor(self.0, color.to_colorref()) };
        // SAFETY: the context is valid.
        unsafe { SetBkMode(self.0, TRANSPARENT.cast_signed()) };
        let align = match align {
            Align::Left => DT_LEFT,
            Align::Center => DT_CENTER,
            Align::Right => DT_RIGHT,
        };
        let format = align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS;
        let mut bounds = to_rect(area);
        // SAFETY: the text has the given length, and without `DT_MODIFYSTRING`,
        // Windows does not change it.
        unsafe {
            DrawTextW(
                self.0,
                text.as_ptr(),
                text.len().try_into().unwrap_or(0),
                &raw mut bounds,
                format,
            )
        };
    }

    /// Puts a picture in front of text that is aligned to the right.
    fn mark(&self, area: Area, text: &[u16], mark: &Image) {
        let mut size = SIZE::default();
        // SAFETY: the text has the given length, and `size` is writable.
        unsafe {
            GetTextExtentPoint32W(
                self.0,
                text.as_ptr(),
                text.len().try_into().unwrap_or(0),
                &raw mut size,
            )
        };
        let (width, height) = dimensions(mark);
        let gap = width * 2 / 3;
        self.picture(
            area.right() - size.cx - gap - width,
            area.top + (area.height - height) / 2,
            mark,
        );
    }

    fn picture(&self, left: i32, top: i32, image: &Image) {
        let (width, height) = dimensions(image);
        let bytes = image.to_premultiplied_bytes();
        let (Some(bitmap), Some(source)) = (
            Bitmap::new(image.width, image.height, &bytes),
            Self::new(self.0),
        ) else {
            return;
        };
        let _bitmap = source.select(bitmap.0);
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER.try_into().unwrap_or(0),
            BlendFlags: 0,
            SourceConstantAlpha: u8::MAX,
            AlphaFormat: AC_SRC_ALPHA.try_into().unwrap_or(0),
        };
        // SAFETY: both contexts are valid, and the bitmap has this size.
        unsafe {
            AlphaBlend(
                self.0, left, top, width, height, source.0, 0, 0, width, height, blend,
            )
        };
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: this owns the context.
        unsafe { DeleteDC(self.0) };
    }
}

/// Puts the previous object back when dropped. Windows does not delete a
/// selected object.
struct Selected<'a> {
    memory: &'a Memory,
    previous: HGDIOBJ,
}

impl Drop for Selected<'_> {
    fn drop(&mut self) {
        // SAFETY: the context is valid, and the object came from it.
        unsafe { SelectObject(self.memory.0, self.previous) };
    }
}

fn dimensions(image: &Image) -> (i32, i32) {
    let pixels = |length: usize| i32::try_from(length).unwrap_or(0);
    (pixels(image.width), pixels(image.height))
}

fn to_rect(area: Area) -> RECT {
    RECT {
        left: area.left,
        top: area.top,
        right: area.right(),
        bottom: area.bottom(),
    }
}
