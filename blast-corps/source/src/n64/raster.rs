//! Software rasterizer for the in-game RSP/RDP path.
//!
//! This is the RDP reimplemented in Rust (via GamePKG's
//! framebuffer): a 320x240 RGBA8 colour buffer plus a z-buffer,
//! fed by the F3D interpreter (`crate::n64::f3d`). It implements
//! the RDP behaviours the game relies on for level geometry:
//!   - perspective-correct texture mapping (the RDP's signature
//!     feature: s/w, t/w and 1/w are interpolated, then divided
//!     per pixel), affine (screen-space) Gouraud shading,
//!   - z-buffering (less-than compare, like the RDP's default),
//!   - texture filtering: bilinear (G_TF_BILERP, the default)
//!     or point (G_TF_POINT),
//!   - the colour combiner in its general form,
//!     colour = (A - B) * C + D, over the sources the game
//!     uses (0, TEXEL0, PRIMITIVE, SHADE, ENVIRONMENT, 1),
//!   - fog blending toward the fog colour,
//!   - texture formats RGBA16, RGBA32, IA8, IA16, I8, CI8/CI4
//!     (via a loaded TLUT), in the RDP's row-major decoded
//!     layout (the blast decoder produces un-swizzled images;
//!     decoded size = w * h * depth / 8, verified in
//!     `crate::n64::blast`).
//! The RDP works in 1/4-pixel subpixels; this rasterizer works
//! in float screen space (the interpreter has already applied
//! the viewport transform) and snaps to pixel centres.

use crate::render::{FrameBuffer, FB_HEIGHT, FB_WIDTH};

/// Texture formats (RDP `G_IM_FMT` / `G_IM_SIZ`).
pub const FMT_RGBA: u8 = 0;
pub const FMT_YUV: u8 = 1;
pub const FMT_CI: u8 = 2;
pub const FMT_IA: u8 = 3;
pub const FMT_I: u8 = 4;
pub const SIZE_4B: u8 = 0;
pub const SIZE_8B: u8 = 1;
pub const SIZE_16B: u8 = 2;
pub const SIZE_32B: u8 = 3;

/// Combiner sources (`G_CCMUX_*` / `G_ACMUX_*` values, from
/// `include/2.0D/PR/gbi.h`). Note the "0" constant is encoded
/// as 31 in the 5-bit C slot, 15 in the 4-bit A/B slots and 7
/// in the 3-bit D slot (truncation of `G_CCMUX_0` = 31) — the
/// resolver below treats those as 0, and K4/K5 as 0 (the game
/// leaves the K registers at 0 for level geometry).
pub const MUX_COMBINED: u8 = 0;
pub const MUX_TEXEL0: u8 = 1;
pub const MUX_TEXEL1: u8 = 2;
pub const MUX_PRIMITIVE: u8 = 3;
pub const MUX_SHADE: u8 = 4;
pub const MUX_ENVIRONMENT: u8 = 5;
pub const MUX_CENTER: u8 = 6;
pub const MUX_K4: u8 = 7;
pub const MUX_TEXEL0_ALPHA: u8 = 8;
pub const MUX_TEXEL1_ALPHA: u8 = 9;
pub const MUX_PRIMITIVE_ALPHA: u8 = 10;
pub const MUX_SHADE_ALPHA: u8 = 11;
pub const MUX_ENV_ALPHA: u8 = 12;
pub const MUX_K5: u8 = 15;
pub const MUX_ZERO_C: u8 = 31;
/// Alpha muxes: 0 COMBINED, 1 TEXEL0, 2 TEXEL1, 3 PRIMITIVE,
/// 4 SHADE, 5 ENVIRONMENT, 6 = 1, 7 = 0 (`G_ACMUX_*`).
pub const AMUX_ONE: u8 = 6;
pub const AMUX_ZERO: u8 = 7;

/// A decoded texture, ready to sample. `data` is row-major in
/// the texture's native format; `width`/`height` come from the
/// tile's SETTILESIZE (the game is authoritative there).
pub struct Texture {
    pub fmt: u8,
    pub size: u8,
    pub width: u16,
    pub height: u16,
    pub data: Vec<u8>,
    /// TLUT for CI textures (RGBA16 entries, big-endian).
    pub tlut: Vec<u8>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Texture {
    fn clone(&self) -> Self {
        Self {
            fmt: self.fmt.clone(),
            size: self.size.clone(),
            width: self.width.clone(),
            height: self.height.clone(),
            data: self.data.clone(),
            tlut: self.tlut.clone(),
        }
    }
}
impl core::fmt::Debug for Texture {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Texture")
            .field("fmt", &self.fmt)
            .field("size", &self.size)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("data", &self.data)
            .field("tlut", &self.tlut)
            .finish()
    }
}

impl Texture {
    /// Bytes per texel for this format/size.
    pub fn bytes_per_texel(&self) -> usize {
        if self.size == SIZE_4B {
            0
        } else if self.size == SIZE_8B {
            1
        } else if self.size == SIZE_16B {
            2
        } else {
            4
        }
    }

    /// Sample one texel as (r, g, b, a) in 0..255.
    pub fn texel(&self, s: i32, t: i32) -> (u8, u8, u8, u8) {
        let w = self.width as i32;
        let h = self.height as i32;
        if w <= 0 || h <= 0 {
            return (255, 0, 255, 255);
        }
        let mut x = s;
        let mut y = t;
        // Clamp (the game's tiles use G_TX_CLAMP for level
        // textures; wrap is handled by the caller when the tile
        // says so — see `sample`).
        if x < 0 {
            x = 0;
        }
        if x >= w {
            x = w - 1;
        }
        if y < 0 {
            y = 0;
        }
        if y >= h {
            y = h - 1;
        }
        let idx = (y * w + x) as usize;
        if self.fmt == FMT_RGBA && self.size == SIZE_16B {
            let off = idx * 2;
            if off + 1 >= self.data.len() {
                return (255, 0, 255, 255);
            }
            let px = ((self.data[off] as u16) << 8) | self.data[off + 1] as u16;
            let r = (((px >> 11) & 0x1F) as u8) << 3 | (((px >> 11) & 0x1F) as u8) >> 2;
            let g = (((px >> 6) & 0x1F) as u8) << 3 | (((px >> 6) & 0x1F) as u8) >> 2;
            let b = (((px >> 1) & 0x1F) as u8) << 3 | (((px >> 1) & 0x1F) as u8) >> 2;
            let a = if px & 1 != 0 { 255 } else { 0 };
            (r, g, b, a)
        } else if self.fmt == FMT_RGBA && self.size == SIZE_32B {
            let off = idx * 4;
            if off + 3 >= self.data.len() {
                return (255, 0, 255, 255);
            }
            (self.data[off], self.data[off + 1], self.data[off + 2], self.data[off + 3])
        } else if self.fmt == FMT_IA && self.size == SIZE_8B {
            let off = idx;
            if off >= self.data.len() {
                return (255, 0, 255, 255);
            }
            let v = self.data[off];
            let intensity = (v >> 4) * 17;
            let alpha = (v & 0x0F) * 17;
            (intensity, intensity, intensity, alpha)
        } else if self.fmt == FMT_IA && self.size == SIZE_16B {
            let off = idx * 2;
            if off + 1 >= self.data.len() {
                return (255, 0, 255, 255);
            }
            let v = self.data[off];
            let a = self.data[off + 1];
            (v, v, v, a)
        } else if self.fmt == FMT_I && self.size == SIZE_8B {
            let off = idx;
            if off >= self.data.len() {
                return (255, 0, 255, 255);
            }
            let v = self.data[off];
            (v, v, v, 255)
        } else if self.fmt == FMT_CI && (self.size == SIZE_8B || self.size == SIZE_4B) {
            let index: usize = if self.size == SIZE_8B {
                if idx >= self.data.len() {
                    return (255, 0, 255, 255);
                }
                self.data[idx] as usize
            } else {
                let byte = if idx / 2 >= self.data.len() {
                    return (255, 0, 255, 255);
                } else {
                    self.data[idx / 2]
                };
                if idx % 2 == 0 {
                    (byte >> 4) as usize
                } else {
                    (byte & 0x0F) as usize
                }
            };
            let off = index * 2;
            if off + 1 >= self.tlut.len() {
                return (255, 0, 255, 255);
            }
            let px = ((self.tlut[off] as u16) << 8) | self.tlut[off + 1] as u16;
            let r = (((px >> 11) & 0x1F) as u8) << 3 | (((px >> 11) & 0x1F) as u8) >> 2;
            let g = (((px >> 6) & 0x1F) as u8) << 3 | (((px >> 6) & 0x1F) as u8) >> 2;
            let b = (((px >> 1) & 0x1F) as u8) << 3 | (((px >> 1) & 0x1F) as u8) >> 2;
            let a = if px & 1 != 0 { 255 } else { 0 };
            (r, g, b, a)
        } else {
            (255, 0, 255, 255)
        }
    }

