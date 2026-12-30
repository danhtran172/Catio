//! Drawing with Direct2D: filled shapes, soft lines, text. The same code paints the cat on the desktop,
//! the window with the breeds and the pictures for the README.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_numerics::{Matrix3x2, Vector2};

pub type P = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink(pub u32, pub f32);
pub const fn ink(rgb: u32) -> Ink {
    Ink(rgb, 1.0)
}
impl Ink {
    pub const fn a(self, a: f32) -> Ink {
        Ink(self.0, a)
    }
    fn d2d(self) -> D2D1_COLOR_F {
        let c = |s: u32| (self.0 >> s & 255) as f32 / 255.0;
        D2D1_COLOR_F { r: c(16), g: c(8), b: c(0), a: self.1 }
    }
}
fn v(p: P) -> Vector2 {
    Vector2 { X: p.0, Y: p.1 }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align {
    Left,
    Right,
    Center,
    /// In the middle, but from the top down.
    Below,
}

type FormatKey = (&'static str, u32, u16, Align);

/// What does not depend on where the drawing goes.
pub struct Studio {
    pub factory: ID2D1Factory,
    write: IDWriteFactory,
    round: ID2D1StrokeStyle,
    formats: RefCell<HashMap<FormatKey, IDWriteTextFormat>>,
}
impl Studio {
    pub fn new() -> Result<Rc<Studio>> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let style = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0, ..Default::default() };
            let round = factory.CreateStrokeStyle(&style, None)?;
            Ok(Rc::new(Studio { factory, write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?, round, formats: RefCell::default() }))
        }
    }
    /// How wide and how high this will be, if no line may be wider than `most`.
    pub fn measure(&self, s: &str, font: &'static str, size: f32, weight: u16, most: f32) -> (f32, f32) {
        let s: Vec<u16> = s.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        let of = |f: IDWriteTextFormat| unsafe { self.write.CreateTextLayout(&s, &f, most, 1000.0)?.GetMetrics(&mut m) };
        let _ = self.format(font, size, weight, Align::Left).and_then(of);
        (m.widthIncludingTrailingWhitespace, m.height)
    }
    fn format(&self, font: &'static str, size: f32, weight: u16, align: Align) -> Result<IDWriteTextFormat> {
        let key = (font, (size * 8.0) as u32, weight, align);
        if let Some(f) = self.formats.borrow().get(&key) {
            return Ok(f.clone());
        }
        unsafe {
            let f = self.write.CreateTextFormat(&HSTRING::from(font), None, DWRITE_FONT_WEIGHT(weight as i32), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
            f.SetTextAlignment(match align {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
                Align::Center | Align::Below => DWRITE_TEXT_ALIGNMENT_CENTER,
            })?;
            f.SetParagraphAlignment(if align == Align::Below { DWRITE_PARAGRAPH_ALIGNMENT_NEAR } else { DWRITE_PARAGRAPH_ALIGNMENT_CENTER })?;
            self.formats.borrow_mut().insert(key, f.clone());
            Ok(f)
        }
    }
}

