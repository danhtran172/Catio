//! A window without a frame that is exactly as opaque as what is painted in it. Clicks fall through where there is nothing.
use crate::pen::{Pen, Studio};
use crate::sheet::target_props;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Layer {
    pub hwnd: HWND,
    studio: Rc<Studio>,
    dc: HDC,
    bitmap: HBITMAP,
    was: HGDIOBJ,
    size: (i32, i32),
    rt: ID2D1DCRenderTarget,
    shown: bool,
}
impl Layer {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, name: PCWSTR) -> Result<Layer> {
        unsafe {
            let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class, name, WS_POPUP, 0, 0, 1, 1, None, None, None, None)?;
            let rt = studio.factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, ..target_props(D2D1_ALPHA_MODE_PREMULTIPLIED) })?;
            Ok(Layer { hwnd, studio: studio.clone(), dc: CreateCompatibleDC(None), bitmap: HBITMAP::default(), was: HGDIOBJ::default(), size: (0, 0), rt, shown: false })
        }
    }
    fn fit(&mut self, w: i32, h: i32) -> Result<()> {
        if self.size == (w, h) {
            return Ok(());
        }
        unsafe {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let new = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let old = SelectObject(self.dc, new.into());
            if self.bitmap.is_invalid() {
                self.was = old;
            } else {
                let _ = DeleteObject(self.bitmap.into());
            }
            (self.bitmap, self.size) = (new, (w, h));
        }
        Ok(())
    }
    /// Paint and put it there, in one go.
    pub fn show(&mut self, x: i32, y: i32, w: i32, h: i32, draw: impl FnOnce(&Pen)) -> Result<()> {
        self.fit(w, h)?;
        unsafe {
            self.rt.BindDC(self.dc, &RECT { left: 0, top: 0, right: w, bottom: h })?;
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F::default()));
            draw(&Pen::new(&self.studio, &self.rt, 1.0));
            self.rt.EndDraw(None, None)?;
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.hwnd, None, Some(&POINT { x, y }), Some(&SIZE { cx: w, cy: h }), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA)?;
            if !self.shown {
                self.shown = true;
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        Ok(())
    }
    pub fn hide(&mut self) {
        if std::mem::take(&mut self.shown) {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }
    pub fn raise(&self) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.was);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
