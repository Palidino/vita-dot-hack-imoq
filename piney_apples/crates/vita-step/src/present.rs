//! The Vita around the game: vitaGL started, the pad read as the PS2's, the
//! frame shown and the game's frame clock kept on the Vita's vblank. The
//! drawing itself is [`crate::gl_draw`]'s.
#![allow(unsafe_code)]

const SCREEN_W: i32 = 960;
const SCREEN_H: i32 = 544;

unsafe extern "C" {
    fn vglInitExtended(pool: i32, w: i32, h: i32, ram: i32, msaa: i32) -> u8;
    fn vglSwapBuffers(wait: u8);
    fn glClear(mask: u32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn sceDisplayWaitVblankStart() -> i32;
    fn eglSwapInterval(display: *mut core::ffi::c_void, interval: i32) -> u32;
    fn sceCtrlPeekBufferPositive(port: i32, pad: *mut u8, count: i32) -> i32;
    fn sceKernelExitProcess(code: i32) -> !;
    fn scePowerSetArmClockFrequency(mhz: i32) -> i32;
    fn scePowerSetBusClockFrequency(mhz: i32) -> i32;
    fn scePowerSetGpuClockFrequency(mhz: i32) -> i32;
    fn scePowerSetGpuXbarClockFrequency(mhz: i32) -> i32;
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glDisable(cap: u32);
    fn glEnable(cap: u32);
    fn glMatrixMode(mode: u32);
    fn glLoadIdentity();
    fn glGenTextures(n: i32, ids: *mut u32);
    fn glDeleteTextures(n: i32, ids: *const u32);
    fn glBindTexture(target: u32, id: u32);
    fn glTexParameteri(target: u32, pname: u32, param: i32);
    fn glTexEnvi(target: u32, pname: u32, param: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal: i32,
        w: i32,
        h: i32,
        border: i32,
        format: u32,
        ty: u32,
        data: *const core::ffi::c_void,
    );
    fn glEnableClientState(array: u32);
    fn glDisableClientState(array: u32);
    fn glVertexPointer(size: i32, ty: u32, stride: i32, ptr: *const core::ffi::c_void);
    fn glTexCoordPointer(size: i32, ty: u32, stride: i32, ptr: *const core::ffi::c_void);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
}

const GL_COLOR_BUFFER_BIT: u32 = 0x4000;

/// vitaGL on the 960 x 544 screen (an 8 MB vertex pool, textures in up to
/// 128 MB of RAM past VRAM, no MSAA).
pub fn init() {
    // SAFETY: the first call into vitaGL, on the game's thread.
    unsafe {
        // The clocks homebrew runs at (an app starts at 333 MHz).
        scePowerSetArmClockFrequency(444);
        scePowerSetBusClockFrequency(222);
        scePowerSetGpuClockFrequency(222);
        scePowerSetGpuXbarClockFrequency(166);
        vglInitExtended(0x80_0000, SCREEN_W, SCREEN_H, 0x800_0000, 0);
    }
}

/// Where the splash is: `sce_sys/pic0.png` as raw RGB, packed by build.sh.
const SPLASH: &str = "app0:splash.rgb";

/// The splash ([`SPLASH`]) over the whole screen, shown until the game's
/// first frame replaces it: the boot (the disc's index, the shaders) takes
/// seconds. Nothing when the file is missing or the wrong size.
pub fn splash() {
    let Ok(rgb) = std::fs::read(SPLASH) else { return };
    if rgb.len() != (SCREEN_W * SCREEN_H * 3) as usize {
        return;
    }
    const GL_TEXTURE_2D: u32 = 0x0DE1;
    const GL_RGB: u32 = 0x1907;
    const GL_UNSIGNED_BYTE: u32 = 0x1401;
    const GL_FLOAT: u32 = 0x1406;
    const GL_LINEAR: i32 = 0x2601;
    const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
    const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
    const GL_TEXTURE_ENV: u32 = 0x2300;
    const GL_TEXTURE_ENV_MODE: u32 = 0x2200;
    const GL_REPLACE: i32 = 0x1E01;
    const GL_VERTEX_ARRAY: u32 = 0x8074;
    const GL_TEXTURE_COORD_ARRAY: u32 = 0x8078;
    const GL_TRIANGLE_STRIP: u32 = 0x0005;
    const GL_PROJECTION: u32 = 0x1701;
    const GL_MODELVIEW: u32 = 0x1700;
    const GL_DEPTH_TEST: u32 = 0x0B71;
    const GL_SCISSOR_TEST: u32 = 0x0C11;
    const GL_BLEND: u32 = 0x0BE2;
    const GL_ALPHA_TEST: u32 = 0x0BC0;
    // Clip-space corners; the texture's first row is the picture's top.
    let pos: [f32; 8] = [-1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0];
    let uv: [f32; 8] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    // SAFETY: GL calls on the current context; the pointers outlive the
    // draw (glTexImage2D copies the texels).
    unsafe {
        let mut tex = 0u32;
        glGenTextures(1, &mut tex);
        glBindTexture(GL_TEXTURE_2D, tex);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            GL_RGB as i32,
            SCREEN_W,
            SCREEN_H,
            0,
            GL_RGB,
            GL_UNSIGNED_BYTE,
            rgb.as_ptr().cast(),
        );
        glViewport(0, 0, SCREEN_W, SCREEN_H);
        glMatrixMode(GL_PROJECTION);
        glLoadIdentity();
        glMatrixMode(GL_MODELVIEW);
        glLoadIdentity();
        for cap in [GL_DEPTH_TEST, GL_SCISSOR_TEST, GL_BLEND, GL_ALPHA_TEST] {
            glDisable(cap);
        }
        glClearColor(1.0, 1.0, 1.0, 1.0);
        glClear(GL_COLOR_BUFFER_BIT);
        glEnable(GL_TEXTURE_2D);
        glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE);
        glEnableClientState(GL_VERTEX_ARRAY);
        glEnableClientState(GL_TEXTURE_COORD_ARRAY);
        glVertexPointer(2, GL_FLOAT, 0, pos.as_ptr().cast());
        glTexCoordPointer(2, GL_FLOAT, 0, uv.as_ptr().cast());
        glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
        glDisableClientState(GL_VERTEX_ARRAY);
        glDisableClientState(GL_TEXTURE_COORD_ARRAY);
        glDisable(GL_TEXTURE_2D);
        vglSwapBuffers(0);
        glBindTexture(GL_TEXTURE_2D, 0);
        glDeleteTextures(1, &tex);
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

/// Where the game's 4:3 picture goes: the screen's full height, centred.
pub fn view() -> crate::gl_draw::Viewport {
    let w = (SCREEN_H as f32 * 4.0 / 3.0).round() as i32;
    crate::gl_draw::Viewport { x: (SCREEN_W - w) / 2, y: 0, w, h: SCREEN_H, wide: None }
}

/// [`view`] over the whole screen ([`crate::gl_draw::Viewport::wide`]).
pub fn wide_view() -> crate::gl_draw::Viewport {
    crate::gl_draw::Viewport { wide: Some((SCREEN_W, SCREEN_H)), ..view() }
}

/// The swap interval vitaGL's display queue was last given.
static INTERVAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// The frame shown for `rate` vertical blanks at least
/// (`ccSystem::frameRate`: 1, a game frame every blank; 2, every other).
/// `vglSwapBuffers` queues the frame without waiting; vitaGL's display
/// queue holds each frame `eglSwapInterval` blanks. (Waiting `rate - 1`
/// blanks after each swap held 30 fps only while a frame's work took more
/// than a blank: with the step on its own core it ran 34-40.)
pub fn swap(rate: u32) {
    use std::sync::atomic::Ordering::Relaxed;
    let rate = rate.max(1);
    // SAFETY: vitaGL calls on the drawing thread (vitaGL ignores the
    // display).
    unsafe {
        if INTERVAL.swap(rate, Relaxed) != rate {
            eglSwapInterval(std::ptr::null_mut(), rate as i32);
        }
        vglSwapBuffers(0);
    }
}

/// The game could not start: a red screen (the reason is on the TTY) until
/// L + R + SELECT + START.
pub fn failed() -> ! {
    loop {
        // SAFETY: as in `swap`.
        unsafe {
            glClearColor(0.5, 0.0, 0.0, 1.0);
            glClear(GL_COLOR_BUFFER_BIT);
            vglSwapBuffers(0);
        }
        let raw = poll();
        if raw.buttons.bits() & 0x090c == 0x090c {
            quit();
        }
    }
}