    /// Bilinear sample at fractional texel coords.
    pub fn sample_bilinear(&self, s: f32, t: f32) -> (u8, u8, u8, u8) {
        let s0 = s.floor() as i32;
        let t0 = t.floor() as i32;
        let fs = s - s0 as f32;
        let ft = t - t0 as f32;
        let (r00, g00, b00, a00) = self.texel(s0, t0);
        let (r10, g10, b10, a10) = self.texel(s0 + 1, t0);
        let (r01, g01, b01, a01) = self.texel(s0, t0 + 1);
        let (r11, g11, b11, a11) = self.texel(s0 + 1, t0 + 1);
        let lerp = |a: u8, b: u8, f: f32| -> u8 { (a as f32 + (b as f32 - a as f32) * f) as u8 };
        let top_r = lerp(r00, r10, fs);
        let top_g = lerp(g00, g10, fs);
        let top_b = lerp(b00, b10, fs);
        let top_a = lerp(a00, a10, fs);
        let bot_r = lerp(r01, r11, fs);
        let bot_g = lerp(g01, g11, fs);
        let bot_b = lerp(b01, b11, fs);
        let bot_a = lerp(a01, a11, fs);
        (
            lerp(top_r, bot_r, ft),
            lerp(top_g, bot_g, ft),
            lerp(top_b, bot_b, ft),
            lerp(top_a, bot_a, ft),
        )
    }
}

/// One screen-space vertex for the rasterizer.
pub struct ScreenVert {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub s: f32,
    pub t: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    pub fog: f32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ScreenVert {
    fn clone(&self) -> Self {
        Self {
            x: self.x.clone(),
            y: self.y.clone(),
            z: self.z.clone(),
            w: self.w.clone(),
            s: self.s.clone(),
            t: self.t.clone(),
            r: self.r.clone(),
            g: self.g.clone(),
            b: self.b.clone(),
            a: self.a.clone(),
            fog: self.fog.clone(),
        }
    }
}
impl Copy for ScreenVert {}
impl core::fmt::Debug for ScreenVert {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ScreenVert")
            .field("x", &self.x)
            .field("y", &self.y)
            .field("z", &self.z)
            .field("w", &self.w)
            .field("s", &self.s)
            .field("t", &self.t)
            .field("r", &self.r)
            .field("g", &self.g)
            .field("b", &self.b)
            .field("a", &self.a)
            .field("fog", &self.fog)
            .finish()
    }
}

/// Combiner state for one draw (colour + alpha).
pub struct Combiner {
    pub a_rgb: u8,
    pub b_rgb: u8,
    pub c_rgb: u8,
    pub d_rgb: u8,
    pub a_a: u8,
    pub b_a: u8,
    pub c_a: u8,
    pub d_a: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Combiner {
    fn clone(&self) -> Self {
        Self {
            a_rgb: self.a_rgb.clone(),
            b_rgb: self.b_rgb.clone(),
            c_rgb: self.c_rgb.clone(),
            d_rgb: self.d_rgb.clone(),
            a_a: self.a_a.clone(),
            b_a: self.b_a.clone(),
            c_a: self.c_a.clone(),
            d_a: self.d_a.clone(),
        }
    }
}
impl Copy for Combiner {}
impl core::fmt::Debug for Combiner {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Combiner")
            .field("a_rgb", &self.a_rgb)
            .field("b_rgb", &self.b_rgb)
            .field("c_rgb", &self.c_rgb)
            .field("d_rgb", &self.d_rgb)
            .field("a_a", &self.a_a)
            .field("b_a", &self.b_a)
            .field("c_a", &self.c_a)
            .field("d_a", &self.d_a)
            .finish()
    }
}

impl Combiner {
    /// (0, 0, 0, SHADE): flat vertex colour. The source
    /// must sit in the D slot: (A-B)*C+D with C = 0 gives
    /// 0 no matter what A is.
    pub fn shade() -> Combiner {
        Combiner { a_rgb: MUX_K5, b_rgb: MUX_K5, c_rgb: MUX_ZERO_C, d_rgb: MUX_SHADE, a_a: AMUX_ZERO, b_a: AMUX_ZERO, c_a: AMUX_ZERO, d_a: MUX_SHADE }
    }
    /// (TEXEL0, 0, SHADE, 0): modulated texture.
    pub fn texel_shade() -> Combiner {
        Combiner { a_rgb: MUX_TEXEL0, b_rgb: MUX_K5, c_rgb: MUX_SHADE, d_rgb: MUX_K4, a_a: MUX_TEXEL0, b_a: AMUX_ZERO, c_a: MUX_SHADE, d_a: AMUX_ZERO }
    }
    /// (0, 0, 0, TEXEL0): raw texture.
    pub fn texel() -> Combiner {
        Combiner { a_rgb: MUX_K5, b_rgb: MUX_K5, c_rgb: MUX_ZERO_C, d_rgb: MUX_TEXEL0, a_a: AMUX_ZERO, b_a: AMUX_ZERO, c_a: AMUX_ZERO, d_a: MUX_TEXEL0 }
    }
    /// (0, 0, 0, PRIMITIVE): flat primitive colour.
    pub fn primitive() -> Combiner {
        Combiner { a_rgb: MUX_K5, b_rgb: MUX_K5, c_rgb: MUX_ZERO_C, d_rgb: MUX_PRIMITIVE, a_a: AMUX_ZERO, b_a: AMUX_ZERO, c_a: AMUX_ZERO, d_a: MUX_PRIMITIVE }
    }
}

/// How a combiner source is resolved to a value. `combined`
/// is the previous cycle's output (0 for cycle 0); `texel1`
/// is the second texture unit's texel (unused by the game for
/// level geometry, treated as texel0's alpha sources only).
fn mux_value(mux: u8, texel: (u8, u8, u8, u8), texel1: (u8, u8, u8, u8), shade: (u8, u8, u8, u8), prim: (u8, u8, u8, u8), env: (u8, u8, u8, u8), combined: (u8, u8, u8, u8), chan: usize) -> u8 {
    let pick = |v: (u8, u8, u8, u8)| -> u8 {
        if chan == 0 {
            v.0
        } else if chan == 1 {
            v.1
        } else if chan == 2 {
            v.2
        } else {
            v.3
        }
    };
    if chan == 3 {
        // Alpha muxes are 3-bit: 0 COMBINED, 1 TEXEL0,
        // 2 TEXEL1, 3 PRIMITIVE, 4 SHADE, 5 ENVIRONMENT,
        // 6 = 1, 7 = 0.
        if mux == MUX_COMBINED {
            pick(combined)
        } else if mux == MUX_TEXEL0 {
            texel.3
        } else if mux == MUX_TEXEL1 {
            texel1.3
        } else if mux == MUX_PRIMITIVE {
            prim.3
        } else if mux == MUX_SHADE {
            shade.3
        } else if mux == MUX_ENVIRONMENT {
            env.3
        } else if mux == AMUX_ONE {
            255
        } else {
            0
        }
    } else if mux == MUX_COMBINED {
        pick(combined)
    } else if mux == MUX_TEXEL0 {
        pick(texel)
    } else if mux == MUX_TEXEL1 {
        pick(texel1)
    } else if mux == MUX_PRIMITIVE {
        pick(prim)
    } else if mux == MUX_SHADE {
        pick(shade)
    } else if mux == MUX_ENVIRONMENT {
        pick(env)
    } else if mux == MUX_CENTER {
        128
    } else if mux == MUX_TEXEL0_ALPHA {
        texel.3
    } else if mux == MUX_TEXEL1_ALPHA {
        texel1.3
    } else if mux == MUX_PRIMITIVE_ALPHA {
        prim.3
    } else if mux == MUX_SHADE_ALPHA {
        shade.3
    } else if mux == MUX_ENV_ALPHA {
        env.3
    } else {
        0
    }
}

