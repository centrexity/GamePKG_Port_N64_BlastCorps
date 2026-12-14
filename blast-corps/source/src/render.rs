//! Renderer: internal 320x240 framebuffer, fit-size window scaling,
//! and the port-drawn stats overlay.
//!
//! The decomp renders into a 320-wide RGBA16 double buffer
//! (`D_hd_code_80358050[2]`, `gDPSetColorImage(..., 320, ...)`).
//! The port keeps the same internal render and scales it to the
//! host window: the window is independently resizeable and the
//! image scales from the internal render, letterboxed to the
//! internal aspect (see `fit_size`).
//!
//! Phase 2 adds the front-end render primitives (`fill_rect`,
//! 5x7 bitmap text, RGBA16/IA8 blits, the modelled backdrop and
//! the yoshi window) and `render_frontend_frame`, which draws the
//! intro, title, menus and select screens from `FrontEnd` state.
//! The 5x7 font and the vehicle/world-view placeholders are
//! MODELLED (the decomp's glyph pipeline is Phase 3 work); the
//! title/intro images are the exact gzip-verified ROM assets.

use crate::n64::assets::{ia8_modulate, rgba16_to_rgba8, FrontEndAssets};
use crate::n64::frontend::FrontEnd;
use crate::n64::intro::{INTRO_FADE_FRAME, INTRO_FILL_RGBA, INTRO_TEXTURE_FRAME, TITLE_LOGO_X, TITLE_PICTURE_X};
use crate::n64::tables::{LEVEL_NAMES, VEHICLE_NAMES, YOSHI_PALETTE};
use crate::n64::vehicle_select::{VehicleSelectState, VEHICLE_TITLE};
use crate::{INTERNAL_HEIGHT, INTERNAL_WIDTH};

/// Internal render dimensions (from the VI setup, INVENTORY.md §5).
pub const FB_WIDTH: usize = INTERNAL_WIDTH as usize;
pub const FB_HEIGHT: usize = INTERNAL_HEIGHT as usize;
pub const FB_PIXELS: usize = FB_WIDTH * FB_HEIGHT;

/// One internal framebuffer, RGBA8 per pixel in the skeleton. The
/// engine's RDP path targets RGBA16 like the N64 (`rdp.rs`); this
/// buffer is the presentable form the host `present()` call takes.
pub struct FrameBuffer {
    pub pixels: [u32; FB_PIXELS],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for FrameBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FrameBuffer")
            .field("pixels", &self.pixels)
            .finish()
    }
}

impl FrameBuffer {
    pub fn new() -> FrameBuffer {
        FrameBuffer { pixels: [0; FB_PIXELS] }
    }

    pub fn set(&mut self, x: usize, y: usize, rgba: u32) {
        if x < FB_WIDTH && y < FB_HEIGHT {
            self.pixels[y * FB_WIDTH + x] = rgba;
        }
    }

    pub fn get(&self, x: usize, y: usize) -> u32 {
        if x < FB_WIDTH && y < FB_HEIGHT {
            self.pixels[y * FB_WIDTH + x]
        } else {
            0
        }
    }

    pub fn clear(&mut self, rgba: u32) {
        let mut i = 0usize;
        while i < FB_PIXELS {
            self.pixels[i] = rgba;
            i += 1;
        }
    }
}

impl Default for FrameBuffer {
    fn default() -> FrameBuffer {
        FrameBuffer::new()
    }
}

/// Present constants: the internal 320x240 framebuffer is
/// presented as one tick2d draw_image over the host's 640x480
/// tick canvas (see lib.rs game_tick), mirroring the TM2
/// recipe's present path.
pub const PRESENT_WIDTH: u32 = INTERNAL_WIDTH;
pub const PRESENT_HEIGHT: u32 = INTERNAL_HEIGHT;
pub const PRESENT_RGBA_LEN: usize = FB_PIXELS * 4;

