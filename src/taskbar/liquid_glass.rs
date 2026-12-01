//! Native Rust Apple Dark Liquid Glass refractive rendering engine.
//!
//! Powered by `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` + reusable behind-window
//! `BitBlt(GetDC(0))` + fast 2x-downsampled 3-pass O(1) separable Gaussian blur + analytic SDF
//! optical edge lensing + Apple Dark Smoked Obsidian color grading + dual-arc Fresnel specular rim.
//! Runs on `WS_EX_LAYERED` frameless windows (`DWMNCRP_DISABLED`, `DWMWCP_DONOTROUND`) with
//! ZERO flat Windows 11 DWM box, border, or shadow artifacts.

use std::{
    cell::RefCell,
    ffi::c_void,
    mem::{size_of, zeroed},
    ptr::null_mut,
    slice,
};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SRCCOPY,
        SelectObject,
    },
    UI::WindowsAndMessaging::SetWindowDisplayAffinity,
};

const WDA_NONE_FLAG: u32 = 0x0000_0000;
const WDA_EXCLUDEFROMCAPTURE_FLAG: u32 = 0x0000_0011;
const BLUR_PAD: i32 = 16;
const BLUR_HALF_RADIUS: usize = 4; // 3 passes at 0.5x => ~12px crisp Apple Liquid Glass blur

/// Excludes (or re-includes) a top-level HWND from screen capture (`BitBlt` / DXGI) while keeping
/// it 100% visible on the physical monitor so our refractive glass engine sees the real desktop behind it.
pub unsafe fn set_capture_excluded(hwnd: HWND, excluded: bool) {
    if !hwnd.is_null() {
        let flag = if excluded { WDA_EXCLUDEFROMCAPTURE_FLAG } else { WDA_NONE_FLAG };
        let _ = SetWindowDisplayAffinity(hwnd, flag);
    }
}

/// Reusable scratch GDI DIB + blur workspace (thread-local on the UI thread -> zero per-frame heap churn).
struct ScratchEngine {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    cap_w: i32,
    cap_h: i32,
    bw: usize,
    bh: usize,
    buf_a: Vec<u32>,
    buf_b: Vec<u32>,
    valid: bool,
}

impl Default for ScratchEngine {
    fn default() -> Self {
        Self {
            dc: null_mut(),
            bmp: null_mut(),
            old: null_mut(),
            bits: null_mut(),
            cap_w: 0,
            cap_h: 0,
            bw: 0,
            bh: 0,
            buf_a: Vec::new(),
            buf_b: Vec::new(),
            valid: false,
        }
    }
}

impl Drop for ScratchEngine {
    fn drop(&mut self) {
        unsafe {
            self.release_gdi();
        }
    }
}

