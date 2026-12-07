//! vitaGL playback of one `PFR2` mesh from `piney_desktop::soft::export_mesh`.
#![allow(unsafe_code)]

use std::ffi::c_void;

const SCREEN_W: i32 = 960;
const SCREEN_H: i32 = 544;
const START: u32 = 0x8;

#[repr(C)]
struct Tex {
    rgba: *const u8,
    w: i32,
    h: i32,
    id: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct Vert {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

struct Tri {
    tex: u16,
    blend: u8,
    v: [Vert; 3],
}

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

pub fn start_pressed() -> bool {
    let mut raw = [0u8; 64];
    unsafe {
        sceCtrlPeekBufferPositive(0, raw.as_mut_ptr(), 1);
    }
    let buttons = u32::from_le_bytes(raw[8..12].try_into().unwrap());
    buttons & START != 0
}

pub fn quit() -> ! {
    unsafe { sceKernelExitProcess(0) }
}

pub fn draw(mesh: &[u8]) {
    if mesh.len() < 16 || &mesh[..4] != b"PFR2" {
        return;
    }
    let frame_w = u16::from_le_bytes(mesh[4..6].try_into().unwrap()) as i32;
    let frame_h = u16::from_le_bytes(mesh[6..8].try_into().unwrap()) as i32;
    let ntex = u16::from_le_bytes(mesh[12..14].try_into().unwrap()) as usize;
    let mut p = 14usize;
    let mut textures: Vec<Tex> = Vec::with_capacity(ntex);
    for _ in 0..ntex {
        if p + 6 > mesh.len() {
            return;
        }
        let w = u16::from_le_bytes(mesh[p + 2..p + 4].try_into().unwrap()) as i32;
        let h = u16::from_le_bytes(mesh[p + 4..p + 6].try_into().unwrap()) as i32;
        let bytes = (w * h * 4) as usize;
        let rgba = mesh[p + 6..].as_ptr();
        p += 6 + bytes;
        textures.push(Tex { rgba, w, h, id: 0 });
    }
    if p + 4 > mesh.len() {
        return;
    }
    let ntri = u32::from_le_bytes(mesh[p..p + 4].try_into().unwrap()) as usize;
    p += 4;
    let origin_x = (SCREEN_W - frame_w) as f32 / 2.0;
    let origin_y = (SCREEN_H - frame_h) as f32 / 2.0;
    unsafe {
        let mut ids = vec![0u32; textures.len()];
        if !ids.is_empty() {
            glGenTextures(ids.len() as i32, ids.as_mut_ptr());
        }
        for (tex, id) in textures.iter_mut().zip(ids.iter().copied()) {
            tex.id = id;
            glBindTexture(GL_TEXTURE_2D, tex.id);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as i32,
                tex.w,
                tex.h,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                tex.rgba.cast(),
            );
        }
        glClearColor(0.0, 0.0, 0.0, 1.0);
        glClear(GL_COLOR_BUFFER_BIT);
        let mut blend = 255u8;
        for _ in 0..ntri {
            if p + 3 + 60 > mesh.len() {
                break;
            }
            let tex = u16::from_le_bytes(mesh[p..p + 2].try_into().unwrap());
            let mode = mesh[p + 2];
            p += 3;
            let mut verts = [Vert { x: 0.0, y: 0.0, u: 0.0, v: 0.0, r: 0, g: 0, b: 0, a: 0 }; 3];
            for vert in &mut verts {
                vert.x = f32::from_le_bytes(mesh[p..p + 4].try_into().unwrap());
                vert.y = f32::from_le_bytes(mesh[p + 4..p + 8].try_into().unwrap());
                vert.u = f32::from_le_bytes(mesh[p + 8..p + 12].try_into().unwrap());
                vert.v = f32::from_le_bytes(mesh[p + 12..p + 16].try_into().unwrap());
                vert.r = mesh[p + 16];
                vert.g = mesh[p + 17];
                vert.b = mesh[p + 18];
                vert.a = mesh[p + 19];
                p += 20;
            }
            if mode != blend {
                blend = mode;
                if mode == 1 {
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE);
                } else {
                    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
                }
            }
            let textured = (tex as usize) < textures.len();
            if textured {
                glEnable(GL_TEXTURE_2D);
                glBindTexture(GL_TEXTURE_2D, textures[tex as usize].id);
            } else {
                glDisable(GL_TEXTURE_2D);
            }
            glBegin(GL_TRIANGLES);
            for vert in &verts {
                let (u, v) = if textured && textures[tex as usize].w > 0 {
                    (vert.u / textures[tex as usize].w as f32, vert.v / textures[tex as usize].h as f32)
                } else {
                    (0.0, 0.0)
                };
                glColor4ub(vert.r, vert.g, vert.b, vert.a);
                glTexCoord2f(u, v);
                glVertex2f(origin_x + vert.x, origin_y + vert.y);
            }
            glEnd();
        }
        vglSwapBuffers(0);
        sceKernelDelayThread(1_000_000 / 30);
    }
}