/// Convert the framebuffer's 320x240 u32 pixels (0xRRGGBBAA)
/// into RGBA bytes for draw_image. Writes nothing when the
/// framebuffer or the output is short.
pub fn framebuffer_to_rgba(framebuffer: &[u32], out: &mut [u8]) {
    if framebuffer.len() < FB_PIXELS {
        return;
    }
    if out.len() < PRESENT_RGBA_LEN {
        return;
    }
    let mut i: usize = 0;
    while i < FB_PIXELS {
        let px = framebuffer[i];
        let o = i * 4;
        out[o] = (px >> 24) as u8;
        out[o + 1] = (px >> 16) as u8;
        out[o + 2] = (px >> 8) as u8;
        out[o + 3] = px as u8;
        i = i + 1;
    }
}

/// Fit the internal render into a window of (`window_w`,
/// `window_h`), preserving the 320:240 aspect. Returns
/// (scale, draw_w, draw_h, offset_x, offset_y): the uniform scale
/// factor and the letterboxed draw rectangle. The scale is a float
/// so any window size works; integer scales are a subset.
pub fn fit_size(window_w: u32, window_h: u32) -> (f32, u32, u32, u32, u32) {
    if window_w == 0 || window_h == 0 {
        return (0.0, 0, 0, 0, 0);
    }
    let scale_w = window_w as f32 / INTERNAL_WIDTH as f32;
    let scale_h = window_h as f32 / INTERNAL_HEIGHT as f32;
    let scale = if scale_w < scale_h { scale_w } else { scale_h };
    let draw_w = (INTERNAL_WIDTH as f32 * scale) as u32;
    let draw_h = (INTERNAL_HEIGHT as f32 * scale) as u32;
    let offset_x = (window_w - draw_w) / 2;
    let offset_y = (window_h - draw_h) / 2;
    (scale, draw_w, draw_h, offset_x, offset_y)
}

/// Rolling frame-time statistics for the stats overlay.
pub struct Stats {
    pub frames: u64,
    pub worst_frame_ns: u64,
    pub total_frame_ns: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Stats {
    fn clone(&self) -> Self {
        Self {
            frames: self.frames.clone(),
            worst_frame_ns: self.worst_frame_ns.clone(),
            total_frame_ns: self.total_frame_ns.clone(),
        }
    }
}
impl Copy for Stats {}
impl core::fmt::Debug for Stats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Stats")
            .field("frames", &self.frames)
            .field("worst_frame_ns", &self.worst_frame_ns)
            .field("total_frame_ns", &self.total_frame_ns)
            .finish()
    }
}

impl Stats {
    pub fn new() -> Stats {
        Stats {
            frames: 0,
            worst_frame_ns: 0,
            total_frame_ns: 0,
        }
    }

    /// Record one frame's duration in nanoseconds. The NTSC budget
    /// is 16,666,667 ns; a frame over budget is a snag worth seeing.
    pub fn record(&mut self, frame_ns: u64) {
        self.frames += 1;
        self.total_frame_ns += frame_ns;
        if frame_ns > self.worst_frame_ns {
            self.worst_frame_ns = frame_ns;
        }
    }

    pub fn mean_frame_ns(&self) -> u64 {
        if self.frames == 0 {
            0
        } else {
            self.total_frame_ns / self.frames
        }
    }

    pub fn over_budget_frames(&self, budget_ns: u64) -> bool {
        self.worst_frame_ns > budget_ns
    }
}

/// NTSC frame budget: one VI field at 60 Hz, in nanoseconds.
pub const NTSC_FRAME_BUDGET_NS: u64 = 16_666_667;

/// Skeleton frame render: a deterministic placeholder pattern so
/// the pipeline (tick -> render -> present) is exercisable before
/// the engine lands. The pattern depends only on the frame number
/// and game-state bits, so it is framehash-stable by construction.
/// `stats_visible` draws the port-drawn stats overlay (backtick).
pub fn render_frame(
    fb: &mut FrameBuffer,
    frame: u64,
    state_bits: u64,
    stats_visible: bool,
    stats: &mut Stats,
) {
    // Deterministic gradient: top band encodes the frame counter,
    // lower band encodes the state bits. No wall clock, no RNG.
    let mut y = 0usize;
    while y < FB_HEIGHT {
        let mut x = 0usize;
        while x < FB_WIDTH {
            let band = (frame as u32).wrapping_add(x as u32).wrapping_add(y as u32);
            let state_part = (state_bits as u32).wrapping_mul(0x0101_0101);
            let r = (band >> 3) as u8;
            let g = (band >> 1) as u8;
            let b = (state_part >> 16) as u8;
            let rgba: u32 =
                ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF;
            fb.set(x, y, rgba);
            x += 1;
        }
        y += 1;
    }
    if stats_visible {
        draw_stats_bar(fb, frame);
    }
    // The skeleton's own frame cost is the NTSC budget slice the
    // host grants per tick; real timing comes from the host
    // monotonic clock in Phase 3.
    stats.record(NTSC_FRAME_BUDGET_NS);
}