/// The RDP combiner: colour = (A - B) * C + D, per channel.
/// `combined` is the previous cycle's output (pass (0,0,0,0)
/// for a 1-cycle combine).
pub fn combine(comb: &Combiner, texel: (u8, u8, u8, u8), texel1: (u8, u8, u8, u8), shade: (u8, u8, u8, u8), prim: (u8, u8, u8, u8), env: (u8, u8, u8, u8), combined: (u8, u8, u8, u8)) -> (u8, u8, u8, u8) {
    let mut out: [u8; 4] = [0; 4];
    let mut chan = 0usize;
    while chan < 4 {
        let (a, b, c, d) = if chan == 3 {
            (comb.a_a, comb.b_a, comb.c_a, comb.d_a)
        } else {
            (comb.a_rgb, comb.b_rgb, comb.c_rgb, comb.d_rgb)
        };
        let av = mux_value(a, texel, texel1, shade, prim, env, combined, chan) as f32;
        let bv = mux_value(b, texel, texel1, shade, prim, env, combined, chan) as f32;
        let cv = mux_value(c, texel, texel1, shade, prim, env, combined, chan) as f32;
        let dv = mux_value(d, texel, texel1, shade, prim, env, combined, chan) as f32;
        let mut v = (av - bv) * cv / 255.0 + dv;
        if v < 0.0 {
            v = 0.0;
        }
        if v > 255.0 {
            v = 255.0;
        }
        out[chan] = v as u8;
        chan += 1;
    }
    (out[0], out[1], out[2], out[3])
}

/// Per-combiner evaluation plan (Phase 7, P1+P2).
///
/// For each channel, `fold_d[ch]` is `Some(d_mux)` when the channel
/// output is exactly the D source: either C resolves to 0 (so
/// `(A-B)*0/255+D = D`) or A and B are the same mux (so `(A-B) = 0`
/// and the result is D). Both identities are exact in f32 for
/// u8-valued sources (finite, no NaN/inf): `(av-bv)*0.0` is
/// `0.0` (or `-0.0`, which still adds to `dv` exactly), and
/// `0.0*cv/255.0+dv` is `dv`; `dv` is in 0..=255 so the clamp
/// and the `as u8` truncation are identities. The `uses_*` flags
/// say which per-pixel inputs the plan actually reads, so the
/// rasterizer can skip the rest (texel samples, shade
/// interpolation, s/t divisions) — an unused value never reaches
/// any output.
struct CombPlan {
    fold_d: [Option<u8>; 4],
    uses_tex0: bool,
    uses_tex1: bool,
    uses_shade: bool,
    uses_combined: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CombPlan {
    fn clone(&self) -> Self {
        Self {
            fold_d: self.fold_d.clone(),
            uses_tex0: self.uses_tex0.clone(),
            uses_tex1: self.uses_tex1.clone(),
            uses_shade: self.uses_shade.clone(),
            uses_combined: self.uses_combined.clone(),
        }
    }
}
impl Copy for CombPlan {}
impl core::fmt::Debug for CombPlan {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CombPlan")
            .field("fold_d", &self.fold_d)
            .field("uses_tex0", &self.uses_tex0)
            .field("uses_tex1", &self.uses_tex1)
            .field("uses_shade", &self.uses_shade)
            .field("uses_combined", &self.uses_combined)
            .finish()
    }
}

/// Sources a mux can read, for the plan's `uses_*` accounting.
const SRC_NONE: u8 = 0;
const SRC_TEX0: u8 = 1;
const SRC_TEX1: u8 = 2;
const SRC_SHADE: u8 = 3;
const SRC_COMBINED: u8 = 4;

/// Does this rgb-channel mux resolve to 0 for every input?
/// Mirrors `mux_value`'s rgb branch: every mux id not listed
/// there as a source or a constant falls through to 0.
fn mux_rgb_is_zero(mux: u8) -> bool {
    !matches!(
        mux,
        MUX_COMBINED
            | MUX_TEXEL0
            | MUX_TEXEL1
            | MUX_PRIMITIVE
            | MUX_SHADE
            | MUX_ENVIRONMENT
            | MUX_CENTER
            | MUX_TEXEL0_ALPHA
            | MUX_TEXEL1_ALPHA
            | MUX_PRIMITIVE_ALPHA
            | MUX_SHADE_ALPHA
            | MUX_ENV_ALPHA
    )
}

/// Does this alpha-channel mux resolve to 0 for every input?
/// Mirrors `mux_value`'s alpha branch: ids 0..=6 resolve to a
/// source or to 255; anything else is 0.
fn mux_a_is_zero(mux: u8) -> bool {
    mux > AMUX_ONE
}

/// Which per-pixel source a mux reads (`SRC_*`), or `SRC_NONE`
/// for constants (0, 1, 128) and for the cycle-0 COMBINED input,
/// which is the constant (0,0,0,0).
fn mux_source(mux: u8, chan: usize, is_cycle0: bool) -> u8 {
    if is_cycle0 && mux == MUX_COMBINED {
        return SRC_NONE;
    }
    if chan == 3 {
        match mux {
            MUX_COMBINED => SRC_COMBINED,
            MUX_TEXEL0 => SRC_TEX0,
            MUX_TEXEL1 => SRC_TEX1,
            MUX_PRIMITIVE => SRC_NONE,
            MUX_SHADE => SRC_SHADE,
            MUX_ENVIRONMENT => SRC_NONE,
            _ => SRC_NONE,
        }
    } else {
        match mux {
            MUX_COMBINED => SRC_COMBINED,
            MUX_TEXEL0 | MUX_TEXEL0_ALPHA => SRC_TEX0,
            MUX_TEXEL1 | MUX_TEXEL1_ALPHA => SRC_TEX1,
            MUX_PRIMITIVE | MUX_PRIMITIVE_ALPHA => SRC_NONE,
            MUX_SHADE | MUX_SHADE_ALPHA => SRC_SHADE,
            MUX_ENVIRONMENT | MUX_ENV_ALPHA => SRC_NONE,
            _ => SRC_NONE,
        }
    }
}

fn plan_combiner(comb: &Combiner, is_cycle0: bool) -> CombPlan {
    let mut fold_d: [Option<u8>; 4] = [None; 4];
    let mut uses_tex0 = false;
    let mut uses_tex1 = false;
    let mut uses_shade = false;
    let mut uses_combined = false;
    let mark = |src: u8, uses_tex0: &mut bool, uses_tex1: &mut bool, uses_shade: &mut bool, uses_combined: &mut bool| {
        match src {
            SRC_TEX0 => *uses_tex0 = true,
            SRC_TEX1 => *uses_tex1 = true,
            SRC_SHADE => *uses_shade = true,
            SRC_COMBINED => *uses_combined = true,
            _ => {}
        }
    };
    let mut chan = 0usize;
    while chan < 4 {
        let (a, b, c, d) = if chan == 3 {
            (comb.a_a, comb.b_a, comb.c_a, comb.d_a)
        } else {
            (comb.a_rgb, comb.b_rgb, comb.c_rgb, comb.d_rgb)
        };
        // A mux resolves to 0 when it is a zero mux, or (cycle 0
        // only) the COMBINED input, which is the constant 0.
        let is_zero = |mux: u8| -> bool {
            if is_cycle0 && mux == MUX_COMBINED {
                return true;
            }
            if chan == 3 {
                mux_a_is_zero(mux)
            } else {
                mux_rgb_is_zero(mux)
            }
        };
        let c_zero = is_zero(c);
        let ab_same = a == b;
        let ab_both_zero = is_zero(a) && is_zero(b);
        if c_zero || ab_same || ab_both_zero {
            fold_d[chan] = Some(d);
            mark(
                mux_source(d, chan, is_cycle0),
                &mut uses_tex0,
                &mut uses_tex1,
                &mut uses_shade,
                &mut uses_combined,
            );
        } else {
            for mux in [a, b, c, d] {
                mark(
                    mux_source(mux, chan, is_cycle0),
                    &mut uses_tex0,
                    &mut uses_tex1,
                    &mut uses_shade,
                    &mut uses_combined,
                );
            }
        }
        chan += 1;
    }
    CombPlan {
        fold_d,
        uses_tex0,
        uses_tex1,
        uses_shade,
        uses_combined,
    }
}