impl ScratchEngine {
    unsafe fn release_gdi(&mut self) {
        if !self.dc.is_null() {
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
                self.old = null_mut();
            }
            if !self.bmp.is_null() {
                DeleteObject(self.bmp as HGDIOBJ);
                self.bmp = null_mut();
            }
            DeleteDC(self.dc);
            self.dc = null_mut();
        }
        self.bits = null_mut();
        self.cap_w = 0;
        self.cap_h = 0;
    }

    unsafe fn ensure_cap(&mut self, w: i32, h: i32) -> bool {
        let (w, h) = (w.max(4), h.max(4));
        if !self.dc.is_null() && !self.bmp.is_null() && self.cap_w >= w && self.cap_h >= h {
            return true;
        }
        // Grow cleanly with slight headroom to avoid reallocating on small dynamic resizes
        let alloc_w = w.max(self.cap_w).max(64);
        let alloc_h = h.max(self.cap_h).max(64);
        self.release_gdi();
        let sdc = GetDC(null_mut());
        if sdc.is_null() {
            return false;
        }
        let dc = CreateCompatibleDC(sdc);
        if dc.is_null() {
            ReleaseDC(null_mut(), sdc);
            return false;
        }
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = alloc_w;
        bi.bmiHeader.biHeight = -alloc_h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        ReleaseDC(null_mut(), sdc);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(dc);
            return false;
        }
        let old = SelectObject(dc, bmp as HGDIOBJ);
        self.dc = dc;
        self.bmp = bmp;
        self.old = old;
        self.bits = bits as *mut u32;
        self.cap_w = alloc_w;
        self.cap_h = alloc_h;
        true
    }

    /// Captures `(screen_x - BLUR_PAD, screen_y - BLUR_PAD, w + 2*BLUR_PAD, h + 2*BLUR_PAD)`
    /// and computes a fast sampled 64-bit content hash (without running blur yet!).
    unsafe fn capture_region(&mut self, screen_x: i32, screen_y: i32, w: i32, h: i32) -> Option<u64> {
        let cw = w + BLUR_PAD * 2;
        let ch = h + BLUR_PAD * 2;
        if !self.ensure_cap(cw, ch) {
            self.valid = false;
            return None;
        }
        let sdc = GetDC(null_mut());
        if sdc.is_null() {
            self.valid = false;
            return None;
        }
        let ok = BitBlt(
            self.dc,
            0,
            0,
            cw,
            ch,
            sdc,
            screen_x - BLUR_PAD,
            screen_y - BLUR_PAD,
            SRCCOPY,
        ) != 0;
        ReleaseDC(null_mut(), sdc);
        if !ok {
            self.valid = false;
            return None;
        }

        // Fast sampled FNV-1a hash across the captured region to skip idle repaints
        let stride = self.cap_w as usize;
        let pixels = slice::from_raw_parts(self.bits, stride * self.cap_h as usize);
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let step_y = (ch as usize / 12).max(2);
        let step_x = (cw as usize / 20).max(4);
        let mut y = 0usize;
        while y < ch as usize {
            let row = y * stride;
            let mut x = 0usize;
            while x < cw as usize {
                let p = (pixels[row + x] & 0x00FF_FFFF) as u64;
                hash ^= p;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                x += step_x;
            }
            y += step_y;
        }
        Some(hash)
    }

    unsafe fn run_blur(&mut self, w: i32, h: i32) {
        let cw = (w + BLUR_PAD * 2) as usize;
        let ch = (h + BLUR_PAD * 2) as usize;
        let bw = cw.div_ceil(2);
        let bh = ch.div_ceil(2);
        let need = bw * bh;
        if self.buf_a.len() < need {
            self.buf_a.resize(need, 0);
            self.buf_b.resize(need, 0);
        }
        self.bw = bw;
        self.bh = bh;

        let stride = self.cap_w as usize;
        let src = slice::from_raw_parts(self.bits, stride * self.cap_h as usize);
        for by in 0..bh {
            let sy0 = (by * 2).min(ch - 1);
            let sy1 = (sy0 + 1).min(ch - 1);
            let row0 = sy0 * stride;
            let row1 = sy1 * stride;
            let drow = by * bw;
            for bx in 0..bw {
                let sx0 = (bx * 2).min(cw - 1);
                let sx1 = (sx0 + 1).min(cw - 1);
                let p0 = src[row0 + sx0];
                let p1 = src[row0 + sx1];
                let p2 = src[row1 + sx0];
                let p3 = src[row1 + sx1];
                let r = (((p0 >> 16) & 0xFF) + ((p1 >> 16) & 0xFF) + ((p2 >> 16) & 0xFF) + ((p3 >> 16) & 0xFF) + 2) >> 2;
                let g = (((p0 >> 8) & 0xFF) + ((p1 >> 8) & 0xFF) + ((p2 >> 8) & 0xFF) + ((p3 >> 8) & 0xFF) + 2) >> 2;
                let b = ((p0 & 0xFF) + (p1 & 0xFF) + (p2 & 0xFF) + (p3 & 0xFF) + 2) >> 2;
                self.buf_a[drow + bx] = (r << 16) | (g << 8) | b;
            }
        }

        let r = BLUR_HALF_RADIUS.min(bw.saturating_sub(1)).min(bh.saturating_sub(1));
        if r > 0 {
            for _ in 0..3 {
                box_blur_h(&self.buf_a[..need], &mut self.buf_b[..need], bw, bh, r);
                box_blur_v(&self.buf_b[..need], &mut self.buf_a[..need], bw, bh, r);
            }
        }
        self.valid = true;
    }

    #[inline]
    fn sample_bilinear(&self, gx: f32, gy: f32) -> u32 {
        let fx = (gx + BLUR_PAD as f32) * 0.5 - 0.25;
        let fy = (gy + BLUR_PAD as f32) * 0.5 - 0.25;
        let max_x = self.bw.saturating_sub(1) as isize;
        let max_y = self.bh.saturating_sub(1) as isize;
        let x0 = (fx.floor() as isize).clamp(0, max_x) as usize;
        let y0 = (fy.floor() as isize).clamp(0, max_y) as usize;
        let x1 = (x0 + 1).min(self.bw - 1);
        let y1 = (y0 + 1).min(self.bh - 1);
        let tx = ((fx - fx.floor()).clamp(0.0, 1.0) * 256.0) as u32;
        let ty = ((fy - fy.floor()).clamp(0.0, 1.0) * 256.0) as u32;
        let itx = 256 - tx;
        let ity = 256 - ty;

        let c00 = self.buf_a[y0 * self.bw + x0];
        let c10 = self.buf_a[y0 * self.bw + x1];
        let c01 = self.buf_a[y1 * self.bw + x0];
        let c11 = self.buf_a[y1 * self.bw + x1];

        let w00 = itx * ity;
        let w10 = tx * ity;
        let w01 = itx * ty;
        let w11 = tx * ty;

        let r = (((c00 >> 16) & 0xFF) * w00
            + ((c10 >> 16) & 0xFF) * w10
            + ((c01 >> 16) & 0xFF) * w01
            + ((c11 >> 16) & 0xFF) * w11
            + 32768)
            >> 16;
        let g = (((c00 >> 8) & 0xFF) * w00
            + ((c10 >> 8) & 0xFF) * w10
            + ((c01 >> 8) & 0xFF) * w01
            + ((c11 >> 8) & 0xFF) * w11
            + 32768)
            >> 16;
        let b = ((c00 & 0xFF) * w00
            + (c10 & 0xFF) * w10
            + (c01 & 0xFF) * w01
            + (c11 & 0xFF) * w11
            + 32768)
            >> 16;
        (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
    }
}

