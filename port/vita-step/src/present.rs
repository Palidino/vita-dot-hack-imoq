//! vitaGL playback of one projected top-page frame.
#![allow(unsafe_code)]

use std::ffi::c_void;

const SCREEN_W: i32 = 960;
const SCREEN_H: i32 = 544;

unsafe extern "C" {
    fn vglInitExtended(pool: i32, w: i32, h: i32, ram: i32, msaa: i32) -> u8;
    fn vglSwapBuffers(wait: u8);
    fn glClear(mask: u32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glBlendFunc(src: u32, dst: u32);
    fn glMatrixMode(mode: u32);
    fn glLoadIdentity();
    fn glOrtho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64);
    fn glGenTextures(n: i32, ids: *mut u32);
    fn glBindTexture(target: u32, id: u32);
    fn glTexParameteri(target: u32, pname: i32, param: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal: i32,
        w: i32,
        h: i32,
        border: i32,
        format: u32,
        ty: u32,
        data: *const c_void,
    );
    fn glBegin(mode: u32);
    fn glEnd();
    fn glColor4ub(r: u8, g: u8, b: u8, a: u8);
    fn glTexCoord2f(u: f32, v: f32);
    fn glVertex2f(x: f32, y: f32);
    fn glDeleteTextures(n: i32, ids: *const u32);
    fn sceCtrlPeekBufferPositive(port: i32, pad: *mut u8, count: i32) -> i32;
    fn sceKernelDelayThread(micros: u32) -> i32;
    fn sceKernelExitProcess(code: i32) -> !;
}

const GL_TRIANGLES: u32 = 0x0004;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_BLEND: u32 = 0x0BE2;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_SRC_ALPHA: u32 = 0x0302;
const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
const GL_ONE: u32 = 1;
const GL_TEXTURE_MIN_FILTER: i32 = 0x2801;
const GL_TEXTURE_MAG_FILTER: i32 = 0x2800;
const GL_LINEAR: i32 = 0x2601;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_PROJECTION: u32 = 0x1701;
const GL_MODELVIEW: u32 = 0x1700;

pub fn init() {
    unsafe {
        vglInitExtended(0x800000, SCREEN_W, SCREEN_H, 0x8000000, 0);
        glMatrixMode(GL_PROJECTION);
        glLoadIdentity();
        glOrtho(0.0, SCREEN_W as f64, SCREEN_H as f64, 0.0, -1.0, 1.0);
        glMatrixMode(GL_MODELVIEW);
        glLoadIdentity();
        glEnable(GL_TEXTURE_2D);
        glEnable(GL_BLEND);
    }
}

/// Vita `SceCtrlData` buttons, then the sticks. The game's button bits are
/// the PS2 layout, so each Vita bit is mapped across.
pub fn poll() -> piney_input::Raw {
    let mut raw = [0u8; 64];
    raw[12] = 128;
    raw[13] = 128;
    raw[14] = 128;
    raw[15] = 128;
    unsafe {
        sceCtrlPeekBufferPositive(0, raw.as_mut_ptr(), 1);
    }
    let vita = u32::from_le_bytes(raw[8..12].try_into().unwrap());
    let mut buttons = 0u32;
    if vita & 0x0001 != 0 {
        buttons |= 0x0100;
    }
    if vita & 0x0008 != 0 {
        buttons |= 0x0800;
    }
    if vita & 0x0010 != 0 {
        buttons |= 0x1000;
    }
    if vita & 0x0020 != 0 {
        buttons |= 0x2000;
    }
    if vita & 0x0040 != 0 {
        buttons |= 0x4000;
    }
    if vita & 0x0080 != 0 {
        buttons |= 0x8000;
    }
    if vita & 0x0100 != 0 {
        buttons |= 0x0004;
    }
    if vita & 0x0200 != 0 {
        buttons |= 0x0008;
    }
    if vita & 0x1000 != 0 {
        buttons |= 0x0010;
    }
    if vita & 0x2000 != 0 {
        buttons |= 0x0020;
    }
    if vita & 0x4000 != 0 {
        buttons |= 0x0040;
    }
    if vita & 0x8000 != 0 {
        buttons |= 0x0080;
    }
    piney_input::Raw {
        buttons: piney_input::Buttons(buttons),
        analog: true,
        lx: raw[12],
        ly: raw[13],
        rx: raw[14],
        ry: raw[15],
        pressure: None,
    }
}

