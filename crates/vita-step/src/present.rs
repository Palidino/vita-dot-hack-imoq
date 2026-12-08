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
    fn sceCtrlPeekBufferPositive(port: i32, pad: *mut u8, count: i32) -> i32;
    fn sceKernelExitProcess(code: i32) -> !;
    fn scePowerSetArmClockFrequency(mhz: i32) -> i32;
    fn scePowerSetBusClockFrequency(mhz: i32) -> i32;
    fn scePowerSetGpuClockFrequency(mhz: i32) -> i32;
    fn scePowerSetGpuXbarClockFrequency(mhz: i32) -> i32;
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

/// The frame shown; then `rate` vertical blanks in all
/// (`ccSystem::frameRate`: 1, a game frame every blank; 2, every other),
/// counting the one the swap waits on.
pub fn swap(rate: u32) {
    // SAFETY: vitaGL and SceDisplay calls on the game's thread.
    unsafe {
        vglSwapBuffers(0);
        for _ in 1..rate.max(1) {
            sceDisplayWaitVblankStart();
        }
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