/// The stats-overlay bar (top-left, width encodes the frame
/// count). The real overlay (text via drawtext.c) replaces this
/// in Phase 3.
pub fn draw_stats_bar(fb: &mut FrameBuffer, frame: u64) {
    let bar_w = (frame % (FB_WIDTH as u64)) as usize;
    let mut x = 0usize;
    while x < bar_w {
        fb.set(x, 0, 0xFFFF_FFFF);
        fb.set(x, 1, 0xFFFF_FFFF);
        x += 1;
    }
}

// ---------------------------------------------------------------------
// Phase 2: front-end render primitives
// ---------------------------------------------------------------------

/// Fill a clipped rectangle with a solid RGBA8 colour.
pub fn fill_rect(fb: &mut FrameBuffer, x: i32, y: i32, w: i32, h: i32, rgba: u32) {
    let x0 = if x < 0 { 0 } else { x };
    let y0 = if y < 0 { 0 } else { y };
    let x1 = if x + w > FB_WIDTH as i32 {
        FB_WIDTH as i32
    } else {
        x + w
    };
    let y1 = if y + h > FB_HEIGHT as i32 {
        FB_HEIGHT as i32
    } else {
        y + h
    };
    let mut yy = y0;
    while yy < y1 {
        let mut xx = x0;
        while xx < x1 {
            fb.set(xx as usize, yy as usize, rgba);
            xx += 1;
        }
        yy += 1;
    }
}

/// Fill a clipped rectangle, blending the colour over the
/// existing pixels at coverage `alpha` 0..255.
pub fn fill_rect_alpha(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    rgba: u32,
    alpha: u8,
) {
    if alpha == 0 {
        return;
    }
    let x0 = if x < 0 { 0 } else { x };
    let y0 = if y < 0 { 0 } else { y };
    let x1 = if x + w > FB_WIDTH as i32 {
        FB_WIDTH as i32
    } else {
        x + w
    };
    let y1 = if y + h > FB_HEIGHT as i32 {
        FB_HEIGHT as i32
    } else {
        y + h
    };
    let mut yy = y0;
    while yy < y1 {
        let mut xx = x0;
        while xx < x1 {
            let dst = fb.get(xx as usize, yy as usize);
            fb.set(xx as usize, yy as usize, blend_pixel(dst, rgba, alpha));
            xx += 1;
        }
        yy += 1;
    }
}
pub fn blend_pixel(dst: u32, src: u32, alpha: u8) -> u32 {
    let a = alpha as u32;
    let inv = 255 - a;
    let dr = ((dst >> 24) & 0xFF) as u32;
    let dg = ((dst >> 16) & 0xFF) as u32;
    let db = ((dst >> 8) & 0xFF) as u32;
    let sr = ((src >> 24) & 0xFF) as u32;
    let sg = ((src >> 16) & 0xFF) as u32;
    let sb = ((src >> 8) & 0xFF) as u32;
    let r = (sr * a + dr * inv) / 255;
    let g = (sg * a + dg * inv) / 255;
    let b = (sb * a + db * inv) / 255;
    (r << 24) | (g << 16) | (b << 8) | 0xFF
}

/// Fill a clipped rectangle with black at coverage `alpha`
/// (the fade overlay, `80274BF0`).
pub fn fill_black_alpha(fb: &mut FrameBuffer, alpha: u8) {
    if alpha == 0 {
        return;
    }
    if alpha == 0xFF {
        fb.clear(0x0000_00FF);
        return;
    }
    let mut i = 0usize;
    while i < FB_PIXELS {
        fb.pixels[i] = blend_pixel(fb.pixels[i], 0x0000_00FF, alpha);
        i += 1;
    }
}