/// Phase 8J (P8): combiner shapes the game actually uses.
///
/// A pixel-weighted census (5 profile levels, 360 frames
/// each) found only five distinct (comb0, comb1) pairs, all
/// reducing to one of four net formulas: texel*shade modulate
/// with three alpha variants, or black with shade alpha. Each
/// is evaluated with exact integer arithmetic (`eval_shape`),
/// which is bit-identical to the f32 `(A-B)*C/255+D` formula.
/// Anything else classifies as `Other` and uses the general
/// `eval_combiner` path, so a combiner the census missed
/// costs speed, never correctness.
///
/// Bit-exactness proof for the integer product `(t*s)/255`:
/// the f32 formula computes `((t as f32 - 0.0) * s as f32)
/// / 255.0 + 0.0`, clamped to [0, 255], then truncated to u8.
/// `t*s <= 65025 < 2^24`, so the product is exact in f32;
/// dividing by 255.0 rounds to the nearest f32, which is at
/// most half an ulp (<= 2^-17 for values in [0, 255]) from the
/// exact quotient `t*s/255`. That quotient is a multiple of
/// 1/255, so its distance to the nearest integer is either 0
/// (exact integer, where both agree) or >= 1/255 >> half an
/// ulp — the f32 rounding can never cross an integer
/// boundary, so truncating the rounded value equals the
/// integer division. The same argument covers the alpha
/// product `(texel.a*shade.a)/255`.
enum CombShape {
    /// rgb = texel*shade, alpha = 0.
    ModulateA0,
    /// rgb = texel*shade, alpha = shade.a.
    ModulateAShade,
    /// rgb = texel*shade, alpha = texel.a*shade.a.
    ModulateAProd,
    /// rgb = texel, alpha = shade.a.
    TexelAShade,
    /// rgb = 0, alpha = shade.a.
    BlackAShade,
    /// Not a fast shape: use eval_combiner.
    Other,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CombShape {
    fn clone(&self) -> Self {
        match self {
            Self::ModulateA0 => Self::ModulateA0,
            Self::ModulateAShade => Self::ModulateAShade,
            Self::ModulateAProd => Self::ModulateAProd,
            Self::TexelAShade => Self::TexelAShade,
            Self::BlackAShade => Self::BlackAShade,
            Self::Other => Self::Other,
        }
    }
}
impl Copy for CombShape {}
impl core::fmt::Debug for CombShape {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ModulateA0 => f.write_str("ModulateA0"),
            Self::ModulateAShade => f.write_str("ModulateAShade"),
            Self::ModulateAProd => f.write_str("ModulateAProd"),
            Self::TexelAShade => f.write_str("TexelAShade"),
            Self::BlackAShade => f.write_str("BlackAShade"),
            Self::Other => f.write_str("Other"),
        }
    }
}
impl PartialEq for CombShape {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::ModulateA0, Self::ModulateA0) => true,
            (Self::ModulateAShade, Self::ModulateAShade) => true,
            (Self::ModulateAProd, Self::ModulateAProd) => true,
            (Self::TexelAShade, Self::TexelAShade) => true,
            (Self::BlackAShade, Self::BlackAShade) => true,
            (Self::Other, Self::Other) => true,
            _ => false,
        }
    }
}
impl Eq for CombShape {}

/// One channel's integer product, bit-identical to the f32
/// combiner formula for the (A-0)*C+0 shape (see above).
fn mul255(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32) / 255) as u8
}

/// Evaluate a fast-shape combiner. Only called for the four
/// fast shapes (callers fall back to `eval_combiner` for
/// `Other`).
fn eval_shape(shape: CombShape, texel: (u8, u8, u8, u8), shade: (u8, u8, u8, u8)) -> (u8, u8, u8, u8) {
    match shape {
        CombShape::ModulateA0 => (
            mul255(texel.0, shade.0),
            mul255(texel.1, shade.1),
            mul255(texel.2, shade.2),
            0,
        ),
        CombShape::ModulateAShade => (
            mul255(texel.0, shade.0),
            mul255(texel.1, shade.1),
            mul255(texel.2, shade.2),
            shade.3,
        ),
        CombShape::ModulateAProd => (
            mul255(texel.0, shade.0),
            mul255(texel.1, shade.1),
            mul255(texel.2, shade.2),
            mul255(texel.3, shade.3),
        ),
        CombShape::TexelAShade => (texel.0, texel.1, texel.2, shade.3),
        CombShape::BlackAShade => (0, 0, 0, shade.3),
        CombShape::Other => unreachable!("eval_shape called for CombShape::Other"),
    }
}

/// Does this rgb-channel mux resolve to 0 for every input?
/// Cycle 0's COMBINED input is the constant (0,0,0,0).
fn mux_rgb_zero(mux: u8, cycle0: bool) -> bool {
    (cycle0 && mux == MUX_COMBINED) || mux_rgb_is_zero(mux)
}

/// Does this alpha-channel mux resolve to 0 for every input?
fn mux_a_zero(mux: u8, cycle0: bool) -> bool {
    (cycle0 && mux == MUX_COMBINED) || mux_a_is_zero(mux)
}

/// A mux id, where COMBINED stands for `combined_as` (cycle 1
/// of a 2-cycle combine whose cycle 0 passes a source
/// through). `combined_as` is None in cycle 0.
fn mux_is(mux: u8, want: u8, combined_as: Option<u8>) -> bool {
    mux == want || (mux == MUX_COMBINED && combined_as == Some(want))
}

/// (A-B)*C+D == X*Y, with A=X, B=0, C=Y, D=0.
fn term_mul(
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    x: u8,
    y: u8,
    cycle0: bool,
    alpha: bool,
    combined_as: Option<u8>,
) -> bool {
    let zero = if alpha { mux_a_zero } else { mux_rgb_zero };
    mux_is(a, x, combined_as)
        && zero(b, cycle0)
        && mux_is(c, y, combined_as)
        && zero(d, cycle0)
}

/// (A-B)*C+D == X, with (C=0 or A=B) and D=X.
fn term_src(
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    x: u8,
    cycle0: bool,
    alpha: bool,
    combined_as: Option<u8>,
) -> bool {
    let zero = if alpha { mux_a_zero } else { mux_rgb_zero };
    (zero(c, cycle0) || a == b) && mux_is(d, x, combined_as)
}

/// (A-B)*C+D == 0: D is 0 and the (A-B)*C part is 0.
fn term_zero(a: u8, b: u8, c: u8, d: u8, cycle0: bool, alpha: bool) -> bool {
    let zero = if alpha { mux_a_zero } else { mux_rgb_zero };
    zero(d, cycle0) && (zero(c, cycle0) || a == b || (zero(a, cycle0) && zero(b, cycle0)))
}

/// Classify one cycle's combiner. `combined_as` is the source
/// COMBINED stands for (Some(TEXEL0) for cycle 1 of a 2-cycle
/// combine whose cycle 0 passes TEXEL0 through; None in
/// cycle 0).
fn classify_cycle(c: &Combiner, cycle0: bool, combined_as: Option<u8>) -> CombShape {
    if term_mul(c.a_rgb, c.b_rgb, c.c_rgb, c.d_rgb, MUX_TEXEL0, MUX_SHADE, cycle0, false, combined_as) {
        if term_zero(c.a_a, c.b_a, c.c_a, c.d_a, cycle0, true) {
            CombShape::ModulateA0
        } else if term_src(c.a_a, c.b_a, c.c_a, c.d_a, MUX_SHADE, cycle0, true, combined_as) {
            CombShape::ModulateAShade
        } else if term_mul(c.a_a, c.b_a, c.c_a, c.d_a, MUX_TEXEL0, MUX_SHADE, cycle0, true, combined_as) {
            CombShape::ModulateAProd
        } else {
            CombShape::Other
        }
    } else if term_src(c.a_rgb, c.b_rgb, c.c_rgb, c.d_rgb, MUX_TEXEL0, cycle0, false, combined_as)
        && term_src(c.a_a, c.b_a, c.c_a, c.d_a, MUX_SHADE, cycle0, true, combined_as)
    {
        CombShape::TexelAShade
    } else if term_zero(c.a_rgb, c.b_rgb, c.c_rgb, c.d_rgb, cycle0, false)
        && term_src(c.a_a, c.b_a, c.c_a, c.d_a, MUX_SHADE, cycle0, true, combined_as)
    {
        CombShape::BlackAShade
    } else {
        CombShape::Other
    }
}