pub struct Pen<'a> {
    pub studio: &'a Studio,
    pub rt: &'a ID2D1RenderTarget,
    at: Cell<Matrix3x2>,
}
impl<'a> Pen<'a> {
    pub fn new(studio: &'a Studio, rt: &'a ID2D1RenderTarget, scale: f32) -> Pen<'a> {
        let p = Pen { studio, rt, at: Cell::new(Matrix3x2::scale(scale, scale)) };
        unsafe { rt.SetTransform(&p.at.get()) };
        p
    }
    /// Draw something moved, turned or resized.
    pub fn with(&self, m: Matrix3x2, f: impl FnOnce(&Pen)) {
        let was = self.at.get();
        self.at.set(m * was);
        unsafe { self.rt.SetTransform(&self.at.get()) };
        f(self);
        self.at.set(was);
        unsafe { self.rt.SetTransform(&was) };
    }
    pub fn at(&self, x: f32, y: f32, scale: f32, f: impl FnOnce(&Pen)) {
        self.with(Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: x, M32: y }, f);
    }
    /// Nothing of this is seen outside of `r`.
    pub fn within(&self, r: Box2, f: impl FnOnce(&Pen)) {
        unsafe { self.rt.PushAxisAlignedClip(&r.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        f(self);
        unsafe { self.rt.PopAxisAlignedClip() };
    }
    fn brush(&self, c: Ink) -> Option<ID2D1SolidColorBrush> {
        unsafe { self.rt.CreateSolidColorBrush(&c.d2d(), None).ok() }
    }
    fn path(&self, pts: &[P], closed: bool) -> Option<ID2D1PathGeometry> {
        if pts.len() < 2 {
            return None;
        }
        unsafe {
            let g = self.studio.factory.CreatePathGeometry().ok()?;
            let s = g.Open().ok()?;
            s.SetFillMode(D2D1_FILL_MODE_WINDING);
            s.BeginFigure(v(pts[0]), if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            s.AddLines(&pts[1..].iter().map(|p| v(*p)).collect::<Vec<_>>());
            s.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            s.Close().ok()?;
            Some(g)
        }
    }
    pub fn fill(&self, pts: &[P], c: Ink) {
        if let (Some(g), Some(b)) = (self.path(pts, true), self.brush(c)) {
            unsafe { self.rt.FillGeometry(&g, &b, None) }
        }
    }
    /// The outline of a shape, `w` wide, half of it outside.
    pub fn edge(&self, pts: &[P], w: f32, c: Ink) {
        if let (Some(g), Some(b)) = (self.path(pts, true), self.brush(c)) {
            unsafe { self.rt.DrawGeometry(&g, &b, w, &self.studio.round) }
        }
    }
    /// A soft line through these points.
    pub fn line(&self, pts: &[P], w: f32, c: Ink) {
        if let (Some(g), Some(b)) = (self.path(&smooth(pts, 6), false), self.brush(c)) {
            unsafe { self.rt.DrawGeometry(&g, &b, w, &self.studio.round) }
        }
    }
    pub fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, c: Ink) {
        if let Some(b) = self.brush(c) {
            unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: v((x, y)), radiusX: rx, radiusY: ry }, &b) }
        }
    }
    /// Dots to one unit, and where the origin is.
    pub fn place(&self) -> (f32, f32, f32) {
        let m = self.at.get();
        (m.M11, m.M31, m.M32)
    }
    /// Finished dots (premultiplied blue, green, red, alpha), put on the target one to one.
    pub fn dots(&self, x: i32, y: i32, w: usize, h: usize, dots: &[u8]) {
        if dots.len() < w * h * 4 || w * h == 0 {
            return;
        }
        let how = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
        let to = bx(x as f32, y as f32, w as f32, h as f32).d2d();
        unsafe {
            let Ok(b) = self.rt.CreateBitmap(D2D_SIZE_U { width: w as u32, height: h as u32 }, Some(dots.as_ptr().cast()), w as u32 * 4, &how) else { return };
            self.rt.SetTransform(&Matrix3x2::identity());
            self.rt.DrawBitmap(&b, Some(&to), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
            self.rt.SetTransform(&self.at.get());
        }
    }
    /// Finished dots to take pieces from.
    pub fn sheet(&self, w: usize, h: usize, dots: &[u8]) -> Option<ID2D1Bitmap> {
        if dots.len() < w * h * 4 || w * h == 0 {
            return None;
        }
        let how = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
        unsafe { self.rt.CreateBitmap(D2D_SIZE_U { width: w as u32, height: h as u32 }, Some(dots.as_ptr().cast()), w as u32 * 4, &how).ok() }
    }
    /// A piece of such a sheet, turned and resized like everything else.
    pub fn piece(&self, sheet: &ID2D1Bitmap, from: Box2, to: Box2, dense: f32) {
        unsafe { self.rt.DrawBitmap(sheet, Some(&to.d2d()), dense, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&from.d2d())) }
    }
    /// An oval that fades to nothing at its edge.
    pub fn haze(&self, x: f32, y: f32, rx: f32, ry: f32, c: Ink) {
        let stop = |at: f32, a: f32| D2D1_GRADIENT_STOP { position: at, color: c.a(c.1 * a).d2d() };
        unsafe {
            let Ok(stops) = self.rt.CreateGradientStopCollection(&[stop(0.0, 1.0), stop(0.45, 0.72), stop(0.75, 0.25), stop(1.0, 0.0)], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let shape = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v((x, y)), gradientOriginOffset: v((0.0, 0.0)), radiusX: rx, radiusY: ry };
            if let Ok(b) = self.rt.CreateRadialGradientBrush(&shape, None, &stops) {
                self.rt.FillEllipse(&D2D1_ELLIPSE { point: v((x, y)), radiusX: rx, radiusY: ry }, &b);
            }
        }
    }
    pub fn round_box(&self, r: Box2, q: f32, c: Ink) {
        if let Some(b) = self.brush(c) {
            unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: q, radiusY: q }, &b) }
        }
    }
    /// From one colour at the top to the other at the bottom.
    pub fn shade(&self, r: Box2, q: f32, a: Ink, b: Ink) {
        let stop = |position, c: Ink| D2D1_GRADIENT_STOP { position, color: c.d2d() };
        unsafe {
            let brush = self
                .rt
                .CreateGradientStopCollection(&[stop(0.0, a), stop(1.0, b)], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
                .and_then(|s| self.rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v((r.x, r.y)), endPoint: v((r.x, r.bottom())) }, None, &s));
            if let Ok(brush) = brush {
                self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: q, radiusY: q }, &brush);
            }
        }
    }
    pub fn round_edge(&self, r: Box2, q: f32, w: f32, c: Ink) {
        if let Some(b) = self.brush(c) {
            unsafe { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: q, radiusY: q }, &b, w, None) }
        }
    }
    #[allow(clippy::too_many_arguments)]
    /// How wide this will be.
    pub fn wide(&self, s: &str, font: &'static str, size: f32, weight: u16) -> f32 {
        self.studio.measure(s, font, size, weight, 4000.0).0
    }
    pub fn text(&self, s: &str, r: Box2, font: &'static str, size: f32, weight: u16, align: Align, c: Ink) {
        let (Ok(f), Some(b)) = (self.studio.format(font, size, weight, align), self.brush(c)) else { return };
        let s: Vec<u16> = s.encode_utf16().collect();
        unsafe { self.rt.DrawText(&s, &f, &r.d2d(), &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, DWRITE_MEASURING_MODE_NATURAL) }
    }
}

/// A rectangle: left, top, width, height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Box2 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub const fn bx(x: f32, y: f32, w: f32, h: f32) -> Box2 {
    Box2 { x, y, w, h }
}
impl Box2 {
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn has(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    fn d2d(self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() }
    }
}

/// A Catmull-Rom curve through the points, `n` steps from one to the next.
pub fn smooth(p: &[P], n: usize) -> Vec<P> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

/// The tight skin around a few circles.
pub fn hull(circles: &[(f32, f32, f32)], n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (c, s) = (a.cos(), a.sin());
            let far = |q: &(f32, f32, f32)| q.0 * c + q.1 * s + q.2;
            let q = circles.iter().copied().max_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or_default();
            (q.0 + q.2 * c, q.1 + q.2 * s)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skin_touches_every_circle() {
        let h = hull(&[(0.0, 0.0, 5.0), (20.0, 0.0, 8.0)], 64);
        let (l, r) = h.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.0), m.1.max(p.0)));
        assert!((l + 5.0).abs() < 0.1 && (r - 28.0).abs() < 0.1, "{l} {r}");
    }
}