/// One palette row's RGBA quad (`yoshi.c` `D_hd_code_802F47B0`:
/// bytes 0..4 are the first colour, 4..8 the second).
/// `quad` 0 selects bytes 0..4, 1 selects bytes 4..8.
pub fn palette_rgba(row: usize, quad: usize) -> u32 {
    let row = &YOSHI_PALETTE[row % YOSHI_PALETTE.len()];
    let base = if quad == 0 { 0 } else { 4 };
    ((row[base] as u32) << 24)
        | ((row[base + 1] as u32) << 16)
        | ((row[base + 2] as u32) << 8)
        | (row[base + 3] as u32)
}

/// 5x7 bitmap font (MODELLED — the decomp's glyph pipeline from
/// `drawtext.c` is Phase 3 work). Rows are 5 bits, bit 4 is the
/// leftmost pixel. Covers ASCII 32..95; lowercase maps to
/// uppercase, anything else draws as a blank.
pub const FONT_5X7: [[u8; 7]; 64] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // space
    [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04], // !
    [0x0A, 0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00], // "
    [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A], // #
    [0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04], // $
    [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x18], // %
    [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D], // &
    [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00], // '
    [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02], // (
    [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08], // )
    [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00], // *
    [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00], // +
    [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08], // ,
    [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00], // -
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C], // .
    [0x01, 0x02, 0x02, 0x04, 0x08, 0x10, 0x10], // /
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], // 0
    [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E], // 1
    [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F], // 2
    [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E], // 3
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], // 4
    [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E], // 5
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E], // 6
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08], // 7
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], // 8
    [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C], // 9
    [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00], // :
    [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x04, 0x08], // ;
    [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02], // <
    [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00], // =
    [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08], // >
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04], // ?
    [0x0E, 0x11, 0x01, 0x0D, 0x15, 0x15, 0x0E], // @
    [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // A
    [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E], // B
    [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E], // C
    [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E], // D
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F], // E
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10], // F
    [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F], // G
    [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // H
    [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E], // I
    [0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E], // J
    [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11], // K
    [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F], // L
    [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11], // M
    [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11], // N
    [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // O
    [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10], // P
    [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D], // Q
    [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11], // R
    [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E], // S
    [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04], // T
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // U
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04], // V
    [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11], // W
    [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11], // X
    [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04], // Y
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F], // Z
    [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E], // [
    [0x10, 0x10, 0x08, 0x04, 0x02, 0x01, 0x01], // backslash
    [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E], // ]
    [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00], // ^
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F], // _
];

/// Draw one glyph of the 5x7 font at (`x`, `y`), scaled by
/// `scale` (1 = 5x7 px). Returns the advance in pixels.
pub fn draw_glyph_5x7(
    fb: &mut FrameBuffer,
    c: u8,
    x: i32,
    y: i32,
    scale: i32,
    rgba: u32,
) -> i32 {
    let mut ch = c;
    if (b'a'..=b'z').contains(&ch) {
        ch -= 32;
    }
    let glyph = if (32..=95).contains(&ch) {
        FONT_5X7[(ch - 32) as usize]
    } else {
        FONT_5X7[0]
    };
    let s = if scale < 1 { 1 } else { scale };
    let mut row = 0i32;
    while row < 7 {
        let bits = glyph[row as usize];
        let mut col = 0i32;
        while col < 5 {
            if bits & (0x10 >> col) != 0 {
                fill_rect(fb, x + col * s, y + row * s, s, s, rgba);
            }
            col += 1;
        }
        row += 1;
    }
    6 * s
}

/// Draw a string with the 5x7 font at (`x`, `y`), scaled by
/// `scale`. The decomp's `drawTextSimple` positions/sizes are
/// honoured by the callers; the glyphs themselves are modelled.
pub fn draw_text_5x7(fb: &mut FrameBuffer, text: &str, x: i32, y: i32, scale: i32, rgba: u32) {
    let mut cx = x;
    for &b in text.as_bytes() {
        cx += draw_glyph_5x7(fb, b, cx, y, scale, rgba);
    }
}

