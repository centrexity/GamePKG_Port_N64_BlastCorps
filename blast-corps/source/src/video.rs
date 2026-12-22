// SIMD-accelerated N64 VI / RDP framebuffer -> RGBA8 extraction and resizable window scaling.
// Uses GamePKG compile-time SIMD (`simd_u32x8_*`) lowering to AVX2 / SSE2 / NEON / scalar.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;
use crate::n64::N64;

pub fn clamp_scale(scale: u32) -> u32 {
    if scale < 1 {
        1
    } else if scale > 4 {
        4
    } else {
        scale
    }
}

pub fn clear_rgba(dst: &mut [u8], width: usize, height: usize, rgba: u32) {
    let r = ((rgba >> 24) & 0xFF) as u8;
    let g = ((rgba >> 16) & 0xFF) as u8;
    let b = ((rgba >> 8) & 0xFF) as u8;
    let a = (rgba & 0xFF) as u8;
    let total = (width * height * 4).min(dst.len());
    let mut i = 0usize;
    while i + 4 <= total {
        dst[i] = r;
        dst[i + 1] = g;
        dst[i + 2] = b;
        dst[i + 3] = a;
        i += 4;
    }
}

// Compute aspect-preserving destination rect inside any independently resizable window.
// Supports 4:3 N64 CRT presentation (default) or 16:9 widescreen presentation.
pub fn fit_aspect_rect(win_w: u32, win_h: u32, widescreen: bool) -> [f32; 4] {
    if win_w == 0 || win_h == 0 {
        return [0.0, 0.0, 640.0, 480.0];
    }
    let ww = win_w as f32;
    let wh = win_h as f32;
    let target_aspect = if widescreen { 16.0 / 9.0 } else { 4.0 / 3.0 };
    let win_aspect = ww / wh;
    if win_aspect > target_aspect {
        let draw_w = wh * target_aspect;
        let x = (ww - draw_w) * 0.5;
        [x, 0.0, draw_w, wh]
    } else {
        let draw_h = ww / target_aspect;
        let y = (wh - draw_h) * 0.5;
        [0.0, y, ww, draw_h]
    }
}

// Convert 8 N64 RGBA16 (RRRRRGGGGGBBBBBA) pixels to 8 packed RGBA8 u32s via 8-lane SIMD.
fn convert_8_rgba16_to_rgba8(src: [u32; 8], out: &mut [u8]) {
    let mr = [0xF800u32; 8];
    let mg = [0x07C0u32; 8];
    let mb = [0x003Eu32; 8];
    let mlo = [0x0007_0707u32; 8];
    let alpha = [0xFF00_0000u32; 8];

    // Pack R in bits 0..7, G in bits 8..15, B in bits 16..23, A=255 in bits 24..31
    let r_hi = gamepkg::simd_u32x8_shr(gamepkg::simd_u32x8_and(src, mr), 8); // R5 << 3
    let g_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mg), 5); // G5 << 11
    let b_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mb), 18); // B5 << 19
    let hi = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(r_hi, g_hi), b_hi);
    let lo = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(hi, 5), mlo);
    let packed = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(hi, lo), alpha);

    let mut k = 0usize;
    while k < 8 {
        let b = u32::to_le_bytes(packed[k]);
        let o = k * 4;
        out[o] = b[0];
        out[o + 1] = b[1];
        out[o + 2] = b[2];
        out[o + 3] = b[3];
        k += 1;
    }
}