/// Classify a (comb0, comb1) pair into a fast shape. A 2-cycle
/// combine is fast only when cycle 0 passes TEXEL0 through
/// (rgb and alpha), so cycle 1's COMBINED input is TEXEL0 and
/// the pair reduces to a single-cycle formula.
fn classify_combiner(comb0: &Combiner, comb1: Option<&Combiner>) -> CombShape {
    match comb1 {
        None => classify_cycle(comb0, true, None),
        Some(c1) => {
            if term_src(comb0.a_rgb, comb0.b_rgb, comb0.c_rgb, comb0.d_rgb, MUX_TEXEL0, true, false, None)
                && term_src(comb0.a_a, comb0.b_a, comb0.c_a, comb0.d_a, MUX_TEXEL0, true, true, None)
            {
                classify_cycle(c1, false, Some(MUX_TEXEL0))
            } else {
                CombShape::Other
            }
        }
    }
}

/// Evaluate a combiner through its plan. Bit-identical to
/// `combine` for every input (folded channels return the D
/// source, which the identities above prove equal to the full
/// formula; non-folded channels run the identical arithmetic).
fn eval_combiner(
    plan: &CombPlan,
    comb: &Combiner,
    texel: (u8, u8, u8, u8),
    texel1: (u8, u8, u8, u8),
    shade: (u8, u8, u8, u8),
    prim: (u8, u8, u8, u8),
    env: (u8, u8, u8, u8),
    combined: (u8, u8, u8, u8),
) -> (u8, u8, u8, u8) {
    let mut out: [u8; 4] = [0; 4];
    let mut chan = 0usize;
    while chan < 4 {
        let (a, b, c, d) = if chan == 3 {
            (comb.a_a, comb.b_a, comb.c_a, comb.d_a)
        } else {
            (comb.a_rgb, comb.b_rgb, comb.c_rgb, comb.d_rgb)
        };
        let dv = mux_value(d, texel, texel1, shade, prim, env, combined, chan) as f32;
        let mut v = if plan.fold_d[chan].is_some() {
            dv
        } else {
            let av = mux_value(a, texel, texel1, shade, prim, env, combined, chan) as f32;
            let bv = mux_value(b, texel, texel1, shade, prim, env, combined, chan) as f32;
            let cv = mux_value(c, texel, texel1, shade, prim, env, combined, chan) as f32;
            (av - bv) * cv / 255.0 + dv
        };
        if v < 0.0 {
            v = 0.0;
        }
        if v > 255.0 {
            v = 255.0;
        }
        out[chan] = v as u8;
        chan += 1;
    }
    (out[0], out[1], out[2], out[3])
}


/// Exact per-pixel inside test for one pixel centre, as the
/// `draw_triangle` loop computes it (same expression, same
/// order). Used by the row-span verification.
fn pixel_inside(v: &[ScreenVert; 3], area: f32, x: i32, y: i32) -> bool {
    let px = x as f32 + 0.5;
    let py = y as f32 + 0.5;
    let e0 = Rasterizer::edge(v[1].x, v[1].y, v[2].x, v[2].y, px, py);
    let e1 = Rasterizer::edge(v[2].x, v[2].y, v[0].x, v[0].y, px, py);
    let e2 = Rasterizer::edge(v[0].x, v[0].y, v[1].x, v[1].y, px, py);
    if area > 0.0 {
        e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0
    } else {
        e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0
    }
}

/// Per-triangle row-span data (Phase 7, P6). For edge i,
/// `e_i(px, py) = m_i * px + k_i(py)`; the x where `e_i = 0`
/// is `bound_i(py) = alpha_i * py + beta_i`. A row's scan
/// interval is the intersection of the three edge half-planes
/// at `py = y + 0.5`, so the rasterizer visits the triangle's
/// pixels instead of its whole bounding box (which is 3-4x
/// larger than the triangle on the terrain's grazing-angle
/// slivers). Edges with `|m_i| < 0.1` are skipped as bounds
/// (dropping a constraint can only widen the span, never
/// narrow it); horizontal edges (`m_i == 0`) are decided
/// exactly per row, since their edge value is independent
/// of px.
struct RowSpan {
    m: [f32; 3],
    alpha: [f32; 3],
    beta: [f32; 3],
}

impl RowSpan {
    fn for_triangle(v: &[ScreenVert; 3]) -> RowSpan {
        let mut m = [0.0f32; 3];
        let mut alpha = [0.0f32; 3];
        let mut beta = [0.0f32; 3];
        // Edges as the pixel test evaluates them: e0 over
        // (v1,v2), e1 over (v2,v0), e2 over (v0,v1).
        let edges = [(v[1], v[2]), (v[2], v[0]), (v[0], v[1])];
        let mut i = 0usize;
        while i < 3 {
            let (a, b) = edges[i];
            let mi = -(b.y - a.y);
            m[i] = mi;
            if mi != 0.0 && mi.abs() >= 0.1 {
                // bound(py) = -(bx-ax)/mi * py
                //   - ((by-ay)*ax - (bx-ax)*ay)/mi
                alpha[i] = -(b.x - a.x) / mi;
                beta[i] = -((b.y - a.y) * a.x - (b.x - a.x) * a.y) / mi;
            }
            i += 1;
        }
        RowSpan { m, alpha, beta }
    }

    /// Inclusive pixel range to scan for row `y`, or `None`
    /// when the row is empty. `x0`/`x1` are the (exclusive)
    /// bounding-box limits; the returned range stays inside
    /// them. The interval is the half-plane intersection at
    /// `py = y + 0.5` with NO safety margin (Phase 8J: the
    /// margin was 2 px; the end-verification below expands
    /// while a neighbour just outside passes the exact
    /// per-pixel test, so the visited set always contains
    /// every pixel the bounding-box scan would have accepted
    /// regardless of margin — the margin only cost extra
    /// edge-tested pixels). The per-pixel inside test itself
    /// is unchanged, so pixels are bit-identical.
    fn row(&self, v: &[ScreenVert; 3], area: f32, y: i32, x0: i32, x1: i32) -> Option<(i32, i32)> {
        if x0 >= x1 {
            return None;
        }
        let py = y as f32 + 0.5;
        let mut lo = x0;
        let mut hi = x1 - 1;
        let edges = [(v[1], v[2]), (v[2], v[0]), (v[0], v[1])];
        let mut i = 0usize;
        while i < 3 {
            let (a, b) = edges[i];
            let mi = self.m[i];
            if mi == 0.0 {
                // Horizontal edge: e_i is independent of px.
                let ki = (b.x - a.x) * (py - a.y);
                let ok = if area > 0.0 { ki >= 0.0 } else { ki <= 0.0 };
                if !ok {
                    return None;
                }
            } else if mi.abs() >= 0.1 {
                let bound = self.alpha[i] * py + self.beta[i];
                // Pixel centres are at x+0.5; a lower bound on
                // centres becomes floor(bound-0.5)-2 on pixels
                // (and symmetrically for an upper bound).
                let is_lower = (area > 0.0) == (mi > 0.0);
                if is_lower {
                    let cand = (bound - 0.5).floor() as i32;
                    if cand > lo {
                        lo = cand;
                    }
                } else {
                    let cand = (bound - 0.5).ceil() as i32;
                    if cand < hi {
                        hi = cand;
                    }
                }
            }
            i += 1;
        }
        if lo < x0 {
            lo = x0;
        }
        if hi > x1 - 1 {
            hi = x1 - 1;
        }
        if lo > hi {
            return None;
        }
        // Verify the ends against the exact per-pixel test:
        // expand while the neighbour just outside passes it.
        // (In practice the margin already covers it, so these
        // loops never iterate; they are the exactness guarantee
        // for rows where the linear form rounds the other way.)
        while lo > x0 && pixel_inside(v, area, lo - 1, y) {
            lo -= 1;
        }
        while hi < x1 - 1 && pixel_inside(v, area, hi + 1, y) {
            hi += 1;
        }
        Some((lo, hi))
    }
}