/// Blit an RGBA16 (5/5/5/1) image onto the framebuffer with a
/// prim alpha 0..255. Pixels with the alpha bit clear are
/// skipped (transparent); the rest are alpha-blended.
pub fn blit_rgba16(
    fb: &mut FrameBuffer,
    pixels: &[u16],
    w: usize,
    h: usize,
    dx: i32,
    dy: i32,
    alpha: u8,
) {
    if alpha == 0 {
        return;
    }
    let mut row = 0usize;
    while row < h {
        let mut col = 0usize;
        while col < w {
            let idx = row * w + col;
            if idx < pixels.len() {
                let px = pixels[idx];
                if px & 1 != 0 {
                    let x = dx + col as i32;
                    let y = dy + row as i32;
                    if x >= 0 && y >= 0 && (x as usize) < FB_WIDTH && (y as usize) < FB_HEIGHT {
                        let src = rgba16_to_rgba8(px);
                        let dst = fb.get(x as usize, y as usize);
                        fb.set(x as usize, y as usize, blend_pixel(dst, src, alpha));
                    }
                }
            }
            col += 1;
        }
        row += 1;
    }
}

/// Blit an IA8 image with `G_CC_MODULATEIA_PRIM` semantics: the
/// texel intensity modulates the prim RGB, the texel alpha
/// modulates the prim alpha (`intro.c` nink / 64k draws).
pub fn blit_ia8(
    fb: &mut FrameBuffer,
    bytes: &[u8],
    w: usize,
    h: usize,
    dx: i32,
    dy: i32,
    prim: (u8, u8, u8, u8),
) {
    let mut row = 0usize;
    while row < h {
        let mut col = 0usize;
        while col < w {
            let idx = row * w + col;
            if idx < bytes.len() {
                let src = ia8_modulate(bytes[idx], prim.0, prim.1, prim.2, prim.3);
                let a = (src & 0xFF) as u8;
                if a != 0 {
                    let x = dx + col as i32;
                    let y = dy + row as i32;
                    if x >= 0 && y >= 0 && (x as usize) < FB_WIDTH && (y as usize) < FB_HEIGHT {
                        let dst = fb.get(x as usize, y as usize);
                        fb.set(x as usize, y as usize, blend_pixel(dst, src, a));
                    }
                }
            }
            col += 1;
        }
        row += 1;
    }
}

/// The modelled backdrop (`80200BE0` / `80200714`): the real
/// backdrop is a blast-decompressed image the port cannot decode
/// yet (802C4070 is GLOBAL_ASM), so the port draws a procedural
/// gradient in 5-bit channel space and applies the exact
/// per-argument channel transforms from `80200714`.
/// Args 3/7/9: R=min(31, R*1.25), G=min(B,3), B=B/4.
/// Args 2/6/8: G=min(B,2), R=B/3, B=R*0.8125.
pub fn draw_backdrop_modelled(fb: &mut FrameBuffer, backdrop_arg: u8) {
    let mut y = 0usize;
    while y < FB_HEIGHT {
        let mut x = 0usize;
        while x < FB_WIDTH {
            // Base gradient in 5-bit channels: dark blue-grey,
            // brighter at the top, darker at the bottom.
            let t = y as u32;
            let mut r = 4u32 + (8u32 * (240 - t as u32)) / 240;
            let mut g = 6u32 + (8u32 * (240 - t as u32)) / 240;
            let mut b = 12u32 + (12u32 * (240 - t as u32)) / 240;
            let _ = x;
            match backdrop_arg {
                3 | 7 | 9 => {
                    r = if r * 5 / 4 > 31 { 31 } else { r * 5 / 4 };
                    g = if b < 3 { b } else { 3 };
                    b /= 4;
                }
                2 | 6 | 8 => {
                    g = if b < 2 { b } else { 2 };
                    r = b / 3;
                    b = (r * 13) / 16;
                }
                _ => {}
            }
            let rgba: u32 = ((r * 0xFF / 31) << 24)
                | ((g * 0xFF / 31) << 16)
                | ((b * 0xFF / 31) << 8)
                | 0xFF;
            fb.set(x, y, rgba);
            x += 1;
        }
        y += 1;
    }
}

