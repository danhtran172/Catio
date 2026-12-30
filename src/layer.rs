//! A window without a frame that is exactly as opaque as what is painted in it. Clicks fall through where there is nothing.
use crate::pen::{Pen, Studio};
use crate::sheet::target_props;
use std::cell::Cell;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

thread_local! {
    /// The main screen. Nothing is shown outside of it, not even the tip of a tail.
    static SCREEN: Cell<RECT> = const { Cell::new(RECT { left: i32::MIN / 4, top: i32::MIN / 4, right: i32::MAX / 4, bottom: i32::MAX / 4 }) };
}
pub fn stay_in(screen: RECT) {
    SCREEN.set(screen);
}
/// What of a window at `x`, `y` lies on the screen: where, how large, and how far into its picture that begins.
fn cut(x: i32, y: i32, w: i32, h: i32, s: RECT) -> Option<(POINT, SIZE, POINT)> {
    let (x0, y0, x1, y1) = (x.max(s.left), y.max(s.top), (x + w).min(s.right), (y + h).min(s.bottom));
    (x1 > x0 && y1 > y0).then_some((POINT { x: x0, y: y0 }, SIZE { cx: x1 - x0, cy: y1 - y0 }, POINT { x: x0 - x, y: y0 - y }))
}

pub struct Layer {
    pub hwnd: HWND,
    studio: Rc<Studio>,
    dc: HDC,
    bitmap: HBITMAP,
    was: HGDIOBJ,
    size: (i32, i32),
    rt: ID2D1DCRenderTarget,
    shown: bool,
    /// Clicks go to what is behind it, also those of other programs.
    through: bool,
    /// How much of it can be seen, up to 1.
    pub solid: f32,
}
impl Layer {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, name: PCWSTR) -> Result<Layer> {
        unsafe {
            let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class, name, WS_POPUP, 0, 0, 1, 1, None, None, None, None)?;
            let rt = studio.factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, ..target_props(D2D1_ALPHA_MODE_PREMULTIPLIED) })?;
            Ok(Layer { hwnd, studio: studio.clone(), dc: CreateCompatibleDC(None), bitmap: HBITMAP::default(), was: HGDIOBJ::default(), size: (0, 0), rt, shown: false, through: false, solid: 1.0 })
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
            self.bitmap = new;
            // Once for every size: it stays like that from picture to picture.
            self.size = (0, 0);
            self.rt.BindDC(self.dc, &RECT { left: 0, top: 0, right: w, bottom: h })?;
            self.size = (w, h);
        }
        Ok(())
    }
    /// Paint and put it there, in one go.
    pub fn show(&mut self, x: i32, y: i32, w: i32, h: i32, draw: impl FnOnce(&Pen)) -> Result<()> {
        let Some((at, size, from)) = cut(x, y, w, h, SCREEN.get()) else {
            self.hide();
            return Ok(());
        };
        self.fit(w, h)?;
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F::default()));
            draw(&Pen::new(&self.studio, &self.rt, 1.0));
            if let Err(e) = self.rt.EndDraw(None, None) {
                // From the beginning, the next time.
                self.size = (0, 0);
                return Err(e);
            }
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (self.solid.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.hwnd, None, Some(&at), Some(&size), Some(self.dc), Some(&from), COLORREF(0), Some(&blend), ULW_ALPHA)?;
            if !self.shown {
                self.shown = true;
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        Ok(())
    }
    pub fn let_through(&mut self, on: bool) {
        if std::mem::replace(&mut self.through, on) == on {
            return;
        }
        unsafe {
            let was = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let bit = WS_EX_TRANSPARENT.0 as isize;
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, if on { was | bit } else { was & !bit });
        }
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
    /// Right behind this window.
    pub fn behind(&self, front: HWND) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(front), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_reaches_the_next_screen() {
        let s = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let of = |x, y| cut(x, y, 100, 80, s).map(|(a, b, c)| (a.x, a.y, b.cx, b.cy, c.x, c.y));
        assert_eq!(of(500, 900), Some((500, 900, 100, 80, 0, 0)));
        assert_eq!(of(1880, 1040), Some((1880, 1040, 40, 40, 0, 0)));
        assert_eq!(of(-30, -20), Some((0, 0, 70, 60, 30, 20)));
        assert_eq!(of(1920, 500), None);
        assert_eq!(of(-100, 500), None);
    }
}