/// The rasterizer: colour buffer + z-buffer + draw calls.
/// Phase 8L: one buffered triangle for the deferred
/// (reverse-order) draw. Holds everything `draw_triangle`
/// needs, with textures as indices into
/// `DeferredDraw::textures` (deduped, owned clones) so the
/// buffer owns all its data and can be replayed in any
/// order after the display list has run.
pub struct DeferredTri {
    pub v: [ScreenVert; 3],
    pub tex: Option<u32>,
    pub tex1: Option<u32>,
    pub bilinear: bool,
    pub comb0: Combiner,
    pub comb1: Option<Combiner>,
    pub prim: (u8, u8, u8, u8),
    pub env: (u8, u8, u8, u8),
    pub fog_on: bool,
    pub fog_color: (u8, u8, u8, u8),
    pub z_write: bool,
    pub z_test: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for DeferredTri {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
            tex: self.tex.clone(),
            tex1: self.tex1.clone(),
            bilinear: self.bilinear.clone(),
            comb0: self.comb0.clone(),
            comb1: self.comb1.clone(),
            prim: self.prim.clone(),
            env: self.env.clone(),
            fog_on: self.fog_on.clone(),
            fog_color: self.fog_color.clone(),
            z_write: self.z_write.clone(),
            z_test: self.z_test.clone(),
        }
    }
}
impl core::fmt::Debug for DeferredTri {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DeferredTri")
            .field("v", &self.v)
            .field("tex", &self.tex)
            .field("tex1", &self.tex1)
            .field("bilinear", &self.bilinear)
            .field("comb0", &self.comb0)
            .field("comb1", &self.comb1)
            .field("prim", &self.prim)
            .field("env", &self.env)
            .field("fog_on", &self.fog_on)
            .field("fog_color", &self.fog_color)
            .field("z_write", &self.z_write)
            .field("z_test", &self.z_test)
            .finish()
    }
}

/// Phase 8L: the deferred-draw buffer for one pass
/// (vehicle pass only). `textures` holds the distinct
/// textures referenced by `tris`, deduped by content — a
/// vehicle pass uses only a handful, so the table stays
/// tiny and the per-triangle dedup is a few scalar
/// compares (the full data memcmp runs only when the
/// scalars match).
pub struct DeferredDraw {
    pub tris: Vec<DeferredTri>,
    pub textures: Vec<Texture>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for DeferredDraw {
    fn clone(&self) -> Self {
        Self {
            tris: self.tris.clone(),
            textures: self.textures.clone(),
        }
    }
}
impl core::fmt::Debug for DeferredDraw {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DeferredDraw")
            .field("tris", &self.tris)
            .field("textures", &self.textures)
            .finish()
    }
}
impl Default for DeferredDraw {
    fn default() -> Self {
        Self {
            tris: Default::default(),
            textures: Default::default(),
        }
    }
}

impl DeferredDraw {
    /// Index of `tex` in the texture table, cloning it in
    /// on first sight. `None` stays `None`.
    pub fn tex_index(&mut self, tex: Option<&Texture>) -> Option<u32> {
        let t = tex?;
        let mut i = 0usize;
        while i < self.textures.len() {
            let e = &self.textures[i];
            if e.fmt == t.fmt
                && e.size == t.size
                && e.width == t.width
                && e.height == t.height
                && e.data.len() == t.data.len()
                && e.tlut.len() == t.tlut.len()
                && e.data == t.data
                && e.tlut == t.tlut
            {
                return Some(i as u32);
            }
            i += 1;
        }
        self.textures.push(t.clone());
        Some((self.textures.len() - 1) as u32)
    }
}

/// Phase 8L (deferred reverse draw): the hierarchical
/// resolved mask uses 16x16 tiles. The framebuffer is
/// 320x240, so the grid is 20x15 (300 tiles) and every
/// tile holds exactly 256 pixels — no partial-tile edge
/// case. Tile indices are two shifts (16 is a power of
/// two); the code below divides by the constant, which
/// compiles to the same shifts.
pub const DEFER_TILE: usize = 16;
pub const DEFER_TILE_W: usize = FB_WIDTH / DEFER_TILE;
pub const DEFER_TILE_H: usize = FB_HEIGHT / DEFER_TILE;
pub const DEFER_TILE_FULL: u32 = (DEFER_TILE * DEFER_TILE) as u32;

pub struct Rasterizer {
    /// Phase 8L: the colour buffer is boxed — it is a
    /// 307,200-byte inline array, and holding it by value
    /// made every `Engine`/`F3dInterpreter`/`Rasterizer`
    /// stack frame ~307 KB, which overflowed the test
    /// thread's stack once two engines and a framebuffer
    /// were live at once (the countdown test). Boxing it
    /// drops `Engine` to ~4 KB on the stack; the pixels
    /// and all behaviour are unchanged.
    pub fb: Box<FrameBuffer>,
    pub zbuf: Vec<f32>,
    pub triangles_drawn: u32,
    pub pixels_drawn: u32,
    pub scissor: (i32, i32, i32, i32),
    /// Phase 7: pixels drawn per combiner class (reset per
    /// frame by `clear`, like `pixels_drawn`): 0 = constant
    /// colour, 1 = shade only, 2 = texel only, 3 = full
    /// texel*shade modulate, 4 = other (incl. 2-cycle).
    pub px_const: u64,
    pub px_shade: u64,
    pub px_texel: u64,
    pub px_modulate: u64,
    pub px_other: u64,
    /// Pixels edge-tested per frame: bounding-box pixels before
    /// P6, row-span pixels after (reset per frame by `clear`).
    pub px_tested: u64,
    /// Pixels inside the triangle (before the z test).
    pub px_inside: u64,
    /// Pixels drawn by 2-cycle triangles (both combiner cycles
    /// run per pixel there).
    pub px_2cycle: u64,
    /// Phase 8K: per-(z_test, z_write) pixel census for the
    /// J-Bomb overdraw investigation. Index = (z_test as
    /// usize) * 2 + (z_write as usize). Triangles / inside
    /// pixels (before the z test) / drawn pixels (passed the
    /// test and wrote the framebuffer), reset per frame by
    /// `clear` like the other px_* counters.
    pub px_bucket_tri: [u64; 4],
    pub px_bucket_inside: [u64; 4],
    /// Phase 8L: deferred reverse-draw state. `defer_mode`
    /// is set by the flush while it replays a buffered pass
    /// in reverse; `defer_resolved` marks pixels already won
    /// by a later-drawn triangle (1 = won, 0 = open);
    /// `defer_tile_count` counts won pixels per 16x16 tile
    /// (256 = full). Both are scratch, cleared by
    /// `begin_deferred` at each flush.
    pub defer_mode: bool,
    pub defer_resolved: Vec<u8>,
    pub defer_tile_count: Vec<u32>,
    pub px_bucket_drawn: [u64; 4],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for Rasterizer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Rasterizer")
            .field("fb", &self.fb)
            .field("zbuf", &self.zbuf)
            .field("triangles_drawn", &self.triangles_drawn)
            .field("pixels_drawn", &self.pixels_drawn)
            .field("scissor", &self.scissor)
            .field("px_const", &self.px_const)
            .field("px_shade", &self.px_shade)
            .field("px_texel", &self.px_texel)
            .field("px_modulate", &self.px_modulate)
            .field("px_other", &self.px_other)
            .field("px_tested", &self.px_tested)
            .field("px_inside", &self.px_inside)
            .field("px_2cycle", &self.px_2cycle)
            .field("px_bucket_tri", &self.px_bucket_tri)
            .field("px_bucket_inside", &self.px_bucket_inside)
            .field("defer_mode", &self.defer_mode)
            .field("defer_resolved", &self.defer_resolved)
            .field("defer_tile_count", &self.defer_tile_count)
            .field("px_bucket_drawn", &self.px_bucket_drawn)
            .finish()
    }
}

impl Rasterizer {
    pub fn new() -> Rasterizer {
        let mut zbuf: Vec<f32> = Vec::new();
        let mut i = 0usize;
        while i < FB_WIDTH * FB_HEIGHT {
            zbuf.push(1.0);
            i += 1;
        }
        Rasterizer {
            fb: Box::new(FrameBuffer::new()),
            zbuf,
            triangles_drawn: 0,
            pixels_drawn: 0,
            scissor: (0, 0, FB_WIDTH as i32, FB_HEIGHT as i32),
            px_const: 0,
            px_shade: 0,
            px_texel: 0,
            px_modulate: 0,
            px_other: 0,
            px_tested: 0,
            px_inside: 0,
            px_2cycle: 0,
            px_bucket_tri: [0; 4],
            px_bucket_inside: [0; 4],
            px_bucket_drawn: [0; 4],
            defer_mode: false,
            defer_resolved: vec![0u8; FB_WIDTH * FB_HEIGHT],
            defer_tile_count: vec![0u32; DEFER_TILE_W * DEFER_TILE_H],
        }
    }