thread_local! {
    static SCRATCH: RefCell<ScratchEngine> = RefCell::new(ScratchEngine::default());
}

/// Samples the live desktop region behind `(screen_x, screen_y, w, h)` and returns a fast content
/// hash so periodic refraction sweeps can skip idle surfaces with near-zero CPU overhead.
pub unsafe fn probe_backdrop_hash(screen_x: i32, screen_y: i32, w: i32, h: i32) -> Option<u64> {
    if w <= 0 || h <= 0 {
        return None;
    }
    SCRATCH.with(|cell| cell.borrow_mut().capture_region(screen_x, screen_y, w, h))
}

/// Renders an authentic **Apple Dark Liquid Glass** curved capsule/panel into `dst` (premultiplied
/// 32-bit ARGB, size `dst_w x dst_h`) covering local rect `(rx, ry, rw, rh)` corresponding to
/// physical screen rect `(screen_x + rx, screen_y + ry, rw, rh)`.
///
/// Returns `Some(backdrop_hash)` when live desktop refraction succeeded, or `None` if fallback
/// smoked dark glass was rendered (e.g. non-interactive headless smoke-test session).
#[allow(clippy::too_many_arguments)]
pub unsafe fn render_dark_liquid_glass(
    dst: &mut [u32],
    dst_w: i32,
    dst_h: i32,
    rx: i32,
    ry: i32,
    rw: i32,
    rh: i32,
    rad: f32,
    screen_x: i32,
    screen_y: i32,
    alpha_mul: f32,
) -> Option<u64> {
    if dst_w <= 0 || dst_h <= 0 || rw <= 2 || rh <= 2 || alpha_mul <= 0.005 {
        return None;
    }
    let alpha_mul = alpha_mul.clamp(0.0, 1.0);
    let cap_x = screen_x + rx;
    let cap_y = screen_y + ry;

    SCRATCH.with(|cell| {
        let mut eng = cell.borrow_mut();
        let hash_opt = eng.capture_region(cap_x, cap_y, rw, rh);
        if hash_opt.is_some() {
            eng.run_blur(rw, rh);
        }
        let has_live = hash_opt.is_some() && eng.valid;

        let hw = rw as f32 * 0.5;
        let hh = rh as f32 * 0.5;
        // Apple Liquid Glass generous curvature: sleek capsule on thin bars, sculpted curve on flyouts
        let liquid_rad = if rh <= 64 {
            rad.max((rh as f32 * 0.42).min(18.0))
        } else {
            rad.max(15.0)
        }
        .clamp(2.0, hw.min(hh) - 0.5);

        let cx = rx as f32 + hw;
        let cy = ry as f32 + hh;
        let bx = (hw - liquid_rad).max(0.0);
        let by = (hh - liquid_rad).max(0.0);
        let lens_band = (liquid_rad * 0.72).clamp(6.0, 12.0);
        let is_flyout = rh > 72;

        let x0 = rx.max(0);
        let y0 = ry.max(0);
        let x1 = (rx + rw).min(dst_w);
        let y1 = (ry + rh).min(dst_h);
        let stride = dst_w as usize;

        for yy in y0..y1 {
            let py = yy as f32 + 0.5;
            let ly = (yy - ry) as f32;
            let ny_norm = (ly / rh as f32).clamp(0.0, 1.0);
            let qy = (py - cy).abs() - by;
            let sign_y = if py < cy { -1.0f32 } else { 1.0f32 };
            let row_off = yy as usize * stride;

            // Apple Dark Smoked Obsidian Glass vertical tint gradient (~80% transparent = ~20% tint;
            // ONLY the rounded glass box is translucent — icons & labels stay 100% crisp opaque on top!)
            let (tint_r, tint_g, tint_b, tint_a) = if is_flyout {
                let r = lerp_f(20.0, 9.0, ny_norm);
                let g = lerp_f(24.0, 12.0, ny_norm);
                let b = lerp_f(34.0, 19.0, ny_norm);
                let a = lerp_f(0.18, 0.25, ny_norm);
                (r, g, b, a)
            } else {
                let r = lerp_f(22.0, 9.0, ny_norm);
                let g = lerp_f(27.0, 12.0, ny_norm);
                let b = lerp_f(38.0, 20.0, ny_norm);
                let a = lerp_f(0.16, 0.24, ny_norm);
                (r, g, b, a)
            };
            // Subtle upper curved meniscus reflection (Apple Liquid Glass curved top surface)
            let meniscus = if ly < 14.0 { (1.0 - ly / 14.0).powi(2) * 0.085 } else { 0.0 };

            for xx in x0..x1 {
                let px = xx as f32 + 0.5;
                let lx = (xx - rx) as f32;
                let qx = (px - cx).abs() - bx;
                let sign_x = if px < cx { -1.0f32 } else { 1.0f32 };

                let ox = qx.max(0.0);
                let oy = qy.max(0.0);
                let dist = ox.hypot(oy) + qx.max(qy).min(0.0) - liquid_rad;
                if dist > 0.6 {
                    continue;
                }
                let cov = (0.5 - dist).clamp(0.0, 1.0) * alpha_mul;
                if cov <= 0.002 {
                    continue;
                }

                // Analytic outward surface normal (nx, ny) for optical edge lensing & Fresnel specular rim
                let (nx, ny) = if ox > 0.0 || oy > 0.0 {
                    let inv = 1.0 / ox.hypot(oy).max(1e-4);
                    (ox * inv * sign_x, oy * inv * sign_y)
                } else if qx > qy {
                    (sign_x, 0.0)
                } else {
                    (0.0, sign_y)
                };

                // 1. Sample live Gaussian-blurred behind-window desktop WITH optical edge refraction!
                let (mut r, mut g, mut b, base_alpha) = if has_live {
                    let (sx, sy) = if dist > -lens_band {
                        // Signature Apple Liquid Glass perimeter lensing: gently curves background
                        // inward near the molded glass bevel!
                        let t = (1.0 + dist / lens_band).clamp(0.0, 1.0);
                        let push = t * t * 4.5;
                        (lx - nx * push, ly - ny * push)
                    } else {
                        (lx, ly)
                    };
                    let bg = eng.sample_bilinear(sx, sy);
                    let mut br = ((bg >> 16) & 0xFF) as f32;
                    let mut bg_c = ((bg >> 8) & 0xFF) as f32;
                    let mut bb = (bg & 0xFF) as f32;

                    // Apple Dark Liquid Glass vibrancy (+26% saturation boost so colors glow vividly!)
                    let lum = br * 0.299 + bg_c * 0.587 + bb * 0.114;
                    br = (lum + (br - lum) * 1.26).clamp(0.0, 255.0);
                    bg_c = (lum + (bg_c - lum) * 1.26).clamp(0.0, 255.0);
                    bb = (lum + (bb - lum) * 1.26).clamp(0.0, 255.0);

                    // Smoked dark obsidian glass tint over the vibrant blurred desktop
                    let inv_t = 1.0 - tint_a;
                    let mr = br * inv_t + tint_r * tint_a;
                    let mg = bg_c * inv_t + tint_g * tint_a;
                    let mb = bb * inv_t + tint_b * tint_a;
                    (mr, mg, mb, 1.0f32)
                } else {
                    // Fallback smoked obsidian glass (headless smoke-test)
                    (tint_r, tint_g, tint_b, 0.86f32)
                };

                // 2. Delicate liquid caustic sheen + curved top meniscus highlight
                let diag = (lx * 0.55 + ly * 0.85) / (rw as f32 * 0.55 + rh as f32 * 0.85).max(1.0);
                let caustic = (-((diag - 0.34) * 5.2).powi(2)).exp() * 0.055;
                let sheen = (meniscus + caustic).min(0.16);
                if sheen > 0.002 {
                    let is = 1.0 - sheen;
                    r = r * is + 240.0 * sheen;
                    g = g * is + 247.0 * sheen;
                    b = b * is + 255.0 * sheen;
                }

                // 3. Signature Apple Liquid Glass Dual-Arc Specular Fresnel Rim + outer obsidian hairline
                if dist > -2.0 {
                    // Top-left luminous specular catchlight (peaking around top & upper-left corners)
                    let top_left = (-ny * 0.82 - nx * 0.42).clamp(0.0, 1.0);
                    // Bottom-right subtle icy-blue bounce reflection (signature Apple dual-rim!)
                    let bot_right = (ny * 0.72 + nx * 0.48).clamp(0.0, 1.0);
                    let side_base = 0.14f32;

                    if dist > -0.9 {
                        // Crisp outer 0.9px dark crystal contour (keeps pill razor-sharp on bright white pages!)
                        let k = (1.0 - (dist + 0.35).abs() / 0.65).clamp(0.0, 1.0) * 0.52;
                        let ik = 1.0 - k;
                        r *= ik;
                        g *= ik;
                        b *= ik;
                    }
                    // Inner luminous liquid specular rim centered at `dist = -1.15`
                    let rim_k = (1.0 - (dist + 1.15).abs() / 0.95).clamp(0.0, 1.0);
                    if rim_k > 0.0 {
                        let spec = (side_base + top_left.powf(1.25) * 0.42 + bot_right.powf(1.6) * 0.18).min(0.58);
                        let sa = rim_k * spec;
                        let isa = 1.0 - sa;
                        // Slightly cooler specular highlight along bottom-right bounce, pure crisp white on top-left
                        let sr = lerp_f(225.0, 255.0, top_left);
                        let sg = lerp_f(238.0, 255.0, top_left);
                        let sb = 255.0;
                        r = r * isa + sr * sa;
                        g = g * isa + sg * sa;
                        b = b * isa + sb * sa;
                    }
                }

                // Store premultiplied ARGB pixel
                let a = (base_alpha * cov * 255.0).round().clamp(0.0, 255.0) as u32;
                let pr = ((r.clamp(0.0, 255.0) * (a as f32) + 127.0) / 255.0) as u32;
                let pg = ((g.clamp(0.0, 255.0) * (a as f32) + 127.0) / 255.0) as u32;
                let pb = ((b.clamp(0.0, 255.0) * (a as f32) + 127.0) / 255.0) as u32;
                dst[row_off + xx as usize] = (a << 24) | (pr << 16) | (pg << 8) | pb;
            }
        }

        hash_opt
    })
}