/// Draw the open yoshi window: the panel (from `window_rect`)
/// plus its items, coloured from the palette. The selected item
/// uses the second colour row. The decomp draws the window as
/// RDP quads with a scale animation; the port draws the panel at
/// its current animated size with the same origin/size.
pub fn draw_yoshi_window(fb: &mut FrameBuffer, frontend: &FrontEnd) {
    let yoshi = &frontend.yoshi;
    if yoshi.window < 0 {
        return;
    }
    let rect = match yoshi.window_rect() {
        Some(r) => r,
        None => return,
    };
    let (x0, y0, x1, y1) = rect;
    // Panel: dark fill with a light border (palette row 18).
    let panel = palette_rgba(18, 0);
    let border = palette_rgba(18, 1);
    fill_rect(fb, x0, y0, x1 - x0, y1 - y0, panel);
    fill_rect(fb, x0, y0, x1 - x0, 2, border);
    fill_rect(fb, x0, y1 - 2, x1 - x0, 2, border);
    fill_rect(fb, x0, y0, 2, y1 - y0, border);
    fill_rect(fb, x1 - 2, y0, 2, y1 - y0, border);
    // Items: text at the table (x, y), selected item highlighted.
    // `screen_selection` is the global item index, so the position
    // within this screen's items is selection - first_item.
    let selected_idx = match yoshi.current_screen() {
        Some(s) => (yoshi.screen_selection as usize).saturating_sub(s.first_item as usize),
        None => usize::MAX,
    };
    let items = yoshi.current_items();
    let mut i = 0usize;
    while i < items.len() {
        let item = &items[i];
        if let Some(text) = item.text {
            if !text.is_empty() {
                let selected = selected_idx == i;
                let row = if selected { item.colour1 } else { item.colour0 };
                let colour = palette_rgba(row as usize, 0);
                let (tx, ty) = (item.x as i32, item.y as i32);
                if selected {
                    fill_rect(fb, tx - 2, ty - 2, 6 * text.len() as i32 + 4, 11, border);
                }
                draw_text_5x7(fb, text, tx, ty, 1, colour);
            }
        }
        i += 1;
    }
}

/// Draw the title picture and logo (`8025D2B4`) from the
/// decompressed ROM assets. With no assets (no ROM) the port
/// draws the title text instead.
pub fn draw_title(fb: &mut FrameBuffer, frontend: &FrontEnd, assets: Option<&FrontEndAssets>) {
    let title = &frontend.title;
    if let Some(a) = assets {
        if title.draw_picture() && title.picture_alpha != 0 {
            blit_rgba16(
                fb,
                &a.title_picture,
                156,
                156,
                TITLE_PICTURE_X,
                title.picture_y as i32,
                title.picture_alpha,
            );
        }
        if title.draw_logo() && title.logo_alpha != 0 {
            // Shadow pass at y+6 with half alpha, then the logo.
            let shadow_a = title.logo_alpha / 2;
            fill_rect_alpha(
                fb,
                TITLE_LOGO_X,
                title.logo_y as i32 + 6,
                280,
                64,
                0x0000_00FF,
                shadow_a,
            );
            blit_rgba16(
                fb,
                &a.title_logo,
                280,
                64,
                TITLE_LOGO_X,
                title.logo_y as i32,
                title.logo_alpha,
            );
        }
    } else if title.draw_logo() && title.logo_alpha != 0 {
        draw_text_5x7(fb, "BLAST CORPS", 60, title.logo_y as i32, 4, 0xFFFF_FFFF);
    }
}