pub fn quit() -> ! {
    unsafe { sceKernelExitProcess(0) }
}

struct Kept {
    ids: Vec<u32>,
    /// One RGBA scratch, kept across frames. A fresh 65536-byte buffer every
    /// time a 128×128 texture was uploaded is what aborted the Vita after
    /// the heap had been churned for about 45 seconds.
    scratch: Vec<u8>,
}

fn kept() -> &'static mut Kept {
    static mut KEPT: Kept = Kept { ids: Vec::new(), scratch: Vec::new() };
    unsafe { &mut *std::ptr::addr_of_mut!(KEPT) }
}

pub fn draw(frame: &piney_desktop::soft::Projected) {
    let frame_w = frame.width;
    let frame_h = frame.height;
    let origin_x = (SCREEN_W - frame_w) as f32 / 2.0;
    let origin_y = (SCREEN_H - frame_h) as f32 / 2.0;
    unsafe {
        let kept = kept();
        if !kept.ids.is_empty() {
            glDeleteTextures(kept.ids.len() as i32, kept.ids.as_ptr());
            kept.ids.clear();
        }
        kept.ids.resize(frame.texture_count(), 0);
        if !kept.ids.is_empty() {
            glGenTextures(kept.ids.len() as i32, kept.ids.as_mut_ptr());
        }
        let mut sizes = Vec::with_capacity(frame.texture_count());
        for i in 0..kept.ids.len() {
            let id = kept.ids[i];
            let (w, h, texels) = frame.texture(i);
            let need = texels.len() * 4;
            if kept.scratch.capacity() < need {
                kept.scratch.reserve_exact(need);
            }
            kept.scratch.clear();
            let scratch = &mut kept.scratch;
            for texel in texels {
                let a = (u16::from(texel[3]) * 2).min(255) as u8;
                scratch.extend_from_slice(&[texel[0], texel[1], texel[2], a]);
            }
            glBindTexture(GL_TEXTURE_2D, id);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as i32,
                i32::from(w),
                i32::from(h),
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                scratch.as_ptr().cast(),
            );
            sizes.push((i32::from(w), i32::from(h), id));
        }
        glClearColor(0.0, 0.0, 0.0, 1.0);
        glClear(GL_COLOR_BUFFER_BIT);
        let mut blend = 255u8;
        for tri in frame.tris() {
            if tri.blend != blend {
                blend = tri.blend;
                if tri.blend == 1 {
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE);
                } else {
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
                }
            }
            let textured = (tri.tex as usize) < sizes.len();
            if textured {
                glEnable(GL_TEXTURE_2D);
                glBindTexture(GL_TEXTURE_2D, sizes[tri.tex as usize].2);
            } else {
                glDisable(GL_TEXTURE_2D);
            }
            glBegin(GL_TRIANGLES);
            for (xyz, rgb) in tri.xyz.iter().zip(tri.rgb) {
                let (u, v) = if textured && sizes[tri.tex as usize].0 > 0 {
                    (xyz[2] / sizes[tri.tex as usize].0 as f32, xyz[3] / sizes[tri.tex as usize].1 as f32)
                } else {
                    (0.0, 0.0)
                };
                glColor4ub(rgb[0], rgb[1], rgb[2], rgb[3]);
                glTexCoord2f(u, v);
                glVertex2f(origin_x + xyz[0], origin_y + xyz[1]);
            }
            glEnd();
        }
        vglSwapBuffers(0);
        sceKernelDelayThread(1_000_000 / 30);
    }
}