#[inline]
fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn box_blur_h(src: &[u32], dst: &mut [u32], w: usize, h: usize, r: usize) {
    let win = (2 * r + 1) as u32;
    let half = win / 2;
    for y in 0..h {
        let row = y * w;
        let first = src[row];
        let last = src[row + w - 1];
        let mut sr = ((first >> 16) & 0xFF) * (r as u32 + 1);
        let mut sg = ((first >> 8) & 0xFF) * (r as u32 + 1);
        let mut sb = (first & 0xFF) * (r as u32 + 1);
        for i in 1..=r {
            let p = src[row + i.min(w - 1)];
            sr += (p >> 16) & 0xFF;
            sg += (p >> 8) & 0xFF;
            sb += p & 0xFF;
        }
        for x in 0..w {
            dst[row + x] = (((sr + half) / win) << 16) | (((sg + half) / win) << 8) | ((sb + half) / win);
            let add_p = if x + r + 1 < w { src[row + x + r + 1] } else { last };
            let sub_p = if x >= r { src[row + x - r] } else { first };
            sr = sr + ((add_p >> 16) & 0xFF) - ((sub_p >> 16) & 0xFF);
            sg = sg + ((add_p >> 8) & 0xFF) - ((sub_p >> 8) & 0xFF);
            sb = sb + (add_p & 0xFF) - (sub_p & 0xFF);
        }
    }
}