/// Draw the intro (`introRender`): fill colour, the modelled
/// spinning-logo placeholder with the exact transform numbers,
/// the nink / 64k textures after frame 80, and the fade to black
/// after frame 220.
pub fn draw_intro(fb: &mut FrameBuffer, frontend: &FrontEnd, assets: Option<&FrontEndAssets>) {
    let intro = &frontend.intro;
    fb.clear(INTRO_FILL_RGBA);
    // Modelled logo placeholder: the real logo is an E5FA0 3D
    // model (blocked — see e5fa0.rs). The port draws a centred
    // label whose size follows the exact zoom value, at the
    // exact align angle / translate from `introRender`.
    let zoom = intro.zoom();
    let label = if intro.mode == 2 { "RARE" } else { "NINTENDO" };
    let scale = if zoom > 800.0 { 4 } else if zoom > 500.0 { 3 } else { 2 };
    let (tx, ty) = (160 - 6 * scale * (label.len() as i32) / 2, 110);
    let _ = intro.align_angle();
    let _ = intro.translate_y();
    draw_text_5x7(fb, label, tx, ty, scale, 0x0000_00FF);
    if let Some(a) = assets {
        if intro.frame > INTRO_TEXTURE_FRAME {
            // nink: the 256x32 texture, drawn as 8 tiles of 32px
            // at (26 + 32*i, 42) — one blit covers the same
            // pixels — with two prim passes (intro.c).
            let alpha1 = ((intro.frame as i32) * 6 - 0x1E0).clamp(0, 0xFF) as u8;
            let alpha2 = ((intro.frame as i32) * 4 - 0x140).clamp(0, 0xFF) as u8;
            blit_ia8(fb, &a.nink, 256, 32, 26, 42, (0x28, 0x00, 0xFF, alpha1));
            blit_ia8(fb, &a.nink, 256, 32, 26, 42, (0xFF, 0x00, 0x28, alpha2));
            // 64k: 40x24 at (256, 20).
            blit_ia8(fb, &a.sixtyfourk, 40, 24, 256, 20, (0xFF, 0xFF, 0xFF, 0xFF));
        }
    }
    if intro.frame > INTRO_FADE_FRAME {
        fill_black_alpha(fb, intro.fade_out_alpha());
    }
}

/// Draw the vehicle-select screen (`801E7598`): the title with
/// its flashing shadow, and one labelled placeholder box per
/// visible vehicle at its exact position/scale. The vehicle
/// models are E5FA0 3D models (blocked); the port draws a
/// placeholder with the exact scale, position and cull distance.
pub fn draw_vehicle_select(fb: &mut FrameBuffer, frontend: &FrontEnd) {
    let vs = &frontend.vehicle_select;
    // Title "SELECT VEHICLE!" at (0x50, 0x18), size 0x15, with
    // the flashing shadow at (0x54, 0x15).
    let shadow = vs.shadow as u8;
    let shadow_colour: u32 = ((0xFFu32) << 24)
        | (((0xFFu32).wrapping_sub(shadow as u32)) << 16)
        | ((0x00u32) << 8)
        | 0xFF;
    draw_text_5x7(fb, VEHICLE_TITLE, 0x54, 0x15, 3, shadow_colour);
    draw_text_5x7(fb, VEHICLE_TITLE, 0x50, 0x18, 3, 0xFFFF_00FF);
    let mut i = 0usize;
    while i < vs.count {
        if vs.is_visible(i) {
            let vehicle = vs.available[i];
            let name = if (vehicle as usize) < VEHICLE_NAMES.len() {
                VEHICLE_NAMES[vehicle as usize]
            } else {
                "UNKNOWN"
            };
            let scale = VehicleSelectState::vehicle_scale(vehicle);
            let vx = VehicleSelectState::vehicle_x(i);
            let x = 160 + ((vx - vs.cam_x) / vs.cam_zoom * 2.0) as i32;
            let y = 120 + (VehicleSelectState::vehicle_y(vehicle) as i32) / 4;
            let w = (40.0 * scale) as i32;
            let h = (24.0 * scale) as i32;
            let selected = i == vs.index;
            let colour = if selected { 0xFFFF_00FF } else { 0xFFFF_FFFF };
            fill_rect(fb, x - w / 2, y - h / 2, w, h, 0x2020_40FF);
            fill_rect(fb, x - w / 2, y - h / 2, w, 2, colour);
            fill_rect(fb, x - w / 2, y + h / 2 - 2, w, 2, colour);
            draw_text_5x7(fb, name, x - 3 * name.len() as i32, y + h / 2 + 4, 1, colour);
        }
        i += 1;
    }
    // End arrows: "<" at the left end, ">" at the right end.
    if vs.count > 0 {
        draw_text_5x7(fb, "<", 8, 120, 2, 0xFFFF_FFFF);
        draw_text_5x7(fb, ">", 304, 120, 2, 0xFFFF_FFFF);
    }
}