// Extract the active N64 frame at true internal resolution `(base_w * scale) x (base_h * scale)`
// into `out` RGBA8 bytes. Returns `(out_w, out_h)`.
pub fn render_n64_rgba(n64: &N64, out: &mut Vec<u8>) -> (u32, u32) {
    let vi_type = n64.hw.vi_status & 3;
    let vi_origin = n64.hw.vi_origin & 0x007F_FFFF;

    // 1. Prefer the hi-res RDP framebuffer slot matching the active VI_ORIGIN
    if vi_type >= 2 {
        if let Some(slot) = n64.rdp.find_slot_for_vi(vi_origin) {
            let w = slot.width;
            let h = slot.height;
            let need = (w as usize) * (h as usize) * 4;
            if out.len() != need {
                out.resize(need, 0u8);
            }
            let total = (w as usize) * (h as usize);
            let src = &slot.pixels[..total];
            let mut src_chunks = src.chunks_exact(8);
            let mut dst_chunks = out.chunks_exact_mut(32);
            loop {
                let s = match src_chunks.next() {
                    Some(v) => v,
                    None => break,
                };
                let d = match dst_chunks.next() {
                    Some(v) => v,
                    None => break,
                };
                d[0..4].copy_from_slice(&u32::to_le_bytes(s[0]));
                d[4..8].copy_from_slice(&u32::to_le_bytes(s[1]));
                d[8..12].copy_from_slice(&u32::to_le_bytes(s[2]));
                d[12..16].copy_from_slice(&u32::to_le_bytes(s[3]));
                d[16..20].copy_from_slice(&u32::to_le_bytes(s[4]));
                d[20..24].copy_from_slice(&u32::to_le_bytes(s[5]));
                d[24..28].copy_from_slice(&u32::to_le_bytes(s[6]));
                d[28..32].copy_from_slice(&u32::to_le_bytes(s[7]));
            }
            let rem_s = src_chunks.remainder();
            let rem_d = dst_chunks.into_remainder();
            let mut k = 0usize;
            while k < rem_s.len() {
                let b = u32::to_le_bytes(rem_s[k]);
                let o = k * 4;
                if o + 4 <= rem_d.len() {
                    rem_d[o] = b[0];
                    rem_d[o + 1] = b[1];
                    rem_d[o + 2] = b[2];
                    rem_d[o + 3] = b[3];
                }
                k += 1;
            }
            return (w, h);
        }
    }

    // 2. Fallback: convert direct RDRAM VI framebuffer (if CPU wrote directly or blanking)
    let w = if n64.hw.vi_width >= 160 && n64.hw.vi_width <= 640 {
        n64.hw.vi_width
    } else {
        320
    };
    let h = if w <= 320 { 240u32 } else { 480u32 };
    let need = (w as usize) * (h as usize) * 4;
    if out.len() != need {
        out.resize(need, 0u8);
    }

    if vi_type < 2 || vi_origin == 0 {
        clear_rgba(out, w as usize, h as usize, 0x0000_00FF);
        return (w, h);
    }

    let base = vi_origin as usize;
    if vi_type == 3 {
        // RGBA32 in RDRAM
        let total = (w as usize) * (h as usize);
        if base + total * 4 <= n64.rdram.len() {
            let mut i = 0usize;
            while i < total {
                let s = base + i * 4;
                let o = i * 4;
                out[o] = n64.rdram[s];
                out[o + 1] = n64.rdram[s + 1];
                out[o + 2] = n64.rdram[s + 2];
                out[o + 3] = 255;
                i += 1;
            }
        }
    } else {
        // RGBA16 in RDRAM -> 8-lane SIMD conversion
        let total = (w as usize) * (h as usize);
        if base + total * 2 <= n64.rdram.len() {
            let mut i = 0usize;
            while i + 8 <= total {
                let mut batch = [0u32; 8];
                let mut k = 0usize;
                while k < 8 {
                    let s = base + (i + k) * 2;
                    batch[k] = u16::from_be_bytes([n64.rdram[s], n64.rdram[s + 1]]) as u32;
                    k += 1;
                }
                convert_8_rgba16_to_rgba8(batch, &mut out[i * 4..(i + 8) * 4]);
                i += 8;
            }
            while i < total {
                let s = base + i * 2;
                let v = u16::from_be_bytes([n64.rdram[s], n64.rdram[s + 1]]);
                let r5 = ((v >> 11) & 31) as u8;
                let g5 = ((v >> 6) & 31) as u8;
                let b5 = ((v >> 1) & 31) as u8;
                let o = i * 4;
                out[o] = (r5 << 3) | (r5 >> 2);
                out[o + 1] = (g5 << 3) | (g5 >> 2);
                out[o + 2] = (b5 << 3) | (b5 >> 2);
                out[o + 3] = 255;
                i += 1;
            }
        }
    }
    (w, h)
}