fn box_blur_v(src: &[u32], dst: &mut [u32], w: usize, h: usize, r: usize) {
    let win = (2 * r + 1) as u32;
    let half = win / 2;
    for x in 0..w {
        let first = src[x];
        let last = src[(h - 1) * w + x];
        let mut sr = ((first >> 16) & 0xFF) * (r as u32 + 1);
        let mut sg = ((first >> 8) & 0xFF) * (r as u32 + 1);
        let mut sb = (first & 0xFF) * (r as u32 + 1);
        for i in 1..=r {
            let p = src[i.min(h - 1) * w + x];
            sr += (p >> 16) & 0xFF;
            sg += (p >> 8) & 0xFF;
            sb += p & 0xFF;
        }
        for y in 0..h {
            dst[y * w + x] = (((sr + half) / win) << 16) | (((sg + half) / win) << 8) | ((sb + half) / win);
            let add_p = if y + r + 1 < h { src[(y + r + 1) * w + x] } else { last };
            let sub_p = if y >= r { src[(y - r) * w + x] } else { first };
            sr = sr + ((add_p >> 16) & 0xFF) - ((sub_p >> 16) & 0xFF);
            sg = sg + ((add_p >> 8) & 0xFF) - ((sub_p >> 8) & 0xFF);
            sb = sb + (add_p & 0xFF) - (sub_p & 0xFF);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separable_box_blur_preserves_constant_color() {
        let (w, h) = (32, 16);
        let color = 0x004A_7B9C;
        let src = vec![color; w * h];
        let mut tmp = vec![0u32; w * h];
        let mut out = vec![0u32; w * h];
        box_blur_h(&src, &mut tmp, w, h, 4);
        box_blur_v(&tmp, &mut out, w, h, 4);
        assert!(out.iter().all(|&p| p == color));
    }

    #[test]
    fn dark_liquid_glass_clips_curved_corners_and_draws_rim() {
        let (w, h) = (160, 44);
        let mut buf = vec![0u32; (w * h) as usize];
        unsafe {
            let _ = render_dark_liquid_glass(&mut buf, w, h, 0, 0, w, h, 14.0, 0, 0, 1.0);
        }
        // Extreme outside corner must remain 100% transparent (zero flat box!)
        assert_eq!(buf[0], 0);
        assert_eq!(buf[(w - 1) as usize], 0);
        // Center pixel must be populated dark glass
        let center = buf[((h / 2) * w + (w / 2)) as usize];
        assert!((center >> 24) > 150);
        // Top rim specular pixel must be brighter than center
        let top_rim = buf[(w + (w / 2)) as usize];
        let top_luma = ((top_rim >> 16) & 0xFF) + ((top_rim >> 8) & 0xFF) + (top_rim & 0xFF);
        let mid_luma = ((center >> 16) & 0xFF) + ((center >> 8) & 0xFF) + (center & 0xFF);
        assert!(top_luma > mid_luma);
    }
}