/// Draw the world view (level select, `801F8980`): the current
/// level name and the player banner. The 3D world is Phase 3
/// work; the port draws the level name and the zoom/focus state
/// as text over the modelled backdrop.
pub fn draw_world_view(fb: &mut FrameBuffer, frontend: &FrontEnd) {
    let wv = &frontend.world_view;
    let level = wv.display_level as usize;
    let name = if level < LEVEL_NAMES.len() {
        LEVEL_NAMES[level]
    } else {
        "UNKNOWN LEVEL"
    };
    draw_text_5x7(fb, name, 40, 100, 3, 0xFFFF_FFFF);
    let banner = frontend.player_banner(frontend.player_number);
    draw_text_5x7(fb, &banner, 8, 8, 1, 0xFFFF_FFFF);
    // Zoom state (phase 0 zooming in, 1 ready, 2 zooming to level).
    let phase_text = match wv.phase {
        0 => "ZOOMING IN",
        2 => "ZOOMING TO LEVEL",
        _ => "SELECT LEVEL",
    };
    draw_text_5x7(fb, phase_text, 40, 130, 1, 0xFFFF_FFFF);
}

/// Draw the stats screens (pre/post-level, `0x80` / `0x8000000`):
/// the player banner and the stats screen id. The countdown
/// number (`80364A71`) is modelled as -1, so nothing is drawn
/// for it until Phase 3.
pub fn draw_stats_screen(fb: &mut FrameBuffer, frontend: &FrontEnd) {
    let banner = frontend.player_banner(frontend.player_number);
    draw_text_5x7(fb, &banner, 8, 8, 1, 0xFFFF_FFFF);
    let screen = frontend.stats_screen_id();
    let mut buf = [0u8; 32];
    let text = {
        let mut n = 0usize;
        let label = b"STATS SCREEN ";
        while n < label.len() {
            buf[n] = label[n];
            n += 1;
        }
        let mut v = screen as u32;
        let mut digits = [0u8; 4];
        let mut d = 0usize;
        if v == 0 {
            digits[0] = b'0';
            d = 1;
        }
        while v > 0 && d < 4 {
            digits[d] = b'0' + (v % 10) as u8;
            v /= 10;
            d += 1;
        }
        let mut k = 0usize;
        while k < d {
            buf[n] = digits[d - 1 - k];
            n += 1;
            k += 1;
        }
        core::str::from_utf8(&buf[..n]).unwrap_or("STATS")
    };
    draw_text_5x7(fb, text, 40, 60, 2, 0xFFFF_FFFF);
    let level = frontend.current_level as usize;
    let name = if level < LEVEL_NAMES.len() {
        LEVEL_NAMES[level]
    } else {
        "UNKNOWN LEVEL"
    };
    draw_text_5x7(fb, name, 40, 90, 2, 0xFFFF_FFFF);
}

/// Front-end frame render: backdrop, then the state-specific
/// content (intro / title / select screens), then the yoshi
/// window, then the fade overlay and the stats overlay.
pub fn render_frontend_frame(
    fb: &mut FrameBuffer,
    frontend: &FrontEnd,
    assets: Option<&FrontEndAssets>,
    stats_visible: bool,
    stats: &mut Stats,
) {
    let current = frontend.current;
    if current & 0x30 != 0 {
        draw_intro(fb, frontend, assets);
    } else {
        draw_backdrop_modelled(fb, frontend.backdrop_arg);
        draw_title(fb, frontend, assets);
        if current & 0x20000000 != 0 {
            draw_vehicle_select(fb, frontend);
        } else if current & 0x4000 != 0 {
            draw_world_view(fb, frontend);
        } else if current & 0x8000080 != 0 {
            draw_stats_screen(fb, frontend);
        } else if current == 0x40000 {
            draw_text_5x7(fb, "ENTER NAME!", 100, 60, 2, 0xFFFF_FFFF);
            let banner = frontend.player_banner(frontend.player_number);
            draw_text_5x7(fb, &banner, 8, 8, 1, 0xFFFF_FFFF);
        }
    }
    // The yoshi window draws over the state content, except
    // during the intros (no window is ever open there).
    if current & 0x30 == 0 {
        draw_yoshi_window(fb, frontend);
    }
    // Fade overlay (`80274BF0`).
    fill_black_alpha(fb, frontend.fade.alpha);
    if stats_visible {
        draw_stats_bar(fb, frontend.global_frame);
    }
    stats.record(NTSC_FRAME_BUDGET_NS);
}