    pub fn clear(&mut self, rgba: u32) {
        self.fb.clear(rgba);
        let mut i = 0usize;
        while i < self.zbuf.len() {
            self.zbuf[i] = 1.0;
            i += 1;
        }
        self.triangles_drawn = 0;
        self.pixels_drawn = 0;
        self.px_const = 0;
        self.px_shade = 0;
        self.px_texel = 0;
        self.px_modulate = 0;
        self.px_other = 0;
        self.px_tested = 0;
        self.px_inside = 0;
        self.px_2cycle = 0;
        self.px_bucket_tri = [0; 4];
        self.px_bucket_inside = [0; 4];
        self.px_bucket_drawn = [0; 4];
    }

    /// Phase 8L: start a deferred replay — clear the
    /// resolved mask and tile counts, enable defer mode.
    /// Called by the flush before it replays a buffered
    /// pass in reverse.
    pub fn begin_deferred(&mut self) {
        let mut i = 0usize;
        while i < self.defer_resolved.len() {
            self.defer_resolved[i] = 0;
            i += 1;
        }
        let mut j = 0usize;
        while j < self.defer_tile_count.len() {
            self.defer_tile_count[j] = 0;
            j += 1;
        }
        self.defer_mode = true;
    }

    /// Phase 8L: end a deferred replay.
    pub fn end_deferred(&mut self) {
        self.defer_mode = false;
    }

    /// Phase 8L: true when every 16x16 tile the pixel
    /// rectangle [x0,x1) x [y0,y1) touches is fully
    /// resolved (all 256 pixels won). Coordinates are
    /// already clipped to the framebuffer.
    fn defer_all_tiles_full(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let tx0 = (x0 as usize) / DEFER_TILE;
        let tx1 = ((x1 - 1) as usize) / DEFER_TILE;
        let ty0 = (y0 as usize) / DEFER_TILE;
        let ty1 = ((y1 - 1) as usize) / DEFER_TILE;
        let mut ty = ty0;
        while ty <= ty1 {
            let mut tx = tx0;
            while tx <= tx1 {
                if self.defer_tile_count[ty * DEFER_TILE_W + tx] < DEFER_TILE_FULL {
                    return false;
                }
                tx += 1;
            }
            ty += 1;
        }
        true
    }

    fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
        (bx - ax) * (py - ay) - (by - ay) * (px - ax)
    }

    /// Draw one triangle. Texture coords are perspective-correct
    /// (s/w, t/w, 1/w interpolated); shade is affine; z is
    /// perspective-correct (z/w over 1/w). `fog_on` blends
    /// toward `fog_color` by the interpolated fog factor.
    /// `comb1` is the second cycle's combiner for 2-cycle
    /// draws (its COMBINED input is cycle 0's output); pass
    /// `None` for 1-cycle draws.
    pub fn draw_triangle(&mut self, v: &[ScreenVert; 3], tex: Option<&Texture>, tex1: Option<&Texture>, bilinear: bool, comb0: &Combiner, comb1: Option<&Combiner>, prim: (u8, u8, u8, u8), env: (u8, u8, u8, u8), fog_on: bool, fog_color: (u8, u8, u8, u8), z_write: bool, z_test: bool) {
        let area = Self::edge(v[0].x, v[0].y, v[1].x, v[1].y, v[2].x, v[2].y);
        if area == 0.0 {
            return;
        }
        let mut min_x = v[0].x;
        let mut max_x = v[0].x;
        let mut min_y = v[0].y;
        let mut max_y = v[0].y;
        let mut i = 1usize;
        while i < 3 {
            if v[i].x < min_x {
                min_x = v[i].x;
            }
            if v[i].x > max_x {
                max_x = v[i].x;
            }
            if v[i].y < min_y {
                min_y = v[i].y;
            }
            if v[i].y > max_y {
                max_y = v[i].y;
            }
            i += 1;
        }
        let mut x0 = min_x.floor() as i32;
        let mut x1 = max_x.ceil() as i32;
        let mut y0 = min_y.floor() as i32;
        let mut y1 = max_y.ceil() as i32;
        if x0 < self.scissor.0 {
            x0 = self.scissor.0;
        }
        if y0 < self.scissor.1 {
            y0 = self.scissor.1;
        }
        if x1 > self.scissor.2 {
            x1 = self.scissor.2;
        }
        if y1 > self.scissor.3 {
            y1 = self.scissor.3;
        }
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        // Phase 8L (deferred reverse draw): if every tile
        // this triangle's bbox touches is fully resolved, no
        // pixel of it can win — skip it whole. The counters
        // are bumped so the profile's triangle counts stay
        // honest.
        if self.defer_mode && self.defer_all_tiles_full(x0, y0, x1, y1) {
            let b = (z_test as usize) * 2 + (z_write as usize);
            self.px_bucket_tri[b] += 1;
            self.triangles_drawn += 1;
            return;
        }
        // Phase 8K census bucket: (z_test, z_write). Counted
        // here, after the degenerate/off-screen early-outs, so
        // the bucket counts cover exactly the triangles the
        // pixel loop visits.
        let bucket = (z_test as usize) * 2 + (z_write as usize);
        self.px_bucket_tri[bucket] += 1;
        // Perspective-correct interpolants.
        let inv_w: [f32; 3] = [1.0 / v[0].w, 1.0 / v[1].w, 1.0 / v[2].w];
        let sw: [f32; 3] = [v[0].s * inv_w[0], v[1].s * inv_w[1], v[2].s * inv_w[2]];
        let tw: [f32; 3] = [v[0].t * inv_w[0], v[1].t * inv_w[1], v[2].t * inv_w[2]];
        let zw: [f32; 3] = [v[0].z * inv_w[0], v[1].z * inv_w[1], v[2].z * inv_w[2]];
        self.triangles_drawn += 1;
        // Phase 7 (P1+P2): per-triangle combiner plans. The plan
        // says, per channel, whether the output is exactly the D
        // source, and which per-pixel inputs the combiner actually
        // reads. Inputs it does not read are not computed: no
        // texel sample, no shade interpolation, no s/t divisions
        // for them. Every value that IS read is computed with the
        // identical arithmetic as before, so pixels are
        // bit-identical. `z` is only computed when the z test or
        // the z write needs it.
        let plan0 = plan_combiner(comb0, true);
        let plan1 = comb1.map(|c| plan_combiner(c, false));
        // Phase 8J (P8): fast-shape classification for the
        // pixel loop (per triangle; the shape is constant
        // across the triangle's pixels).
        let shape = classify_combiner(comb0, comb1);
        let need_tex0 = tex.is_some()
            && (plan0.uses_tex0 || plan1.as_ref().map_or(false, |p| p.uses_tex0));
        let need_tex1 = tex1.is_some()
            && (plan0.uses_tex1 || plan1.as_ref().map_or(false, |p| p.uses_tex1));
        let need_shade = plan0.uses_shade || plan1.as_ref().map_or(false, |p| p.uses_shade);
        let need_combined = plan1.as_ref().map_or(false, |p| p.uses_combined);
        let need_st = need_tex0 || need_tex1;
        let need_z = z_test || z_write;
        // Constant-colour triangles (every channel folds to a
        // per-triangle constant: primitive, environment, 0/1/128,
        // or the cycle-0 COMBINED zero) evaluate the colour once
        // here; the dummy texel/shade inputs are never read by
        // the plan, so their values cannot affect the result.
        let const_colour: Option<(u8, u8, u8, u8)> =
            if !need_tex0 && !need_tex1 && !need_shade && !need_combined {
                let c0 = eval_combiner(
                    &plan0,
                    comb0,
                    (255, 255, 255, 255),
                    (255, 255, 255, 255),
                    (0, 0, 0, 0),
                    prim,
                    env,
                    (0, 0, 0, 0),
                );
                Some(if let Some(c1) = comb1 {
                    eval_combiner(
                        &plan1.as_ref().unwrap(),
                        c1,
                        (255, 255, 255, 255),
                        (255, 255, 255, 255),
                        (0, 0, 0, 0),
                        prim,
                        env,
                        c0,
                    )
                } else {
                    c0
                })
            } else {
                None
            };
        // Triangle class for the --profile breakdown (stats
        // only; the pixel loop does not branch on it).
        let tri_class: u8 = if comb1.is_some() {
            4
        } else if plan0.fold_d.iter().all(|f| f.is_some())
            && !plan0.uses_tex0
            && !plan0.uses_tex1
            && !plan0.uses_shade
            && !plan0.uses_combined
        {
            0
        } else if plan0.fold_d.iter().all(|f| f.is_some())
            && plan0.uses_shade
            && !plan0.uses_tex0
            && !plan0.uses_tex1
        {
            1
        } else if plan0.fold_d.iter().all(|f| f.is_some())
            && plan0.uses_tex0
            && !plan0.uses_shade
            && !plan0.uses_tex1
        {
            2
        } else if plan0.fold_d.iter().all(|f| f.is_none())
            && plan0.uses_tex0
            && plan0.uses_shade
        {
            3
        } else {
            4
        };
        // Phase 7 (P6): scan each row's span instead of the
        // whole bounding box (see `RowSpan`).
        let span = RowSpan::for_triangle(v);
        let mut y = y0;
        while y < y1 {
            let row = (y as usize) * FB_WIDTH;
            let (mut x, x_end) = match span.row(v, area, y, x0, x1) {
                Some((lo, hi)) => (lo, hi),
                None => {
                    y += 1;
                    continue;
                }
            };
            // Phase 8L: tile-skip cursor for this row.
            // `tile_end` is the first x past the current
            // 16-wide tile; a full tile jumps straight to
            // it, so pixels in resolved tiles never pay an
            // edge test. The tile is re-checked only when x
            // crosses a boundary, not per pixel.
            let mut tile_end = x;
            let mut tile_full = false;
            while x <= x_end {
                if self.defer_mode {
                    if x >= tile_end {
                        let ti = ((y as usize) / DEFER_TILE) * DEFER_TILE_W
                            + ((x as usize) / DEFER_TILE);
                        tile_full = self.defer_tile_count[ti] >= DEFER_TILE_FULL;
                        tile_end = ((((x as usize) / DEFER_TILE) + 1) * DEFER_TILE) as i32;
                    }
                    if tile_full {
                        x = tile_end;
                        continue;
                    }
                }
                self.px_tested += 1;
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                // Inside test on the unscaled edge values: for
                // area > 0, edge/area >= 0 iff edge >= 0 (and
                // symmetrically for area < 0), so this is exact
                // — no rounding change — and the three divisions
                // are paid only for inside pixels, not for every
                // bounding-box pixel.
                let e0 = Self::edge(v[1].x, v[1].y, v[2].x, v[2].y, px, py);
                let e1 = Self::edge(v[2].x, v[2].y, v[0].x, v[0].y, px, py);
                let e2 = Self::edge(v[0].x, v[0].y, v[1].x, v[1].y, px, py);
                let inside = if area > 0.0 {
                    e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0
                } else {
                    e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0
                };
                if inside {
                    self.px_inside += 1;
                    self.px_bucket_inside[bucket] += 1;
                    // Phase 8L: in defer mode, a pixel already
                    // won by a later-drawn triangle keeps its
                    // colour — skip the shading work (the
                    // barycentric divisions and the combiner).
                    // `row + x` is this pixel's framebuffer
                    // index. The `x += 1` keeps the loop moving
                    // (`continue` alone would skip it).
                    if self.defer_mode && self.defer_resolved[row + (x as usize)] != 0 {
                        x += 1;
                        continue;
                    }
                    let w0 = e0 / area;
                    let w1 = e1 / area;
                    let w2 = e2 / area;
                    let iw = w0 * inv_w[0] + w1 * inv_w[1] + w2 * inv_w[2];
                    if iw != 0.0 {
                        let z = if need_z {
                            (w0 * zw[0] + w1 * zw[1] + w2 * zw[2]) / iw
                        } else {
                            0.0
                        };
                        let zi = row + (x as usize);
                        let pass = !z_test || z < self.zbuf[zi];
                        if pass {
                            let (s, t) = if need_st {
                                (
                                    (w0 * sw[0] + w1 * sw[1] + w2 * sw[2]) / iw,
                                    (w0 * tw[0] + w1 * tw[1] + w2 * tw[2]) / iw,
                                )
                            } else {
                                (0.0, 0.0)
                            };
                            let shade: (u8, u8, u8, u8) = if need_shade {
                                (
                                    (w0 * v[0].r as f32 + w1 * v[1].r as f32 + w2 * v[2].r as f32) as u8,
                                    (w0 * v[0].g as f32 + w1 * v[1].g as f32 + w2 * v[2].g as f32) as u8,
                                    (w0 * v[0].b as f32 + w1 * v[1].b as f32 + w2 * v[2].b as f32) as u8,
                                    (w0 * v[0].a as f32 + w1 * v[1].a as f32 + w2 * v[2].a as f32) as u8,
                                )
                            } else {
                                (0, 0, 0, 0)
                            };
                            let texel: (u8, u8, u8, u8) = if need_tex0 {
                                // `need_tex0` implies `tex` is Some.
                                let texture = tex.unwrap();
                                if bilinear {
                                    texture.sample_bilinear(s, t)
                                } else {
                                    texture.texel(s.floor() as i32, t.floor() as i32)
                                }
                            } else {
                                (255, 255, 255, 255)
                            };
                            let texel1: (u8, u8, u8, u8) = if need_tex1 {
                                // `need_tex1` implies `tex1` is Some.
                                let texture = tex1.unwrap();
                                if bilinear {
                                    texture.sample_bilinear(s, t)
                                } else {
                                    texture.texel(s.floor() as i32, t.floor() as i32)
                                }
                            } else {
                                (255, 255, 255, 255)
                            };
                            // Phase 8J (P8): fast shapes
                            // evaluate with exact integer
                            // arithmetic; anything else uses
                            // the general combiner (both cycles).
                            // A fast shape already encodes both
                            // cycles of a 2-cycle combine, so
                            // the second eval is skipped for it.
                            let mut colour = if let Some(cc) = const_colour {
                                cc
                            } else if shape != CombShape::Other {
                                eval_shape(shape, texel, shade)
                            } else {
                                eval_combiner(&plan0, comb0, texel, texel1, shade, prim, env, (0, 0, 0, 0))
                            };
                            if const_colour.is_none() {
                                if let Some(c1) = comb1 {
                                    if shape == CombShape::Other {
                                        colour = eval_combiner(
                                            &plan1.as_ref().unwrap(),
                                            c1,
                                            texel,
                                            texel1,
                                            shade,
                                            prim,
                                            env,
                                            colour,
                                        );
                                    }
                                }
                            }
                            if fog_on {
                                let fog = w0 * v[0].fog + w1 * v[1].fog + w2 * v[2].fog;
                                let f = if fog < 0.0 { 0.0 } else if fog > 1.0 { 1.0 } else { fog };
                                colour = (
                                    (colour.0 as f32 * (1.0 - f) + fog_color.0 as f32 * f) as u8,
                                    (colour.1 as f32 * (1.0 - f) + fog_color.1 as f32 * f) as u8,
                                    (colour.2 as f32 * (1.0 - f) + fog_color.2 as f32 * f) as u8,
                                    colour.3,
                                );
                            }
                            if z_write {
                                self.zbuf[zi] = z;
                            }
                            let packed: u32 = ((colour.0 as u32) << 24) | ((colour.1 as u32) << 16) | ((colour.2 as u32) << 8) | colour.3 as u32;
                            // x/y are already inside the scissor
                            // (hence the framebuffer); the direct
                            // write is identical to fb.set here.
                            self.fb.pixels[zi] = packed;
                            self.pixels_drawn += 1;
                            self.px_bucket_drawn[bucket] += 1;
                            // Phase 8L: mark this pixel won and
                            // count it toward its tile, so later
                            // (in reverse, earlier-drawn)
                            // triangles skip it.
                            if self.defer_mode {
                                self.defer_resolved[zi] = 1;
                                let ti = ((y as usize) / DEFER_TILE) * DEFER_TILE_W
                                    + ((x as usize) / DEFER_TILE);
                                self.defer_tile_count[ti] += 1;
                            }
                            if comb1.is_some() {
                                self.px_2cycle += 1;
                            }
                            match tri_class {
                                0 => self.px_const += 1,
                                1 => self.px_shade += 1,
                                2 => self.px_texel += 1,
                                3 => self.px_modulate += 1,
                                _ => self.px_other += 1,
                            }
                        }
                    }
                }
                x += 1;
            }
            y += 1;
        }
    }


    /// Count distinct RGB colours in the framebuffer (used by
    /// the `--level` verification: a real render is non-trivial).
    pub fn distinct_colours(&self) -> usize {
        let mut seen: Vec<u32> = Vec::new();
        let mut i = 0usize;
        while i < self.fb.pixels.len() {
            seen.push(self.fb.pixels[i] & 0xFFFFFF00);
            i += 1;
        }
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    }
}



