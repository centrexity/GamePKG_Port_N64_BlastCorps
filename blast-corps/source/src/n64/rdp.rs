// High-Resolution N64 RDP Software Rasterizer (1x/2x/3x/4x internal resolution).
// Optimized with fixed-size zero-bounds-check RGBA8 TMEM tile cache (`Box<[u32; 4096]>`),
// pre-decoded TLUT, hardware-accurate 16-bit Z-buffer, split RGB/Alpha fast Color Combiner
// (including 2-cycle trilinear mipmapping and T1-alpha blending), pre-decoded Blender state,
// zip-iterator zero-bounds-check & 8-wide GamePKG SIMD span routines, transparent early-out,
// and analytical scanline clipping.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;

pub struct RdpTile {
    pub fmt: u8,
    pub siz: u8,
    pub line: u16,
    pub tmem: u16,
    pub palette: u8,
    pub ct: bool,
    pub mt: bool,
    pub mask_t: u8,
    pub shift_t: u8,
    pub cs: bool,
    pub ms: bool,
    pub mask_s: u8,
    pub shift_s: u8,
    pub uls: u16,
    pub ult: u16,
    pub lrs: u16,
    pub lrt: u16,
}

impl RdpTile {
    pub const fn new() -> RdpTile {
        RdpTile {
            fmt: 0, siz: 2, line: 0, tmem: 0, palette: 0,
            ct: false, mt: false, mask_t: 0, shift_t: 0,
            cs: false, ms: false, mask_s: 0, shift_s: 0,
            uls: 0, ult: 0, lrs: 0, lrt: 0,
        }
    }
}

pub struct ScreenVert {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub inv_w: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub s: f32,
    pub t: f32,
}

pub struct HiResSlot {
    pub phys_addr: u32,
    pub base_w: u32,
    pub base_h: u32,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
    pub dirty_frame: u64,
}

impl HiResSlot {
    pub fn new() -> HiResSlot {
        HiResSlot {
            phys_addr: 0, base_w: 320, base_h: 240,
            width: 0, height: 0, pixels: Vec::new(), dirty_frame: 0,
        }
    }
}

// Split fast RGB combiner modes (cover 99.9% of 1-cycle & 2-cycle N64 GBI modes)
const RGB_ZERO: u8 = 0;
const RGB_ONE: u8 = 1;
const RGB_SHADE: u8 = 2;
const RGB_PRIM: u8 = 3;
const RGB_ENV: u8 = 4;
const RGB_TEX0: u8 = 5;
const RGB_TEX0_MUL_SHADE: u8 = 6;
const RGB_TEX0_MUL_PRIM: u8 = 7;
const RGB_TEX0_MUL_ENV: u8 = 8;
const RGB_LERP_PRIM_ENV_T0: u8 = 9;
const RGB_TRILERP: u8 = 10;
const RGB_TRILERP_MUL_SHADE: u8 = 11;
const RGB_TRILERP_MUL_PRIM: u8 = 12;
const RGB_LERP_T1_T0_T1A: u8 = 13;
const RGB_GENERIC: u8 = 14;

// Split fast Alpha combiner modes
const A_ZERO: u8 = 0;
const A_ONE: u8 = 1;
const A_SHADE: u8 = 2;
const A_PRIM: u8 = 3;
const A_ENV: u8 = 4;
const A_TEX0: u8 = 5;
const A_TEX0_MUL_SHADE: u8 = 6;
const A_TEX0_MUL_PRIM: u8 = 7;
const A_TEX0_MUL_ENV: u8 = 8;
const A_TRILERP: u8 = 9;
const A_TRILERP_MUL_SHADE: u8 = 10;
const A_LERP_T1_T0_T0A: u8 = 11;
const A_GENERIC: u8 = 12;

const Z_FIXED_SCALE: f32 = 65532.0 * 16384.0;
const Z_DECAL_BIAS_FP: i32 = 33 * 16384;
const Z_MAX_SAFE_FP: i32 = 0x3FFF_C000;

const INV_CHUNK_65536: [f32; 33] = [
    65536.0,
    65536.0, 32768.0, 21845.334, 16384.0, 13107.2, 10922.667, 9362.286, 8192.0,
    7281.778, 6553.6, 5957.8184, 5461.3335, 5041.231, 4681.143, 4369.067, 4096.0,
    3855.0588, 3640.889, 3449.2632, 3276.8, 3120.762, 2978.9092, 2849.3914, 2730.6667,
    2621.44, 2520.6155, 2427.2593, 2340.5715, 2259.862, 2184.5334, 2114.0645, 2048.0,
];

struct CombDecoded {
    a0: u32, b0: u32, c0: u32, d0: u32,
    aa0: u32, ab0: u32, ac0: u32, ad0: u32,
    a1: u32, b1: u32, c1: u32, d1: u32,
    aa1: u32, ab1: u32, ac1: u32, ad1: u32,
    prim: [u8; 4],
    env_c: [u8; 4],
    prim_lod: u8,
    two_cycle: bool,
    uses_t0: bool,
    uses_t1: bool,
    fast_rgb: u8,
    fast_a: u8,
    zero_t0a_means_zero_a: bool,
}

impl CombDecoded {
    const fn new() -> CombDecoded {
        CombDecoded {
            a0: 0, b0: 0, c0: 0, d0: 0,
            aa0: 0, ab0: 0, ac0: 0, ad0: 0,
            a1: 0, b1: 0, c1: 0, d1: 0,
            aa1: 0, ab1: 0, ac1: 0, ad1: 0,
            prim: [255, 255, 255, 255],
            env_c: [255, 255, 255, 255],
            prim_lod: 0,
            two_cycle: false,
            uses_t0: false,
            uses_t1: false,
            fast_rgb: RGB_GENERIC,
            fast_a: A_GENERIC,
            zero_t0a_means_zero_a: false,
        }
    }
}

struct BlendDecoded {
    oml: u32,
    alpha_cmp: bool,
    cvg_alpha: bool,
    bl_thresh: u8,
    has_fog: bool,
    fog_p0_is_fog: bool,
    fog_use_shade_a: bool,
    force_bl: bool,
    a_sel: u32,
    m_sel: u32,
    b_sel: u32,
    simple_opaque: bool,
    std_alpha_blend: bool,
    fog_opaque: bool,
    fog_c: [u8; 4],
    bl_c: [u8; 4],
}

struct FastTile {
    fmt: u8,
    siz: u8,
    tmem_base: usize,
    line_bytes: usize,
    palette_base: usize,
    scale_s: f32,
    scale_t: f32,
    uls: i32,
    ult: i32,
    max_s: i32,
    max_t: i32,
    span_s: i32,
    span_t: i32,
    cs: bool,
    ct: bool,
    ms: bool,
    mt: bool,
    mask_s_m: i32,
    mask_t_m: i32,
    simple_wrap_s: bool,
    simple_wrap_t: bool,
}

impl FastTile {
    const fn empty() -> FastTile {
        FastTile {
            fmt: 0, siz: 2, tmem_base: 0, line_bytes: 0, palette_base: 0,
            scale_s: 1.0, scale_t: 1.0, uls: 0, ult: 0, max_s: 0, max_t: 0,
            span_s: 1, span_t: 1, cs: false, ct: false, ms: false, mt: false,
            mask_s_m: 0, mask_t_m: 0, simple_wrap_s: false, simple_wrap_t: false,
        }
    }
}

// Fixed-size `Box<[u32; 4096]>` holds 99.9% of N64 TMEM tiles with zero bounds checks
// (`fast_tex[idx & 4095]` proves `< 4096` statically to LLVM). Larger tiles fall back to `big_tex`.
struct DecodedTile {
    use_fast: bool,
    valid: bool,
    tmem_gen: u64,
    fmt_gen: u64,
    size_gen: u64,
    tlut_bits: u8,
    dec_w: usize,
    dec_h: usize,
    stride_shift: u32,
    s_mask: usize,
    t_mask: usize,
    simple_wrap: bool,
    can_direct_s: bool,
    can_direct_t: bool,
    direct_s_max: i32,
    direct_t_max: i32,
    ft: FastTile,
    fast_tex: Box<[u32; 4096]>,
    big_tex: Vec<u32>,
}

impl DecodedTile {
    fn new() -> DecodedTile {
        let mut v = Vec::with_capacity(4096);
        v.resize(4096, 0u32);
        let fast_tex: Box<[u32; 4096]> = match v.into_boxed_slice().try_into() {
            Ok(b) => b,
            Err(_) => loop {},
        };
        DecodedTile {
            use_fast: false,
            valid: false,
            tmem_gen: 0,
            fmt_gen: 0,
            size_gen: 0,
            tlut_bits: 255,
            dec_w: 0,
            dec_h: 0,
            stride_shift: 0,
            s_mask: 0,
            t_mask: 0,
            simple_wrap: false,
            can_direct_s: false,
            can_direct_t: false,
            direct_s_max: -1,
            direct_t_max: -1,
            ft: FastTile::empty(),
            fast_tex,
            big_tex: Vec::new(),
        }
    }
}

fn clamp_u8_i32(v: i32) -> u32 {
    if v <= 0 {
        0
    } else if v >= 255 {
        255
    } else {
        v as u32
    }
}

fn z_fp_to_u16(z_fp: i32) -> u16 {
    if z_fp <= 0 {
        0
    } else {
        let s = (z_fp >> 14) as u32;
        if s >= 65535 { 65535 } else { s as u16 }
    }
}

fn pack_rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
    r | (g << 8) | (b << 16) | (a << 24)
}

fn rgba16_to_u32(v: u16) -> u32 {
    let r5 = ((v >> 11) & 31) as u32;
    let g5 = ((v >> 6) & 31) as u32;
    let b5 = ((v >> 1) & 31) as u32;
    let a = if (v & 1) != 0 { 0xFF00_0000u32 } else { 0u32 };
    ((r5 << 3) | (r5 >> 2))
        | (((g5 << 3) | (g5 >> 2)) << 8)
        | (((b5 << 3) | (b5 >> 2)) << 16)
        | a
}

fn ia16_to_u32(v: u16) -> u32 {
    let i8 = (v >> 8) as u32;
    let a8 = (v & 0xFF) as u32;
    i8 | (i8 << 8) | (i8 << 16) | (a8 << 24)
}

fn blend_src_over_u32(dst_px: u32, col_px: u32) -> u32 {
    let a = (col_px >> 24) & 0xFF;
    if a == 0 {
        return dst_px;
    }
    if a == 255 {
        return col_px | 0xFF00_0000;
    }
    let inv = 255 - a;
    let s_rb = col_px & 0x00FF_00FF;
    let d_rb = dst_px & 0x00FF_00FF;
    let o_rb = ((s_rb * a + d_rb * inv + 0x0080_0080) >> 8) & 0x00FF_00FF;
    let sg = (col_px >> 8) & 0xFF;
    let dg = (dst_px >> 8) & 0xFF;
    let og = (sg * a + dg * inv + 128) >> 8;
    o_rb | (og << 8) | 0xFF00_0000
}

fn blend_fog_u32(col_px: u32, fog_c: [u8; 4], fa: u32, p0_is_fog: bool) -> u32 {
    let inv = 255 - fa;
    let s_rb = col_px & 0x00FF_00FF;
    let f_rb = (fog_c[0] as u32) | ((fog_c[2] as u32) << 16);
    let sg = (col_px >> 8) & 0xFF;
    let fg = fog_c[1] as u32;
    if p0_is_fog {
        let o_rb = ((f_rb * fa + s_rb * inv + 0x0080_0080) >> 8) & 0x00FF_00FF;
        let og = (fg * fa + sg * inv + 128) >> 8;
        o_rb | (og << 8) | 0xFF00_0000
    } else {
        let o_rb = ((s_rb * fa + f_rb * inv + 0x0080_0080) >> 8) & 0x00FF_00FF;
        let og = (sg * fa + fg * inv + 128) >> 8;
        o_rb | (og << 8) | 0xFF00_0000
    }
}

fn lerp_u32_rgba(t0: u32, t1: u32, frac: u32) -> u32 {
    let inv = 255 - frac;
    let rb0 = t0 & 0x00FF_00FF;
    let rb1 = t1 & 0x00FF_00FF;
    let rb = ((rb1 * frac + rb0 * inv + 0x0080_0080) >> 8) & 0x00FF_00FF;
    let g0 = (t0 >> 8) & 0xFF;
    let g1 = (t1 >> 8) & 0xFF;
    let g = (g1 * frac + g0 * inv + 128) >> 8;
    let a0 = (t0 >> 24) & 0xFF;
    let a1 = (t1 >> 24) & 0xFF;
    let a = (a1 * frac + a0 * inv + 128) >> 8;
    rb | (g << 8) | (a << 24)
}

const I4_RGBA_LUT: [u32; 16] = [
    0x0000_0000, 0x1111_1111, 0x2222_2222, 0x3333_3333,
    0x4444_4444, 0x5555_5555, 0x6666_6666, 0x7777_7777,
    0x8888_8888, 0x9999_9999, 0xAAAA_AAAA, 0xBBBB_BBBB,
    0xCCCC_CCCC, 0xDDDD_DDDD, 0xEEEE_EEEE, 0xFFFF_FFFF,
];

fn mul_rgb_u32(tx: u32, sr: u32, sg: u32, sb: u32) -> u32 {
    let r = (((tx & 0xFF) * sr) + 128) >> 8;
    let g = ((((tx >> 8) & 0xFF) * sg) + 128) >> 8;
    let b = ((((tx >> 16) & 0xFF) * sb) + 128) >> 8;
    r | (g << 8) | (b << 16) | 0xFF00_0000
}

fn mul_gray_u32(tx: u32, k: u32) -> u32 {
    let rb = (((tx & 0x00FF_00FF) * k + 0x0080_0080) >> 8) & 0x00FF_00FF;
    let g = ((((tx >> 8) & 0xFF) * k + 128) >> 8) << 8;
    rb | g | 0xFF00_0000
}

fn range_in_bounds(fp: i32, step: i32, len: usize, max_v: i32) -> bool {
    if len == 0 || max_v < 0 {
        return false;
    }
    let v0 = fp >> 16;
    if v0 < 0 || v0 > max_v {
        return false;
    }
    if len == 1 || step == 0 {
        return true;
    }
    let end_fp = (fp as i64) + (step as i64) * ((len - 1) as i64);
    let v1 = end_fp >> 16;
    v1 >= 0 && v1 <= (max_v as i64)
}

pub struct Rdp {
    pub scale: u32,
    pub tmem: [u8; 4096],
    tlut_rgba: [u32; 256],
    tlut_ia16: [u32; 256],
    pub tiles: [RdpTile; 8],
    tmem_gen: u64,
    tile_fmt_gen: [u64; 8],
    tile_size_gen: [u64; 8],
    decoded_tiles: [DecodedTile; 8],

    pub cimg_addr: u32,
    pub cimg_fmt: u8,
    pub cimg_siz: u8,
    pub cimg_width: u32,
    pub cimg_offscreen: bool,

    pub zimg_addr: u32,

    pub timg_addr: u32,
    pub timg_fmt: u8,
    pub timg_siz: u8,
    pub timg_width: u32,

    pub fill_color: u32,
    pub env_color: [u8; 4],
    pub prim_color: [u8; 4],
    pub prim_lod_frac: u8,
    pub blend_color: [u8; 4],
    pub fog_color: [u8; 4],

    pub combine_hi: u32,
    pub combine_lo: u32,
    cached_comb: CombDecoded,
    comb_key: (u32, u32, u32, [u8; 4], [u8; 4], u8),

    pub other_mode_h: u32,
    pub other_mode_l: u32,

    pub sc_x0: f32,
    pub sc_y0: f32,
    pub sc_x1: f32,
    pub sc_y1: f32,

    pub slots: [HiResSlot; 4],
    pub active_slot: usize,
    pub zbuf: Vec<u16>,
    pub zbuf_w: u32,
    pub zbuf_h: u32,

    pub frame_seq: u64,
    pub tris_last_frame: u32,
    pub cmds_last_frame: u32,
    pub px_untex: u64,
    pub px_tex0: u64,
    pub px_tri_gen: u64,
    pub px_tr_fast: u64,
    pub px_tr_gen: u64,
    pub px_fill: u64,
    pub hot_gen_comb: (u32, u32, u32),
    pub prof_tile_decodes: u64,
    pub prof_tile_texels: u64,
}

impl Rdp {
    pub fn new(scale: u32) -> Rdp {
        let s = scale.max(1).min(4);
        Rdp {
            scale: s,
            tmem: [0u8; 4096],
            tlut_rgba: [0u32; 256],
            tlut_ia16: [0u32; 256],
            tiles: [
                RdpTile::new(), RdpTile::new(), RdpTile::new(), RdpTile::new(),
                RdpTile::new(), RdpTile::new(), RdpTile::new(), RdpTile::new(),
            ],
            tmem_gen: 1,
            tile_fmt_gen: [1; 8],
            tile_size_gen: [1; 8],
            decoded_tiles: [
                DecodedTile::new(), DecodedTile::new(), DecodedTile::new(), DecodedTile::new(),
                DecodedTile::new(), DecodedTile::new(), DecodedTile::new(), DecodedTile::new(),
            ],
            cimg_addr: 0,
            cimg_fmt: 0,
            cimg_siz: 2,
            cimg_width: 320,
            cimg_offscreen: false,
            zimg_addr: 0,
            timg_addr: 0,
            timg_fmt: 0,
            timg_siz: 2,
            timg_width: 1,
            fill_color: 0,
            env_color: [255, 255, 255, 255],
            prim_color: [255, 255, 255, 255],
            prim_lod_frac: 0,
            blend_color: [0, 0, 0, 0],
            fog_color: [0, 0, 0, 255],
            combine_hi: 0,
            combine_lo: 0,
            cached_comb: CombDecoded::new(),
            comb_key: (u32::MAX, u32::MAX, u32::MAX, [0; 4], [0; 4], 255),
            other_mode_h: 0,
            other_mode_l: 0,
            sc_x0: 0.0,
            sc_y0: 0.0,
            sc_x1: 320.0,
            sc_y1: 240.0,
            slots: [
                HiResSlot::new(), HiResSlot::new(), HiResSlot::new(), HiResSlot::new(),
            ],
            active_slot: 0,
            zbuf: Vec::new(),
            zbuf_w: 0,
            zbuf_h: 0,
            frame_seq: 1,
            tris_last_frame: 0,
            cmds_last_frame: 0,
            px_untex: 0,
            px_tex0: 0,
            px_tri_gen: 0,
            px_tr_fast: 0,
            px_tr_gen: 0,
            px_fill: 0,
            hot_gen_comb: (0, 0, 0),
            prof_tile_decodes: 0,
            prof_tile_texels: 0,
        }
    }

    pub fn cycle_type(&self) -> u32 {
        (self.other_mode_h >> 20) & 3
    }
    pub fn tlut_enabled(&self) -> bool {
        ((self.other_mode_h >> 14) & 3) != 0
    }
    pub fn tlut_is_ia16(&self) -> bool {
        ((self.other_mode_h >> 14) & 3) == 3
    }

    fn prep_tile(&self, tile_idx: usize) -> FastTile {
        let t = &self.tiles[tile_idx & 7];
        let scale_s = if t.shift_s == 0 {
            1.0
        } else if t.shift_s <= 10 {
            1.0 / ((1u32 << t.shift_s) as f32)
        } else {
            (1u32 << (16 - t.shift_s)) as f32
        };
        let scale_t = if t.shift_t == 0 {
            1.0
        } else if t.shift_t <= 10 {
            1.0 / ((1u32 << t.shift_t) as f32)
        } else {
            (1u32 << (16 - t.shift_t)) as f32
        };
        let uls = (t.uls as i32) >> 2;
        let ult = (t.ult as i32) >> 2;
        let lrs = (t.lrs as i32) >> 2;
        let lrt = (t.lrt as i32) >> 2;
        let max_s = (lrs - uls).max(0);
        let max_t = (lrt - ult).max(0);
        let mask_s_m = if t.mask_s != 0 { 1i32 << t.mask_s.min(10) } else { 0 };
        let mask_t_m = if t.mask_t != 0 { 1i32 << t.mask_t.min(10) } else { 0 };
        FastTile {
            fmt: t.fmt,
            siz: t.siz,
            tmem_base: (t.tmem as usize) * 8,
            line_bytes: (t.line as usize) * 8,
            palette_base: (t.palette as usize) << 4,
            scale_s,
            scale_t,
            uls,
            ult,
            max_s,
            max_t,
            span_s: (max_s + 1).max(1),
            span_t: (max_t + 1).max(1),
            cs: t.cs,
            ct: t.ct,
            ms: t.ms,
            mt: t.mt,
            mask_s_m,
            mask_t_m,
            simple_wrap_s: !t.cs && !t.ms && mask_s_m != 0,
            simple_wrap_t: !t.ct && !t.mt && mask_t_m != 0,
        }
    }

    fn decode_tile_rgba16(
        tmem: &[u8; 4096],
        ft: &FastTile,
        dec_w: usize,
        dec_h: usize,
        stride_shift: u32,
        out: &mut [u32],
    ) {
        let mr = [0xF800u32; 8];
        let mg = [0x07C0u32; 8];
        let mb = [0x003Eu32; 8];
        let ma = [1u32; 8];
        let zero = [0u32; 8];
        let a_ff = [0xFF00_0000u32; 8];
        let mlo = [0x0007_0707u32; 8];
        let mut ty = 0usize;
        while ty < dec_h {
            let row_base = ft.tmem_base + ty * ft.line_bytes;
            let odd_xor = (ty & 1) << 2;
            let dst_row = ty << stride_shift;
            let dst = &mut out[dst_row..dst_row + dec_w];
            let mut sx = 0usize;
            let mut chunks = dst.chunks_exact_mut(8);
            loop {
                let d = match chunks.next() { Some(v) => v, None => break };
                let mut src = [0u32; 8];
                let mut k = 0usize;
                while k < 8 {
                    let p = (row_base + (((sx + k) * 2) ^ odd_xor)) & 0xFFE;
                    src[k] = ((tmem[p] as u32) << 8) | (tmem[p + 1] as u32);
                    k += 1;
                }
                let r_hi = gamepkg::simd_u32x8_shr(gamepkg::simd_u32x8_and(src, mr), 8);
                let g_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mg), 5);
                let b_hi = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(src, mb), 18);
                let hi = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(r_hi, g_hi), b_hi);
                let lo = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(hi, 5), mlo);
                let rgb = gamepkg::simd_u32x8_or(hi, lo);
                let a_bit = gamepkg::simd_u32x8_and(src, ma);
                let a_mask = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_sub(zero, a_bit), a_ff);
                let res = gamepkg::simd_u32x8_or(rgb, a_mask);
                d[0] = res[0]; d[1] = res[1]; d[2] = res[2]; d[3] = res[3];
                d[4] = res[4]; d[5] = res[5]; d[6] = res[6]; d[7] = res[7];
                sx += 8;
            }
            for px in chunks.into_remainder().iter_mut() {
                let p = (row_base + ((sx * 2) ^ odd_xor)) & 0xFFE;
                *px = rgba16_to_u32(((tmem[p] as u16) << 8) | (tmem[p + 1] as u16));
                sx += 1;
            }
            ty += 1;
        }
    }

    fn decode_tile_buf(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        ft: &FastTile,
        dec_w: usize,
        dec_h: usize,
        stride_shift: u32,
        tlut: bool,
        out: &mut [u32],
    ) {
        match (ft.fmt, ft.siz) {
            (0, 2) => Self::decode_tile_rgba16(tmem, ft, dec_w, dec_h, stride_shift, out),
            (0, 3) => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        let p_lo = (row_base + ((sx * 2) ^ odd_xor)) & 0x7FE;
                        let p_hi = p_lo | 0x800;
                        *px = pack_rgba(
                            tmem[p_lo] as u32, tmem[p_lo + 1] as u32,
                            tmem[p_hi] as u32, tmem[p_hi + 1] as u32,
                        );
                        sx += 1;
                    }
                    ty += 1;
                }
            }
            (2, 0) => {
                let pal = ft.palette_base;
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    let mut pairs = dst.chunks_exact_mut(2);
                    loop {
                        let d = match pairs.next() { Some(v) => v, None => break };
                        let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                        d[0] = tlut_tbl[(pal | ((b >> 4) as usize)) & 0xFF];
                        d[1] = tlut_tbl[(pal | ((b & 0xF) as usize)) & 0xFF];
                        sx += 2;
                    }
                    for px in pairs.into_remainder().iter_mut() {
                        let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                        *px = tlut_tbl[(pal | ((b >> 4) as usize)) & 0xFF];
                    }
                    ty += 1;
                }
            }
            (2, 1) => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        *px = tlut_tbl[tmem[(row_base + (sx ^ odd_xor)) & 0xFFF] as usize];
                        sx += 1;
                    }
                    ty += 1;
                }
            }
            (3, 0) => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                        let nib = if (sx & 1) == 0 { b >> 4 } else { b & 0xF };
                        let i3 = (nib >> 1) as u32;
                        let i8 = (i3 << 5) | (i3 << 2) | (i3 >> 1);
                        let a = if (nib & 1) != 0 { 0xFF00_0000u32 } else { 0u32 };
                        *px = i8 | (i8 << 8) | (i8 << 16) | a;
                        sx += 1;
                    }
                    ty += 1;
                }
            }
            (3, 1) => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        let b = tmem[(row_base + (sx ^ odd_xor)) & 0xFFF];
                        let i4 = (b >> 4) as u32;
                        let a4 = (b & 0xF) as u32;
                        let i8 = (i4 << 4) | i4;
                        let a8 = (a4 << 4) | a4;
                        *px = i8 | (i8 << 8) | (i8 << 16) | (a8 << 24);
                        sx += 1;
                    }
                    ty += 1;
                }
            }
            (3, 2) => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        let p = (row_base + ((sx * 2) ^ odd_xor)) & 0xFFE;
                        let i8 = tmem[p] as u32;
                        let a8 = tmem[p + 1] as u32;
                        *px = i8 | (i8 << 8) | (i8 << 16) | (a8 << 24);
                        sx += 1;
                    }
                    ty += 1;
                }
            }
            (4, 0) => {
                let pal = ft.palette_base;
                let mut ty = 0usize;
                if tlut {
                    while ty < dec_h {
                        let row_base = ft.tmem_base + ty * ft.line_bytes;
                        let odd_xor = (ty & 1) << 2;
                        let dst_row = ty << stride_shift;
                        let dst = &mut out[dst_row..dst_row + dec_w];
                        let mut sx = 0usize;
                        let mut pairs = dst.chunks_exact_mut(2);
                        loop {
                            let d = match pairs.next() { Some(v) => v, None => break };
                            let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                            d[0] = tlut_tbl[(pal | ((b >> 4) as usize)) & 0xFF];
                            d[1] = tlut_tbl[(pal | ((b & 0xF) as usize)) & 0xFF];
                            sx += 2;
                        }
                        for px in pairs.into_remainder().iter_mut() {
                            let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                            *px = tlut_tbl[(pal | ((b >> 4) as usize)) & 0xFF];
                        }
                        ty += 1;
                    }
                } else {
                    while ty < dec_h {
                        let row_base = ft.tmem_base + ty * ft.line_bytes;
                        let odd_xor = (ty & 1) << 2;
                        let dst_row = ty << stride_shift;
                        let dst = &mut out[dst_row..dst_row + dec_w];
                        let mut sx = 0usize;
                        let mut pairs = dst.chunks_exact_mut(2);
                        loop {
                            let d = match pairs.next() { Some(v) => v, None => break };
                            let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                            d[0] = I4_RGBA_LUT[(b >> 4) as usize];
                            d[1] = I4_RGBA_LUT[(b & 0xF) as usize];
                            sx += 2;
                        }
                        for px in pairs.into_remainder().iter_mut() {
                            let b = tmem[(row_base + ((sx >> 1) ^ odd_xor)) & 0xFFF];
                            *px = I4_RGBA_LUT[(b >> 4) as usize];
                        }
                        ty += 1;
                    }
                }
            }
            (4, 1) => {
                let mut ty = 0usize;
                if tlut {
                    while ty < dec_h {
                        let row_base = ft.tmem_base + ty * ft.line_bytes;
                        let odd_xor = (ty & 1) << 2;
                        let dst_row = ty << stride_shift;
                        let dst = &mut out[dst_row..dst_row + dec_w];
                        let mut sx = 0usize;
                        for px in dst.iter_mut() {
                            *px = tlut_tbl[tmem[(row_base + (sx ^ odd_xor)) & 0xFFF] as usize];
                            sx += 1;
                        }
                        ty += 1;
                    }
                } else {
                    while ty < dec_h {
                        let row_base = ft.tmem_base + ty * ft.line_bytes;
                        let odd_xor = (ty & 1) << 2;
                        let dst_row = ty << stride_shift;
                        let dst = &mut out[dst_row..dst_row + dec_w];
                        let mut sx = 0usize;
                        for px in dst.iter_mut() {
                            let i8 = tmem[(row_base + (sx ^ odd_xor)) & 0xFFF] as u32;
                            *px = i8 * 0x0101_0101;
                            sx += 1;
                        }
                        ty += 1;
                    }
                }
            }
            _ => {
                let mut ty = 0usize;
                while ty < dec_h {
                    let row_base = ft.tmem_base + ty * ft.line_bytes;
                    let odd_xor = (ty & 1) << 2;
                    let dst_row = ty << stride_shift;
                    let dst = &mut out[dst_row..dst_row + dec_w];
                    let mut sx = 0usize;
                    for px in dst.iter_mut() {
                        *px = if tlut {
                            tlut_tbl[tmem[(row_base + (sx ^ odd_xor)) & 0xFFF] as usize]
                        } else {
                            0xFFFF_FFFF
                        };
                        sx += 1;
                    }
                    ty += 1;
                }
            }
        }
    }

    fn ensure_decoded_tile(&mut self, tile_idx: usize) {
        let idx = tile_idx & 7;
        let tlut_bits = ((self.other_mode_h >> 14) & 3) as u8;
        let tg = self.tmem_gen;
        let fg = self.tile_fmt_gen[idx];
        let sg = self.tile_size_gen[idx];
        if self.decoded_tiles[idx].tmem_gen == tg
            && self.decoded_tiles[idx].fmt_gen == fg
            && self.decoded_tiles[idx].size_gen == sg
            && self.decoded_tiles[idx].tlut_bits == tlut_bits
        {
            return;
        }
        let ft = self.prep_tile(idx);
        let dec_w = if ft.cs && ft.mask_s_m != 0 {
            (ft.span_s as usize).min(ft.mask_s_m as usize)
        } else if ft.mask_s_m != 0 {
            ft.mask_s_m as usize
        } else {
            ft.span_s as usize
        };
        let dec_h = if ft.ct && ft.mask_t_m != 0 {
            (ft.span_t as usize).min(ft.mask_t_m as usize)
        } else if ft.mask_t_m != 0 {
            ft.mask_t_m as usize
        } else {
            ft.span_t as usize
        };

        let pixels_unchanged = self.decoded_tiles[idx].valid
            && self.decoded_tiles[idx].tmem_gen == tg
            && self.decoded_tiles[idx].fmt_gen == fg
            && self.decoded_tiles[idx].tlut_bits == tlut_bits
            && dec_w <= self.decoded_tiles[idx].dec_w
            && dec_h <= self.decoded_tiles[idx].dec_h;

        if pixels_unchanged {
            let dt = &mut self.decoded_tiles[idx];
            dt.size_gen = sg;
            dt.s_mask = if ft.simple_wrap_s { (ft.mask_s_m - 1) as usize } else { 0 };
            dt.t_mask = if ft.simple_wrap_t { (ft.mask_t_m - 1) as usize } else { 0 };
            dt.simple_wrap = ft.simple_wrap_s && ft.simple_wrap_t;
            dt.can_direct_s = dt.use_fast && !ft.ms;
            dt.can_direct_t = dt.use_fast && !ft.mt;
            let raw_sm = if !ft.cs && ft.mask_s_m != 0 { ft.mask_s_m - 1 }
                else if ft.mask_s_m != 0 { ft.max_s.min(ft.mask_s_m - 1) }
                else { ft.max_s };
            let raw_tm = if !ft.ct && ft.mask_t_m != 0 { ft.mask_t_m - 1 }
                else if ft.mask_t_m != 0 { ft.max_t.min(ft.mask_t_m - 1) }
                else { ft.max_t };
            dt.direct_s_max = raw_sm.min((dt.dec_w as i32) - 1);
            dt.direct_t_max = raw_tm.min((dt.dec_h as i32) - 1);
            dt.ft = ft;
            return;
        }

        let mut stride_shift = 0u32;
        while stride_shift < 10 && (1usize << stride_shift) < dec_w {
            stride_shift += 1;
        }
        let stride = 1usize << stride_shift;
        let cap = dec_h.saturating_mul(stride);
        let tlut = tlut_bits != 0;
        let tlut_tbl = if tlut_bits == 3 { &self.tlut_ia16 } else { &self.tlut_rgba };
        let tmem = &self.tmem;
        let dt = &mut self.decoded_tiles[idx];
        dt.tmem_gen = tg;
        dt.fmt_gen = fg;
        dt.size_gen = sg;
        dt.tlut_bits = tlut_bits;
        dt.dec_w = dec_w;
        dt.dec_h = dec_h;
        dt.stride_shift = stride_shift;
        dt.s_mask = if ft.simple_wrap_s { (ft.mask_s_m - 1) as usize } else { 0 };
        dt.t_mask = if ft.simple_wrap_t { (ft.mask_t_m - 1) as usize } else { 0 };
        dt.simple_wrap = ft.simple_wrap_s && ft.simple_wrap_t;

        if dec_w >= 1 && dec_h >= 1 && stride >= dec_w && cap <= 4096 {
            Self::decode_tile_buf(tmem, tlut_tbl, &ft, dec_w, dec_h, stride_shift, tlut, &mut dt.fast_tex[..cap]);
            dt.use_fast = true;
            dt.valid = true;
            self.prof_tile_decodes += 1;
            self.prof_tile_texels += (dec_w * dec_h) as u64;
        } else if dec_w >= 1 && dec_h >= 1 && stride >= dec_w && cap <= 32768 {
            if dt.big_tex.len() < cap {
                dt.big_tex.resize(cap, 0u32);
            }
            Self::decode_tile_buf(tmem, tlut_tbl, &ft, dec_w, dec_h, stride_shift, tlut, &mut dt.big_tex[..cap]);
            dt.use_fast = false;
            dt.valid = true;
            self.prof_tile_decodes += 1;
            self.prof_tile_texels += (dec_w * dec_h) as u64;
        } else {
            dt.use_fast = false;
            dt.valid = false;
        }
        dt.can_direct_s = dt.use_fast && !ft.ms;
        dt.can_direct_t = dt.use_fast && !ft.mt;
        let raw_sm = if !ft.cs && ft.mask_s_m != 0 { ft.mask_s_m - 1 }
            else if ft.mask_s_m != 0 { ft.max_s.min(ft.mask_s_m - 1) }
            else { ft.max_s };
        let raw_tm = if !ft.ct && ft.mask_t_m != 0 { ft.mask_t_m - 1 }
            else if ft.mask_t_m != 0 { ft.max_t.min(ft.mask_t_m - 1) }
            else { ft.max_t };
        dt.direct_s_max = raw_sm.min((dec_w as i32) - 1);
        dt.direct_t_max = raw_tm.min((dec_h as i32) - 1);
        dt.ft = ft;
    }

    fn ensure_comb(&mut self) {
        let cyc = self.cycle_type();
        let key = (self.combine_hi, self.combine_lo, cyc, self.prim_color, self.env_color, self.prim_lod_frac);
        if self.comb_key == key {
            return;
        }
        self.comb_key = key;
        self.cached_comb = self.decode_combine_now();
    }

    fn classify_rgb_1cyc(a: u32, b: u32, c: u32, d: u32) -> u8 {
        if c >= 15 {
            return match d {
                1 => RGB_TEX0,
                3 => RGB_PRIM,
                4 => RGB_SHADE,
                5 => RGB_ENV,
                6 => RGB_ONE,
                _ => if d >= 7 { RGB_ZERO } else { RGB_GENERIC },
            };
        }
        if b >= 8 && d >= 7 {
            if (a == 1 && c == 4) || (a == 4 && c == 1) { return RGB_TEX0_MUL_SHADE; }
            if (a == 1 && c == 3) || (a == 3 && c == 1) { return RGB_TEX0_MUL_PRIM; }
            if (a == 1 && c == 5) || (a == 5 && c == 1) { return RGB_TEX0_MUL_ENV; }
        }
        if a == 3 && b == 5 && c == 1 && d == 5 {
            return RGB_LERP_PRIM_ENV_T0;
        }
        if a == 2 && b == 1 && c == 9 && d == 1 {
            return RGB_LERP_T1_T0_T1A;
        }
        RGB_GENERIC
    }

    fn classify_a_1cyc(a: u32, b: u32, c: u32, d: u32) -> u8 {
        if c == 7 {
            return match d {
                1 => A_TEX0,
                3 => A_PRIM,
                4 => A_SHADE,
                5 => A_ENV,
                6 => A_ONE,
                _ => if d == 7 { A_ZERO } else { A_GENERIC },
            };
        }
        if b == 7 && d == 7 {
            if (a == 1 && c == 4) || (a == 4 && c == 1) { return A_TEX0_MUL_SHADE; }
            if (a == 1 && c == 3) || (a == 3 && c == 1) { return A_TEX0_MUL_PRIM; }
            if (a == 1 && c == 5) || (a == 5 && c == 1) { return A_TEX0_MUL_ENV; }
            if a == 6 && c == 1 { return A_TEX0; }
            if a == 6 && c == 3 { return A_PRIM; }
            if a == 6 && c == 4 { return A_SHADE; }
            if a == 6 && c == 5 { return A_ENV; }
        }
        if a == 2 && b == 1 && c == 1 && d == 1 {
            return A_LERP_T1_T0_T0A;
        }
        A_GENERIC
    }

    fn decode_combine_now(&self) -> CombDecoded {
        let hi = self.combine_hi;
        let lo = self.combine_lo;
        let two_cycle = self.cycle_type() == 1;
        let a0 = (hi >> 20) & 0xF;
        let c0 = (hi >> 15) & 0x1F;
        let aa0 = (hi >> 12) & 0x7;
        let ac0 = (hi >> 9) & 0x7;
        let b0 = (lo >> 28) & 0xF;
        let d0 = (lo >> 15) & 0x7;
        let ab0 = (lo >> 12) & 0x7;
        let ad0 = (lo >> 9) & 0x7;

        let a1 = (hi >> 5) & 0xF;
        let c1 = hi & 0x1F;
        let b1 = (lo >> 24) & 0xF;
        let aa1 = (lo >> 21) & 0x7;
        let ac1 = (lo >> 18) & 0x7;
        let d1 = (lo >> 6) & 0x7;
        let ab1 = (lo >> 3) & 0x7;
        let ad1 = lo & 0x7;

        let is_trilerp_rgb = a0 == 2 && b0 == 1 && (c0 == 13 || c0 == 14) && d0 == 1;
        let is_trilerp_a = aa0 == 2 && ab0 == 1 && (ac0 == 0 || ac0 == 6) && ad0 == 1;

        let fast_rgb = if !two_cycle {
            Self::classify_rgb_1cyc(a0, b0, c0, d0)
        } else if c1 >= 15 {
            match d1 {
                0 => if is_trilerp_rgb { RGB_TRILERP } else { Self::classify_rgb_1cyc(a0, b0, c0, d0) },
                3 => RGB_PRIM,
                4 => RGB_SHADE,
                5 => RGB_ENV,
                6 => RGB_ONE,
                7 => RGB_ZERO,
                _ => RGB_GENERIC,
            }
        } else if b1 >= 8 && d1 >= 7 && a1 == 0 {
            let cyc0 = if is_trilerp_rgb { RGB_TRILERP } else { Self::classify_rgb_1cyc(a0, b0, c0, d0) };
            match (cyc0, c1) {
                (RGB_TEX0, 4) => RGB_TEX0_MUL_SHADE,
                (RGB_TEX0, 3) => RGB_TEX0_MUL_PRIM,
                (RGB_TEX0, 5) => RGB_TEX0_MUL_ENV,
                (RGB_TRILERP, 4) => RGB_TRILERP_MUL_SHADE,
                (RGB_TRILERP, 3) => RGB_TRILERP_MUL_PRIM,
                _ => RGB_GENERIC,
            }
        } else {
            RGB_GENERIC
        };

        let fast_a = if !two_cycle {
            Self::classify_a_1cyc(aa0, ab0, ac0, ad0)
        } else if ac1 == 7 {
            match ad1 {
                0 => if is_trilerp_a { A_TRILERP } else { Self::classify_a_1cyc(aa0, ab0, ac0, ad0) },
                3 => A_PRIM,
                4 => A_SHADE,
                5 => A_ENV,
                6 => A_ONE,
                7 => A_ZERO,
                _ => A_GENERIC,
            }
        } else if ab1 == 7 && ad1 == 7 && aa1 == 0 {
            let cyc0a = if is_trilerp_a { A_TRILERP } else { Self::classify_a_1cyc(aa0, ab0, ac0, ad0) };
            match (cyc0a, ac1) {
                (A_TEX0, 4) => A_TEX0_MUL_SHADE,
                (A_TEX0, 3) => A_TEX0_MUL_PRIM,
                (A_TEX0, 5) => A_TEX0_MUL_ENV,
                (A_TRILERP, 4) => A_TRILERP_MUL_SHADE,
                _ => A_GENERIC,
            }
        } else {
            A_GENERIC
        };

        let mut uses_t0 = a0 == 1 || b0 == 1 || c0 == 1 || c0 == 8 || d0 == 1
            || aa0 == 1 || ab0 == 1 || ac0 == 1 || ad0 == 1
            || (two_cycle && (a1 == 2 || b1 == 2 || c1 == 2 || c1 == 9 || d1 == 2
                || aa1 == 2 || ab1 == 2 || ac1 == 2 || ad1 == 2));

        let mut uses_t1 = a0 == 2 || b0 == 2 || c0 == 2 || c0 == 9 || d0 == 2
            || aa0 == 2 || ab0 == 2 || ac0 == 2 || ad0 == 2
            || (two_cycle && (a1 == 1 || b1 == 1 || c1 == 1 || c1 == 8 || d1 == 1
                || aa1 == 1 || ab1 == 1 || ac1 == 1 || ad1 == 1));

        if fast_rgb <= RGB_ENV && fast_a <= A_ENV {
            uses_t0 = false;
            uses_t1 = false;
        }

        let zero_t0a_means_zero_a = fast_a == A_TEX0
            || fast_a == A_TEX0_MUL_SHADE
            || fast_a == A_TEX0_MUL_PRIM
            || fast_a == A_TEX0_MUL_ENV;

        CombDecoded {
            a0, b0, c0, d0, aa0, ab0, ac0, ad0,
            a1, b1, c1, d1, aa1, ab1, ac1, ad1,
            prim: self.prim_color,
            env_c: self.env_color,
            prim_lod: self.prim_lod_frac,
            two_cycle,
            uses_t0,
            uses_t1,
            fast_rgb,
            fast_a,
            zero_t0a_means_zero_a,
        }
    }

    fn decode_blend(&self, two_cycle: bool) -> BlendDecoded {
        let oml = self.other_mode_l;
        let alpha_cmp = (oml & 1) != 0;
        let cvg_alpha = (oml & (1 << 12)) != 0;
        let force_bl = (oml & (1 << 14)) != 0;
        let p0 = (oml >> 30) & 3;
        let m0 = (oml >> 22) & 3;
        let a0 = (oml >> 26) & 3;
        let has_fog = two_cycle && (p0 == 2 || m0 == 2) && (a0 == 1 || a0 == 2);
        let a_sel = if two_cycle { (oml >> 24) & 3 } else { (oml >> 26) & 3 };
        let m_sel = if two_cycle { (oml >> 20) & 3 } else { (oml >> 22) & 3 };
        let b_sel = if two_cycle { (oml >> 16) & 3 } else { (oml >> 18) & 3 };
        let noop_bl = force_bl && m_sel == 0 && !(a_sel == 3 && b_sel == 3);
        let eff_force_bl = force_bl && !noop_bl;
        BlendDecoded {
            oml,
            alpha_cmp,
            cvg_alpha,
            bl_thresh: self.blend_color[3],
            has_fog,
            fog_p0_is_fog: p0 == 2,
            fog_use_shade_a: a0 == 1,
            force_bl: eff_force_bl,
            a_sel,
            m_sel,
            b_sel,
            simple_opaque: !eff_force_bl && !has_fog,
            std_alpha_blend: eff_force_bl && !has_fog && a_sel == 0 && m_sel == 1 && b_sel == 0,
            fog_opaque: has_fog && !eff_force_bl,
            fog_c: self.fog_color,
            bl_c: self.blend_color,
        }
    }

    pub fn select_color_slot(&mut self, addr: u32, width: u32) {
        let phys = addr & 0x007F_FFFF;
        let w = width.max(160).min(640);
        let h = if w <= 320 { 240u32 } else { 480u32 };

        let mut found = None;
        let mut i = 0usize;
        while i < 4 {
            if self.slots[i].phys_addr == phys && self.slots[i].width > 0 {
                found = Some(i);
                break;
            }
            i += 1;
        }
        let idx = match found {
            Some(i) => i,
            None => {
                let mut best = 0usize;
                let mut oldest = u64::MAX;
                let mut j = 0usize;
                while j < 4 {
                    if self.slots[j].width == 0 {
                        best = j;
                        break;
                    }
                    if self.slots[j].dirty_frame < oldest {
                        oldest = self.slots[j].dirty_frame;
                        best = j;
                    }
                    j += 1;
                }
                best
            }
        };
        self.active_slot = idx;
        let sw = w * self.scale;
        let sh = h * self.scale;
        let slot = &mut self.slots[idx];
        slot.phys_addr = phys;
        slot.base_w = w;
        slot.base_h = h;
        if slot.width != sw || slot.height != sh {
            slot.width = sw;
            slot.height = sh;
            slot.pixels.resize((sw * sh) as usize, 0xFF00_0000);
        }
        slot.dirty_frame = self.frame_seq;

        if self.zbuf_w != sw || self.zbuf_h != sh {
            self.zbuf_w = sw;
            self.zbuf_h = sh;
            self.zbuf.resize((sw * sh) as usize, 0xFFFFu16);
        }
    }

    pub fn find_slot_for_vi(&self, vi_origin: u32) -> Option<&HiResSlot> {
        let phys = vi_origin & 0x007F_FFFF;
        if phys == 0 { return None; }
        let mut best: Option<&HiResSlot> = None;
        let mut i = 0usize;
        while i < 4 {
            let s = &self.slots[i];
            if s.width > 0 {
                if s.phys_addr == phys { return Some(s); }
                let diff = if phys >= s.phys_addr { phys - s.phys_addr } else { s.phys_addr - phys };
                if diff <= 1280 { best = Some(s); }
            }
            i += 1;
        }
        best
    }

    // -----------------------------------------------------------------------
    // RDP State & TMEM Load Commands
    // -----------------------------------------------------------------------

    pub fn set_cimg(&mut self, w0: u32, phys_addr: u32) {
        self.cimg_fmt = ((w0 >> 21) & 7) as u8;
        self.cimg_siz = ((w0 >> 19) & 3) as u8;
        self.cimg_width = (w0 & 0xFFF) + 1;
        self.cimg_addr = phys_addr & 0x007F_FFFF;
        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 {
            self.cimg_offscreen = false;
        } else if self.cimg_width < 160 {
            self.cimg_offscreen = true;
        } else {
            self.cimg_offscreen = false;
            self.select_color_slot(self.cimg_addr, self.cimg_width);
        }
    }

    pub fn set_zimg(&mut self, phys_addr: u32) {
        self.zimg_addr = phys_addr & 0x007F_FFFF;
    }

    pub fn set_timg(&mut self, w0: u32, phys_addr: u32) {
        self.timg_fmt = ((w0 >> 21) & 7) as u8;
        self.timg_siz = ((w0 >> 19) & 3) as u8;
        self.timg_width = (w0 & 0xFFF) + 1;
        self.timg_addr = phys_addr & 0x007F_FFFF;
    }

    pub fn set_scissor(&mut self, w0: u32, w1: u32) {
        self.sc_x0 = ((w0 >> 12) & 0xFFF) as f32 * 0.25;
        self.sc_y0 = (w0 & 0xFFF) as f32 * 0.25;
        self.sc_x1 = ((w1 >> 12) & 0xFFF) as f32 * 0.25;
        self.sc_y1 = (w1 & 0xFFF) as f32 * 0.25;
    }

    pub fn set_tile(&mut self, w0: u32, w1: u32) {
        let idx = ((w1 >> 24) & 7) as usize;
        let t = &mut self.tiles[idx];
        let fmt = ((w0 >> 21) & 7) as u8;
        let siz = ((w0 >> 19) & 3) as u8;
        let line = ((w0 >> 9) & 0x1FF) as u16;
        let tmem = (w0 & 0x1FF) as u16;
        let palette = ((w1 >> 20) & 0xF) as u8;
        if t.fmt != fmt || t.siz != siz || t.line != line || t.tmem != tmem || t.palette != palette {
            self.tile_fmt_gen[idx] += 1;
        }
        t.fmt = fmt; t.siz = siz; t.line = line; t.tmem = tmem; t.palette = palette;
        t.ct = ((w1 >> 19) & 1) != 0;
        t.mt = ((w1 >> 18) & 1) != 0;
        t.mask_t = ((w1 >> 14) & 0xF) as u8;
        t.shift_t = ((w1 >> 10) & 0xF) as u8;
        t.cs = ((w1 >> 9) & 1) != 0;
        t.ms = ((w1 >> 8) & 1) != 0;
        t.mask_s = ((w1 >> 4) & 0xF) as u8;
        t.shift_s = (w1 & 0xF) as u8;
        self.tile_size_gen[idx] += 1;
    }

    pub fn set_tile_size(&mut self, w0: u32, w1: u32) {
        let idx = ((w1 >> 24) & 7) as usize;
        let t = &mut self.tiles[idx];
        t.uls = ((w0 >> 12) & 0xFFF) as u16;
        t.ult = (w0 & 0xFFF) as u16;
        t.lrs = ((w1 >> 12) & 0xFFF) as u16;
        t.lrt = (w1 & 0xFFF) as u16;
        self.tile_size_gen[idx] += 1;
    }

    pub fn load_block(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        self.tmem_gen += 1;
        let uls = ((w0 >> 12) & 0xFFF) as usize;
        let ult = (w0 & 0xFFF) as usize;
        let idx = ((w1 >> 24) & 7) as usize;
        let lrs = ((w1 >> 12) & 0xFFF) as usize;
        let dxt = (w1 & 0xFFF) as usize;

        let tmem_base = (self.tiles[idx].tmem as usize) * 8;
        let siz = self.timg_siz;
        let texels = lrs.saturating_sub(uls) + 1;

        let row_stride = match siz {
            0 => (self.timg_width as usize) / 2,
            1 => self.timg_width as usize,
            2 => (self.timg_width as usize) * 2,
            _ => (self.timg_width as usize) * 4,
        };
        let src_base = (self.timg_addr as usize)
            + ult * row_stride
            + match siz {
                0 => uls / 2,
                1 => uls,
                2 => uls * 2,
                _ => uls * 4,
            };

        if siz == 3 {
            let mut t = 0usize;
            let mut q = 0usize;
            let qwords = (texels + 1) / 2;
            while q < qwords {
                let src = src_base + q * 8;
                let odd_line = dxt != 0 && ((t >> 11) & 1) != 0;
                let word_off = (tmem_base + q * 4) ^ if odd_line { 4 } else { 0 };
                let dst_lo = word_off & 0x7FC;
                let dst_hi = dst_lo | 0x800;
                if src + 8 <= rdram.len() {
                    self.tmem[dst_lo] = rdram[src];
                    self.tmem[dst_lo + 1] = rdram[src + 1];
                    self.tmem[dst_lo + 2] = rdram[src + 4];
                    self.tmem[dst_lo + 3] = rdram[src + 5];
                    self.tmem[dst_hi] = rdram[src + 2];
                    self.tmem[dst_hi + 1] = rdram[src + 3];
                    self.tmem[dst_hi + 2] = rdram[src + 6];
                    self.tmem[dst_hi + 3] = rdram[src + 7];
                }
                if (q & 1) == 1 { t += dxt; }
                q += 1;
            }
            return;
        }

        let bytes = match siz {
            0 => (texels + 1) / 2,
            1 => texels,
            _ => texels * 2,
        };
        let qwords = (bytes + 7) / 8;
        let aligned_bytes = qwords * 8;
        if dxt == 0 && (tmem_base & 7) == 0 && tmem_base + aligned_bytes <= 4096 && src_base + aligned_bytes <= rdram.len() {
            self.tmem[tmem_base..tmem_base + aligned_bytes]
                .copy_from_slice(&rdram[src_base..src_base + aligned_bytes]);
            return;
        }
        let mut t = 0usize;
        let mut q = 0usize;
        while q < qwords {
            let src = src_base + q * 8;
            let dst = (tmem_base + q * 8) & 0xFF8;
            let odd_line = dxt != 0 && ((t >> 11) & 1) != 0;
            if src + 8 <= rdram.len() {
                if odd_line {
                    self.tmem[dst..dst + 4].copy_from_slice(&rdram[src + 4..src + 8]);
                    self.tmem[dst + 4..dst + 8].copy_from_slice(&rdram[src..src + 4]);
                } else {
                    self.tmem[dst..dst + 8].copy_from_slice(&rdram[src..src + 8]);
                }
            }
            t += dxt;
            q += 1;
        }
    }

    pub fn load_tile(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        self.tmem_gen += 1;
        let uls = (((w0 >> 12) & 0xFFF) >> 2) as usize;
        let ult = ((w0 & 0xFFF) >> 2) as usize;
        let idx = ((w1 >> 24) & 7) as usize;
        let lrs = (((w1 >> 12) & 0xFFF) >> 2) as usize;
        let lrt = ((w1 & 0xFFF) >> 2) as usize;

        let tmem_base = (self.tiles[idx].tmem as usize) * 8;
        let line_bytes = (self.tiles[idx].line as usize) * 8;
        let siz = self.timg_siz;
        let src_stride = match siz {
            0 => (self.timg_width as usize) / 2,
            1 => self.timg_width as usize,
            2 => (self.timg_width as usize) * 2,
            _ => (self.timg_width as usize) * 4,
        };
        let row_texels = lrs.saturating_sub(uls) + 1;
        let rows = lrt.saturating_sub(ult) + 1;

        if siz == 3 {
            let mut y = 0usize;
            while y < rows {
                let src_row = (self.timg_addr as usize) + (ult + y) * src_stride + uls * 4;
                let dst_row = tmem_base + y * line_bytes;
                let odd_xor = if (y & 1) != 0 { 4usize } else { 0usize };
                let mut x = 0usize;
                while x < row_texels {
                    let src = src_row + x * 4;
                    let d_off = (x * 2) ^ odd_xor;
                    let dst_lo = (dst_row + d_off) & 0x7FE;
                    let dst_hi = dst_lo | 0x800;
                    if src + 4 <= rdram.len() {
                        self.tmem[dst_lo] = rdram[src];
                        self.tmem[dst_lo + 1] = rdram[src + 1];
                        self.tmem[dst_hi] = rdram[src + 2];
                        self.tmem[dst_hi + 1] = rdram[src + 3];
                    }
                    x += 1;
                }
                y += 1;
            }
            return;
        }

        let copy_bytes = match siz {
            0 => (row_texels + 1) / 2,
            1 => row_texels,
            _ => row_texels * 2,
        };
        let mut y = 0usize;
        while y < rows {
            let src_row = (self.timg_addr as usize)
                + (ult + y) * src_stride
                + match siz { 0 => uls / 2, 1 => uls, _ => uls * 2 };
            let dst_row = tmem_base + y * line_bytes;
            let odd = (y & 1) != 0;
            let mut x = 0usize;
            if (dst_row & 7) == 0 && src_row + copy_bytes <= rdram.len() {
                while x + 8 <= copy_bytes {
                    let dst = (dst_row + x) & 0xFF8;
                    let src = src_row + x;
                    if odd {
                        self.tmem[dst..dst + 4].copy_from_slice(&rdram[src + 4..src + 8]);
                        self.tmem[dst + 4..dst + 8].copy_from_slice(&rdram[src..src + 4]);
                    } else {
                        self.tmem[dst..dst + 8].copy_from_slice(&rdram[src..src + 8]);
                    }
                    x += 8;
                }
            }
            while x < copy_bytes {
                let d_off = if odd { x ^ 4 } else { x };
                let dst = (dst_row + d_off) & 0xFFF;
                let src = src_row + x;
                if src < rdram.len() { self.tmem[dst] = rdram[src]; }
                x += 1;
            }
            y += 1;
        }
    }

    pub fn load_tlut(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        self.tmem_gen += 1;
        let uls = (((w0 >> 12) & 0xFFF) >> 2) as usize;
        let idx = ((w1 >> 24) & 7) as usize;
        let lrs = (((w1 >> 12) & 0xFFF) >> 2) as usize;
        let count = lrs.saturating_sub(uls) + 1;
        let tmem_base = (self.tiles[idx].tmem as usize) * 8;
        let src_base = (self.timg_addr as usize) + uls * 2;
        let mut i = 0usize;
        while i < count {
            let src = src_base + i * 2;
            let dst = (tmem_base + i * 8) & 0xFF8;
            if src + 2 <= rdram.len() {
                let hi = rdram[src];
                let lo = rdram[src + 1];
                self.tmem[dst] = hi; self.tmem[dst + 1] = lo;
                self.tmem[dst + 2] = hi; self.tmem[dst + 3] = lo;
                self.tmem[dst + 4] = hi; self.tmem[dst + 5] = lo;
                self.tmem[dst + 6] = hi; self.tmem[dst + 7] = lo;
                if dst >= 0x800 {
                    let pal_idx = ((dst - 0x800) >> 3) & 0xFF;
                    let v = ((hi as u16) << 8) | (lo as u16);
                    self.tlut_rgba[pal_idx] = rgba16_to_u32(v);
                    self.tlut_ia16[pal_idx] = ia16_to_u32(v);
                }
            }
            i += 1;
        }
    }

    // -----------------------------------------------------------------------
    // Texel Lookup & Coordinate Wrapping
    // -----------------------------------------------------------------------
    fn sample_tmem_coord(tmem: &[u8; 4096], tlut_tbl: &[u32; 256], ft: &FastTile, s: usize, t: usize, tlut: bool) -> u32 {
        let row_base = ft.tmem_base + t * ft.line_bytes;
        let odd_xor = (t & 1) << 2;
        match (ft.fmt, ft.siz) {
            (0, 2) => {
                let p = (row_base + ((s * 2) ^ odd_xor)) & 0xFFE;
                rgba16_to_u32(((tmem[p] as u16) << 8) | (tmem[p + 1] as u16))
            }
            (0, 3) => {
                let p_lo = (row_base + ((s * 2) ^ odd_xor)) & 0x7FE;
                let p_hi = p_lo | 0x800;
                pack_rgba(tmem[p_lo] as u32, tmem[p_lo + 1] as u32, tmem[p_hi] as u32, tmem[p_hi + 1] as u32)
            }
            (2, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let nib = if (s & 1) == 0 { b >> 4 } else { b & 0xF };
                tlut_tbl[(ft.palette_base | (nib as usize)) & 0xFF]
            }
            (2, 1) => tlut_tbl[tmem[(row_base + (s ^ odd_xor)) & 0xFFF] as usize],
            (3, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let nib = if (s & 1) == 0 { b >> 4 } else { b & 0xF };
                let i3 = (nib >> 1) as u32;
                let i8 = (i3 << 5) | (i3 << 2) | (i3 >> 1);
                i8 | (i8 << 8) | (i8 << 16) | if (nib & 1) != 0 { 0xFF00_0000 } else { 0 }
            }
            (3, 1) => {
                let b = tmem[(row_base + (s ^ odd_xor)) & 0xFFF];
                let i4 = (b >> 4) as u32;
                let a4 = (b & 0xF) as u32;
                let i8 = (i4 << 4) | i4;
                let a8 = (a4 << 4) | a4;
                i8 | (i8 << 8) | (i8 << 16) | (a8 << 24)
            }
            (3, 2) => {
                let p = (row_base + ((s * 2) ^ odd_xor)) & 0xFFE;
                let i8 = tmem[p] as u32;
                i8 | (i8 << 8) | (i8 << 16) | ((tmem[p + 1] as u32) << 24)
            }
            (4, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let i4 = (if (s & 1) == 0 { b >> 4 } else { b & 0xF }) as u32;
                if tlut { tlut_tbl[(ft.palette_base | (i4 as usize)) & 0xFF] } else { ((i4 << 4) | i4) * 0x0101_0101 }
            }
            (4, 1) => {
                let i8 = tmem[(row_base + (s ^ odd_xor)) & 0xFFF] as u32;
                if tlut { tlut_tbl[i8 as usize] } else { i8 * 0x0101_0101 }
            }
            _ => if tlut { tlut_tbl[tmem[(row_base + (s ^ odd_xor)) & 0xFFF] as usize] } else { 0xFFFF_FFFF },
        }
    }

    fn wrap_coord_s(ft: &FastTile, si: i32) -> usize {
        if ft.simple_wrap_s {
            (si & (ft.mask_s_m - 1)) as usize
        } else {
            let mut c = si;
            if ft.cs {
                if c < 0 { c = 0; } else if c > ft.max_s { c = ft.max_s; }
            }
            if ft.mask_s_m != 0 {
                if ft.ms && ((c & ft.mask_s_m) != 0) {
                    c = (ft.mask_s_m - 1) - (c & (ft.mask_s_m - 1));
                } else {
                    c &= ft.mask_s_m - 1;
                }
            } else if !ft.cs {
                let sp = ft.span_s;
                if sp <= 1 { c = 0; } else {
                    c %= sp;
                    if c < 0 { c += sp; }
                }
            }
            c.max(0) as usize
        }
    }

    fn wrap_coord_t(ft: &FastTile, ti: i32) -> usize {
        if ft.simple_wrap_t {
            (ti & (ft.mask_t_m - 1)) as usize
        } else {
            let mut c = ti;
            if ft.ct {
                if c < 0 { c = 0; } else if c > ft.max_t { c = ft.max_t; }
            }
            if ft.mask_t_m != 0 {
                if ft.mt && ((c & ft.mask_t_m) != 0) {
                    c = (ft.mask_t_m - 1) - (c & (ft.mask_t_m - 1));
                } else {
                    c &= ft.mask_t_m - 1;
                }
            } else if !ft.ct {
                let sp = ft.span_t;
                if sp <= 1 { c = 0; } else {
                    c %= sp;
                    if c < 0 { c += sp; }
                }
            }
            c.max(0) as usize
        }
    }

    fn sample_decoded_idx(tmem: &[u8; 4096], tlut_tbl: &[u32; 256], dt: &DecodedTile, s: usize, t: usize, tlut: bool) -> u32 {
        if dt.use_fast {
            return dt.fast_tex[((t << dt.stride_shift) | s) & 4095];
        }
        if dt.valid {
            let off = (t << dt.stride_shift) | s;
            if off < dt.big_tex.len() {
                return dt.big_tex[off];
            }
        }
        Self::sample_tmem_coord(tmem, tlut_tbl, &dt.ft, s, t, tlut)
    }

    fn sample_decoded_fp(tmem: &[u8; 4096], tlut_tbl: &[u32; 256], dt: &DecodedTile, s_fp: i32, t_fp: i32, tlut: bool) -> u32 {
        if dt.use_fast && dt.simple_wrap {
            let s = ((s_fp >> 16) as usize) & dt.s_mask;
            let t = ((t_fp >> 16) as usize) & dt.t_mask;
            return dt.fast_tex[((t << dt.stride_shift) | s) & 4095];
        }
        let s = Self::wrap_coord_s(&dt.ft, s_fp >> 16);
        let t = Self::wrap_coord_t(&dt.ft, t_fp >> 16);
        Self::sample_decoded_idx(tmem, tlut_tbl, dt, s, t, tlut)
    }

    fn sample_tmem_f32(tmem: &[u8; 4096], tlut_tbl: &[u32; 256], dt: &DecodedTile, s_tex: f32, t_tex: f32, tlut: bool) -> u32 {
        let sf = s_tex * dt.ft.scale_s;
        let tf = t_tex * dt.ft.scale_t;
        let si_raw = sf as i32 - if sf < 0.0 { 1 } else { 0 };
        let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
        let s = Self::wrap_coord_s(&dt.ft, si_raw - dt.ft.uls);
        let t = Self::wrap_coord_t(&dt.ft, ti_raw - dt.ft.ult);
        Self::sample_decoded_idx(tmem, tlut_tbl, dt, s, t, tlut)
    }

    // -----------------------------------------------------------------------
    // Split RGB / Alpha Color Combiner & Blender
    // -----------------------------------------------------------------------
    fn cc_rgb_a(cd: &CombDecoded, sel: u32, comb: [i32; 4], t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> [i32; 3] {
        match sel {
            0 => [comb[0], comb[1], comb[2]],
            1 => [t0[0], t0[1], t0[2]],
            2 => [t1[0], t1[1], t1[2]],
            3 => [cd.prim[0] as i32, cd.prim[1] as i32, cd.prim[2] as i32],
            4 => [sh[0], sh[1], sh[2]],
            5 => [cd.env_c[0] as i32, cd.env_c[1] as i32, cd.env_c[2] as i32],
            6 => [255, 255, 255],
            _ => [0, 0, 0],
        }
    }
    fn cc_rgb_b(cd: &CombDecoded, sel: u32, comb: [i32; 4], t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> [i32; 3] {
        match sel {
            0 => [comb[0], comb[1], comb[2]],
            1 => [t0[0], t0[1], t0[2]],
            2 => [t1[0], t1[1], t1[2]],
            3 => [cd.prim[0] as i32, cd.prim[1] as i32, cd.prim[2] as i32],
            4 => [sh[0], sh[1], sh[2]],
            5 => [cd.env_c[0] as i32, cd.env_c[1] as i32, cd.env_c[2] as i32],
            _ => [0, 0, 0],
        }
    }
    fn cc_rgb_c(cd: &CombDecoded, sel: u32, comb: [i32; 4], t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> [i32; 3] {
        match sel {
            0 => [comb[0], comb[1], comb[2]],
            1 => [t0[0], t0[1], t0[2]],
            2 => [t1[0], t1[1], t1[2]],
            3 => [cd.prim[0] as i32, cd.prim[1] as i32, cd.prim[2] as i32],
            4 => [sh[0], sh[1], sh[2]],
            5 => [cd.env_c[0] as i32, cd.env_c[1] as i32, cd.env_c[2] as i32],
            6 => [255, 255, 255],
            7 => [comb[3], comb[3], comb[3]],
            8 => [t0[3], t0[3], t0[3]],
            9 => [t1[3], t1[3], t1[3]],
            10 => { let v = cd.prim[3] as i32; [v, v, v] }
            11 => [sh[3], sh[3], sh[3]],
            12 => { let v = cd.env_c[3] as i32; [v, v, v] }
            13 | 14 => { let v = cd.prim_lod as i32; [v, v, v] }
            _ => [0, 0, 0],
        }
    }
    fn cc_rgb_d(cd: &CombDecoded, sel: u32, comb: [i32; 4], t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> [i32; 3] {
        match sel {
            0 => [comb[0], comb[1], comb[2]],
            1 => [t0[0], t0[1], t0[2]],
            2 => [t1[0], t1[1], t1[2]],
            3 => [cd.prim[0] as i32, cd.prim[1] as i32, cd.prim[2] as i32],
            4 => [sh[0], sh[1], sh[2]],
            5 => [cd.env_c[0] as i32, cd.env_c[1] as i32, cd.env_c[2] as i32],
            6 => [255, 255, 255],
            _ => [0, 0, 0],
        }
    }
    fn cc_alpha_abd(cd: &CombDecoded, sel: u32, comb: [i32; 4], t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> i32 {
        match sel {
            0 => comb[3],
            1 => t0[3],
            2 => t1[3],
            3 => cd.prim[3] as i32,
            4 => sh[3],
            5 => cd.env_c[3] as i32,
            6 => 255,
            _ => 0,
        }
    }
    fn cc_alpha_c(cd: &CombDecoded, sel: u32, t0: [i32; 4], t1: [i32; 4], sh: [i32; 4]) -> i32 {
        match sel {
            0 | 6 => cd.prim_lod as i32,
            1 => t0[3],
            2 => t1[3],
            3 => cd.prim[3] as i32,
            4 => sh[3],
            5 => cd.env_c[3] as i32,
            _ => 0,
        }
    }

    fn eval_combiner_u32(cd: &CombDecoded, t0_px: u32, t1_px: u32, sh: [i32; 4]) -> u32 {
        if cd.fast_rgb == RGB_GENERIC || cd.fast_a == A_GENERIC {
            return Self::eval_combiner_generic_u32(cd, t0_px, t1_px, sh);
        }
        let rgb = match cd.fast_rgb {
            RGB_ZERO => 0u32,
            RGB_ONE => 0x00FF_FFFFu32,
            RGB_SHADE => (sh[0] as u32) | ((sh[1] as u32) << 8) | ((sh[2] as u32) << 16),
            RGB_PRIM => (cd.prim[0] as u32) | ((cd.prim[1] as u32) << 8) | ((cd.prim[2] as u32) << 16),
            RGB_ENV => (cd.env_c[0] as u32) | ((cd.env_c[1] as u32) << 8) | ((cd.env_c[2] as u32) << 16),
            RGB_TEX0 => t0_px & 0x00FF_FFFF,
            RGB_TEX0_MUL_SHADE => mul_rgb_u32(t0_px, sh[0] as u32, sh[1] as u32, sh[2] as u32) & 0x00FF_FFFF,
            RGB_TEX0_MUL_PRIM => mul_rgb_u32(t0_px, cd.prim[0] as u32, cd.prim[1] as u32, cd.prim[2] as u32) & 0x00FF_FFFF,
            RGB_TEX0_MUL_ENV => mul_rgb_u32(t0_px, cd.env_c[0] as u32, cd.env_c[1] as u32, cd.env_c[2] as u32) & 0x00FF_FFFF,
            RGB_LERP_PRIM_ENV_T0 => {
                let tr = (t0_px & 0xFF) as i32;
                let tg = ((t0_px >> 8) & 0xFF) as i32;
                let tb = ((t0_px >> 16) & 0xFF) as i32;
                let r = clamp_u8_i32(((((cd.prim[0] as i32 - cd.env_c[0] as i32) * tr) + 128) >> 8) + cd.env_c[0] as i32);
                let g = clamp_u8_i32(((((cd.prim[1] as i32 - cd.env_c[1] as i32) * tg) + 128) >> 8) + cd.env_c[1] as i32);
                let b = clamp_u8_i32(((((cd.prim[2] as i32 - cd.env_c[2] as i32) * tb) + 128) >> 8) + cd.env_c[2] as i32);
                r | (g << 8) | (b << 16)
            }
            RGB_TRILERP => lerp_u32_rgba(t0_px, t1_px, cd.prim_lod as u32) & 0x00FF_FFFF,
            RGB_TRILERP_MUL_SHADE => {
                let m = lerp_u32_rgba(t0_px, t1_px, cd.prim_lod as u32);
                mul_rgb_u32(m, sh[0] as u32, sh[1] as u32, sh[2] as u32) & 0x00FF_FFFF
            }
            RGB_TRILERP_MUL_PRIM => {
                let m = lerp_u32_rgba(t0_px, t1_px, cd.prim_lod as u32);
                mul_rgb_u32(m, cd.prim[0] as u32, cd.prim[1] as u32, cd.prim[2] as u32) & 0x00FF_FFFF
            }
            _ => lerp_u32_rgba(t0_px, t1_px, (t1_px >> 24) & 0xFF) & 0x00FF_FFFF,
        };
        let a = match cd.fast_a {
            A_ZERO => 0u32,
            A_ONE => 255u32,
            A_SHADE => sh[3] as u32,
            A_PRIM => cd.prim[3] as u32,
            A_ENV => cd.env_c[3] as u32,
            A_TEX0 => (t0_px >> 24) & 0xFF,
            A_TEX0_MUL_SHADE => ((((t0_px >> 24) & 0xFF) * (sh[3] as u32)) + 128) >> 8,
            A_TEX0_MUL_PRIM => ((((t0_px >> 24) & 0xFF) * (cd.prim[3] as u32)) + 128) >> 8,
            A_TEX0_MUL_ENV => ((((t0_px >> 24) & 0xFF) * (cd.env_c[3] as u32)) + 128) >> 8,
            A_TRILERP => (lerp_u32_rgba(t0_px, t1_px, cd.prim_lod as u32) >> 24) & 0xFF,
            A_TRILERP_MUL_SHADE => {
                let ma = (lerp_u32_rgba(t0_px, t1_px, cd.prim_lod as u32) >> 24) & 0xFF;
                (ma * (sh[3] as u32) + 128) >> 8
            }
            _ => {
                let t0a = ((t0_px >> 24) & 0xFF) as i32;
                let t1a = ((t1_px >> 24) & 0xFF) as i32;
                clamp_u8_i32((((t1a - t0a) * t0a + 128) >> 8) + t0a)
            }
        };
        rgb | (a << 24)
    }

    fn eval_combiner_generic_u32(cd: &CombDecoded, t0_px: u32, t1_px: u32, sh: [i32; 4]) -> u32 {
        let t0 = [(t0_px & 0xFF) as i32, ((t0_px >> 8) & 0xFF) as i32, ((t0_px >> 16) & 0xFF) as i32, ((t0_px >> 24) & 0xFF) as i32];
        let t1 = [(t1_px & 0xFF) as i32, ((t1_px >> 8) & 0xFF) as i32, ((t1_px >> 16) & 0xFF) as i32, ((t1_px >> 24) & 0xFF) as i32];
        let zero = [0i32; 4];

        let va = Self::cc_rgb_a(cd, cd.a0, zero, t0, t1, sh);
        let vb = Self::cc_rgb_b(cd, cd.b0, zero, t0, t1, sh);
        let vc = Self::cc_rgb_c(cd, cd.c0, zero, t0, t1, sh);
        let vd = Self::cc_rgb_d(cd, cd.d0, zero, t0, t1, sh);

        let r0 = clamp_u8_i32((((va[0] - vb[0]) * vc[0] + 128) >> 8) + vd[0]) as i32;
        let g0 = clamp_u8_i32((((va[1] - vb[1]) * vc[1] + 128) >> 8) + vd[1]) as i32;
        let b0v = clamp_u8_i32((((va[2] - vb[2]) * vc[2] + 128) >> 8) + vd[2]) as i32;
        let al_a = Self::cc_alpha_abd(cd, cd.aa0, zero, t0, t1, sh);
        let al_b = Self::cc_alpha_abd(cd, cd.ab0, zero, t0, t1, sh);
        let al_c = Self::cc_alpha_c(cd, cd.ac0, t0, t1, sh);
        let al_d = Self::cc_alpha_abd(cd, cd.ad0, zero, t0, t1, sh);
        let alp0 = clamp_u8_i32((((al_a - al_b) * al_c + 128) >> 8) + al_d) as i32;

        if !cd.two_cycle {
            return pack_rgba(r0 as u32, g0 as u32, b0v as u32, alp0 as u32);
        }

        let comb = [r0, g0, b0v, alp0];
        let va1 = Self::cc_rgb_a(cd, cd.a1, comb, t1, t0, sh);
        let vb1 = Self::cc_rgb_b(cd, cd.b1, comb, t1, t0, sh);
        let vc1 = Self::cc_rgb_c(cd, cd.c1, comb, t1, t0, sh);
        let vd1 = Self::cc_rgb_d(cd, cd.d1, comb, t1, t0, sh);

        let r1 = clamp_u8_i32((((va1[0] - vb1[0]) * vc1[0] + 128) >> 8) + vd1[0]);
        let g1 = clamp_u8_i32((((va1[1] - vb1[1]) * vc1[1] + 128) >> 8) + vd1[1]);
        let b1v = clamp_u8_i32((((va1[2] - vb1[2]) * vc1[2] + 128) >> 8) + vd1[2]);
        let al_a1 = Self::cc_alpha_abd(cd, cd.aa1, comb, t1, t0, sh);
        let al_b1 = Self::cc_alpha_abd(cd, cd.ab1, comb, t1, t0, sh);
        let al_c1 = Self::cc_alpha_c(cd, cd.ac1, t1, t0, sh);
        let al_d1 = Self::cc_alpha_abd(cd, cd.ad1, comb, t1, t0, sh);
        let alp1 = clamp_u8_i32((((al_a1 - al_b1) * al_c1 + 128) >> 8) + al_d1);

        pack_rgba(r1, g1, b1v, alp1)
    }

    fn blend_pixel_decoded(bd: &BlendDecoded, dst_px: u32, mut col_px: u32, shade_a: u8) -> Option<u32> {
        let ca = (col_px >> 24) as u8;
        if bd.alpha_cmp && ca < bd.bl_thresh { return None; }
        if bd.cvg_alpha && ca == 0 { return None; }
        if bd.has_fog {
            let fa = if bd.fog_use_shade_a { shade_a as u32 } else { bd.fog_c[3] as u32 };
            col_px = (blend_fog_u32(col_px, bd.fog_c, fa, bd.fog_p0_is_fog) & 0x00FF_FFFF) | ((ca as u32) << 24);
        }
        if !bd.force_bl {
            return Some(col_px | 0xFF00_0000);
        }
        let a = match bd.a_sel {
            0 => ca as u32,
            1 => bd.fog_c[3] as u32,
            2 => shade_a as u32,
            _ => 0,
        };
        if bd.b_sel == 0 {
            if bd.m_sel == 1 {
                if a == 0 { return None; }
                if a == 255 { return Some(col_px | 0xFF00_0000); }
                let inv = 255 - a;
                let s_rb = col_px & 0x00FF_00FF;
                let d_rb = dst_px & 0x00FF_00FF;
                let o_rb = ((s_rb * a + d_rb * inv + 0x0080_0080) >> 8) & 0x00FF_00FF;
                let sg = (col_px >> 8) & 0xFF;
                let dg = (dst_px >> 8) & 0xFF;
                let og = (sg * a + dg * inv + 128) >> 8;
                return Some(o_rb | (og << 8) | 0xFF00_0000);
            }
            let (mr, mg, mb) = match bd.m_sel {
                2 => (bd.bl_c[0] as u32, bd.bl_c[1] as u32, bd.bl_c[2] as u32),
                3 => (bd.fog_c[0] as u32, bd.fog_c[1] as u32, bd.fog_c[2] as u32),
                _ => (col_px & 0xFF, (col_px >> 8) & 0xFF, (col_px >> 16) & 0xFF),
            };
            let inv = 255 - a;
            let rr = (((col_px & 0xFF) * a + mr * inv + 128) >> 8).min(255);
            let gg = ((((col_px >> 8) & 0xFF) * a + mg * inv + 128) >> 8).min(255);
            let bb = ((((col_px >> 16) & 0xFF) * a + mb * inv + 128) >> 8).min(255);
            Some(rr | (gg << 8) | (bb << 16) | 0xFF00_0000)
        } else {
            let (mr, mg, mb) = match bd.m_sel {
                1 => (dst_px & 0xFF, (dst_px >> 8) & 0xFF, (dst_px >> 16) & 0xFF),
                2 => (bd.bl_c[0] as u32, bd.bl_c[1] as u32, bd.bl_c[2] as u32),
                3 => (bd.fog_c[0] as u32, bd.fog_c[1] as u32, bd.fog_c[2] as u32),
                _ => (col_px & 0xFF, (col_px >> 8) & 0xFF, (col_px >> 16) & 0xFF),
            };
            let b_fac = if bd.b_sel == 3 { 0u32 } else { 255u32 };
            let denom = (a + b_fac).max(1);
            let rr = (((col_px & 0xFF) * a + mr * b_fac) / denom).min(255);
            let gg = ((((col_px >> 8) & 0xFF) * a + mg * b_fac) / denom).min(255);
            let bb = ((((col_px >> 16) & 0xFF) * a + mb * b_fac) / denom).min(255);
            Some(rr | (gg << 8) | (bb << 16) | 0xFF00_0000)
        }
    }

    fn write_offscreen_pixel(&self, rdram: &mut [u8], px: i32, py: i32, col_px: u32) {
        if px < 0 || py < 0 || px >= self.cimg_width as i32 { return; }
        let w = self.cimg_width as usize;
        let idx = (py as usize) * w + (px as usize);
        let base = self.cimg_addr as usize;
        let r = (col_px & 0xFF) as u8;
        let g = ((col_px >> 8) & 0xFF) as u8;
        let b = ((col_px >> 16) & 0xFF) as u8;
        let a = ((col_px >> 24) & 0xFF) as u8;
        match self.cimg_siz {
            1 => {
                let p = base + idx;
                if p < rdram.len() { rdram[p] = r; }
            }
            2 => {
                let p = base + idx * 2;
                if p + 2 <= rdram.len() {
                    let v: u16 = (((r as u16) >> 3) << 11)
                        | (((g as u16) >> 3) << 6)
                        | (((b as u16) >> 3) << 1)
                        | if a >= 128 { 1 } else { 0 };
                    let bytes = u16::to_be_bytes(v);
                    rdram[p] = bytes[0];
                    rdram[p + 1] = bytes[1];
                }
            }
            3 => {
                let p = base + idx * 4;
                if p + 4 <= rdram.len() {
                    rdram[p] = r; rdram[p + 1] = g; rdram[p + 2] = b; rdram[p + 3] = a;
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Primitives: FillRect (with 8-wide SIMD alpha blend), TexRect, Triangles
    // -----------------------------------------------------------------------

    fn fill_row_std_blend_simd(px_row: &mut [u32], col_px: u32) {
        let a = (col_px >> 24) & 0xFF;
        if a == 0 { return; }
        if a == 255 {
            px_row.fill(col_px | 0xFF00_0000);
            return;
        }
        let inv = 255 - a;
        let sr = (col_px & 0xFF) * a + 128;
        let sg = ((col_px >> 8) & 0xFF) * a + 128;
        let sb = ((col_px >> 16) & 0xFF) * a + 128;
        let inv_f = [inv as f32; 8];
        let sr_f = [sr as f32; 8];
        let sg_f = [sg as f32; 8];
        let sb_f = [sb as f32; 8];
        let mask_ff = [0xFFu32; 8];
        let alpha_v = [0xFF00_0000u32; 8];

        let mut chunks = px_row.chunks_exact_mut(8);
        loop {
            let d = match chunks.next() {
                Some(v) => v,
                None => break,
            };
            let dst = [d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]];
            let dr = gamepkg::simd_u32x8_and(dst, mask_ff);
            let dg = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(dst, 8), mask_ff);
            let db = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(dst, 16), mask_ff);
            let rf = gamepkg::simd_f32x8_mul_add(
                [dr[0] as f32, dr[1] as f32, dr[2] as f32, dr[3] as f32, dr[4] as f32, dr[5] as f32, dr[6] as f32, dr[7] as f32],
                inv_f, sr_f,
            );
            let gf = gamepkg::simd_f32x8_mul_add(
                [dg[0] as f32, dg[1] as f32, dg[2] as f32, dg[3] as f32, dg[4] as f32, dg[5] as f32, dg[6] as f32, dg[7] as f32],
                inv_f, sg_f,
            );
            let bf = gamepkg::simd_f32x8_mul_add(
                [db[0] as f32, db[1] as f32, db[2] as f32, db[3] as f32, db[4] as f32, db[5] as f32, db[6] as f32, db[7] as f32],
                inv_f, sb_f,
            );
            let or_u = [
                (rf[0] as u32) >> 8, (rf[1] as u32) >> 8, (rf[2] as u32) >> 8, (rf[3] as u32) >> 8,
                (rf[4] as u32) >> 8, (rf[5] as u32) >> 8, (rf[6] as u32) >> 8, (rf[7] as u32) >> 8,
            ];
            let og_u = [
                (gf[0] as u32) >> 8, (gf[1] as u32) >> 8, (gf[2] as u32) >> 8, (gf[3] as u32) >> 8,
                (gf[4] as u32) >> 8, (gf[5] as u32) >> 8, (gf[6] as u32) >> 8, (gf[7] as u32) >> 8,
            ];
            let ob_u = [
                (bf[0] as u32) >> 8, (bf[1] as u32) >> 8, (bf[2] as u32) >> 8, (bf[3] as u32) >> 8,
                (bf[4] as u32) >> 8, (bf[5] as u32) >> 8, (bf[6] as u32) >> 8, (bf[7] as u32) >> 8,
            ];
            let rg = gamepkg::simd_u32x8_or(or_u, gamepkg::simd_u32x8_shl(og_u, 8));
            let out = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(rg, gamepkg::simd_u32x8_shl(ob_u, 16)), alpha_v);
            d[0] = out[0]; d[1] = out[1]; d[2] = out[2]; d[3] = out[3];
            d[4] = out[4]; d[5] = out[5]; d[6] = out[6]; d[7] = out[7];
        }
        for px in chunks.into_remainder().iter_mut() {
            *px = blend_src_over_u32(*px, col_px);
        }
    }

    pub fn fill_rect(&mut self, xl: f32, yl: f32, xh: f32, yh: f32, rdram: &mut [u8]) {
        self.cmds_last_frame += 1;

        if self.cimg_offscreen {
            let cyc = self.cycle_type();
            let pad = if cyc >= 2 { 1.0 } else { 0.0 };
            let x0 = (xl.max(self.sc_x0).floor() as i32).max(0);
            let y0 = (yl.max(self.sc_y0).floor() as i32).max(0);
            let x1 = ((xh + pad).min(self.sc_x1).ceil() as i32).min(self.cimg_width as i32);
            let y1 = ((yh + pad).min(self.sc_y1).ceil() as i32).min(240);
            let col_px = if cyc == 3 {
                if self.cimg_siz == 1 {
                    let i8 = (self.fill_color >> 24) as u32;
                    pack_rgba(i8, i8, i8, 255)
                } else {
                    rgba16_to_u32((self.fill_color >> 16) as u16)
                }
            } else {
                self.ensure_comb();
                Self::eval_combiner_u32(&self.cached_comb, 0xFFFF_FFFF, 0xFFFF_FFFF, [255; 4])
            };
            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    self.write_offscreen_pixel(rdram, x, y, col_px);
                    x += 1;
                }
                y += 1;
            }
            return;
        }

        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 {
            let s = self.scale as f32;
            let w = self.zbuf_w as i32;
            let h = self.zbuf_h as i32;
            let x0 = ((xl.max(self.sc_x0) * s).floor() as i32).max(0).min(w);
            let y0 = ((yl.max(self.sc_y0) * s).floor() as i32).max(0).min(h);
            let x1 = (((xh + 1.0).min(self.sc_x1) * s).ceil() as i32).max(0).min(w);
            let y1 = (((yh + 1.0).min(self.sc_y1) * s).ceil() as i32).max(0).min(h);
            if x0 >= x1 || y0 >= y1 { return; }
            let zval = (self.fill_color & 0xFFFF) as u16;
            let mut y = y0;
            while y < y1 {
                let row = (y as usize) * (w as usize);
                self.zbuf[row + x0 as usize..row + x1 as usize].fill(zval);
                y += 1;
            }
            return;
        }

        if self.slots[self.active_slot].width == 0 {
            self.select_color_slot(self.cimg_addr, self.cimg_width);
        }
        let s = self.scale as f32;
        let w = self.slots[self.active_slot].width as i32;
        let h = self.slots[self.active_slot].height as i32;
        let cyc = self.cycle_type();
        let pad = if cyc >= 2 { 1.0 } else { 0.0 };
        let x0 = ((xl.max(self.sc_x0) * s).floor() as i32).max(0).min(w);
        let y0 = ((yl.max(self.sc_y0) * s).floor() as i32).max(0).min(h);
        let x1 = (((xh + pad).min(self.sc_x1) * s).ceil() as i32).max(0).min(w);
        let y1 = (((yh + pad).min(self.sc_y1) * s).ceil() as i32).max(0).min(h);
        if x0 >= x1 || y0 >= y1 { return; }
        self.px_fill += ((x1 - x0) as u64) * ((y1 - y0) as u64);

        if cyc == 3 {
            let px = if self.cimg_siz == 3 {
                let r = (self.fill_color >> 24) & 0xFF;
                let g = (self.fill_color >> 16) & 0xFF;
                let b = (self.fill_color >> 8) & 0xFF;
                r | (g << 8) | (b << 16) | 0xFF00_0000
            } else {
                rgba16_to_u32((self.fill_color >> 16) as u16) | 0xFF00_0000
            };
            let slot = &mut self.slots[self.active_slot];
            slot.dirty_frame = self.frame_seq;
            let mut y = y0;
            while y < y1 {
                let row = (y as usize) * (w as usize);
                slot.pixels[row + x0 as usize..row + x1 as usize].fill(px);
                y += 1;
            }
        } else {
            self.ensure_comb();
            let col_px = Self::eval_combiner_u32(&self.cached_comb, 0xFFFF_FFFF, 0xFFFF_FFFF, [255; 4]);
            let bd = self.decode_blend(self.cached_comb.two_cycle);
            let ca = (col_px >> 24) as u8;
            if (bd.alpha_cmp && ca < bd.bl_thresh) || (bd.cvg_alpha && ca == 0) { return; }
            let slot = &mut self.slots[self.active_slot];
            slot.dirty_frame = self.frame_seq;
            if bd.simple_opaque {
                let px = col_px | 0xFF00_0000;
                let mut y = y0;
                while y < y1 {
                    let row = (y as usize) * (w as usize);
                    slot.pixels[row + x0 as usize..row + x1 as usize].fill(px);
                    y += 1;
                }
            } else if bd.std_alpha_blend {
                let mut y = y0;
                while y < y1 {
                    let row = (y as usize) * (w as usize);
                    Self::fill_row_std_blend_simd(&mut slot.pixels[row + x0 as usize..row + x1 as usize], col_px);
                    y += 1;
                }
            } else {
                let mut y = y0;
                while y < y1 {
                    let row = (y as usize) * (w as usize);
                    for px in slot.pixels[row + x0 as usize..row + x1 as usize].iter_mut() {
                        if let Some(out) = Self::blend_pixel_decoded(&bd, *px, col_px, 255) {
                            *px = out;
                        }
                    }
                    y += 1;
                }
            }
        }
    }

    fn tex_rect_copy_row(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        t_idx: usize,
        s_start_fp: i32,
        s_step_fp: i32,
        px_row: &mut [u32],
        alpha_cmp: bool,
        bl_thresh: u8,
        tlut: bool,
    ) -> bool {
        let mut s_fp = s_start_fp;
        let mut all_opaque = true;
        let min_a = if alpha_cmp { bl_thresh } else { 1 };
        if dt0.use_fast {
            let row_off = t_idx << dt0.stride_shift;
            let tex = &*dt0.fast_tex;
            if dt0.can_direct_s && range_in_bounds(s_start_fp, s_step_fp, px_row.len(), dt0.direct_s_max) {
                if s_step_fp == 0x4000 && (s_fp & 0xFFFF) < 0x4000 {
                    let mut quads = px_row.chunks_exact_mut(4);
                    loop {
                        let q = match quads.next() { Some(v) => v, None => break };
                        let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                        if ((tx >> 24) as u8) >= min_a {
                            let c = tx | 0xFF00_0000;
                            q[0] = c; q[1] = c; q[2] = c; q[3] = c;
                        } else {
                            all_opaque = false;
                        }
                        s_fp = s_fp.wrapping_add(0x1_0000);
                    }
                    for px in quads.into_remainder().iter_mut() {
                        let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                        if ((tx >> 24) as u8) >= min_a { *px = tx | 0xFF00_0000; } else { all_opaque = false; }
                        s_fp = s_fp.wrapping_add(0x4000);
                    }
                    return all_opaque;
                }
                if s_step_fp == 0x8000 && (s_fp & 0xFFFF) < 0x8000 {
                    let mut pairs = px_row.chunks_exact_mut(2);
                    loop {
                        let p2 = match pairs.next() { Some(v) => v, None => break };
                        let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                        if ((tx >> 24) as u8) >= min_a {
                            let c = tx | 0xFF00_0000;
                            p2[0] = c; p2[1] = c;
                        } else {
                            all_opaque = false;
                        }
                        s_fp = s_fp.wrapping_add(0x1_0000);
                    }
                    for px in pairs.into_remainder().iter_mut() {
                        let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                        if ((tx >> 24) as u8) >= min_a { *px = tx | 0xFF00_0000; } else { all_opaque = false; }
                        s_fp = s_fp.wrapping_add(0x8000);
                    }
                    return all_opaque;
                }
                for px in px_row.iter_mut() {
                    let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                    if ((tx >> 24) as u8) >= min_a {
                        *px = tx | 0xFF00_0000;
                    } else {
                        all_opaque = false;
                    }
                    s_fp = s_fp.wrapping_add(s_step_fp);
                }
                return all_opaque;
            }
            if dt0.ft.simple_wrap_s {
                let s_mask = dt0.s_mask;
                for px in px_row.iter_mut() {
                    let tx = tex[(row_off | (((s_fp >> 16) as usize) & s_mask)) & 4095];
                    if ((tx >> 24) as u8) >= min_a {
                        *px = tx | 0xFF00_0000;
                    } else {
                        all_opaque = false;
                    }
                    s_fp = s_fp.wrapping_add(s_step_fp);
                }
                return all_opaque;
            }
            for px in px_row.iter_mut() {
                let s_idx = Self::wrap_coord_s(&dt0.ft, s_fp >> 16);
                let tx = tex[(row_off | s_idx) & 4095];
                if ((tx >> 24) as u8) >= min_a {
                    *px = tx | 0xFF00_0000;
                } else {
                    all_opaque = false;
                }
                s_fp = s_fp.wrapping_add(s_step_fp);
            }
            return all_opaque;
        }
        for px in px_row.iter_mut() {
            let s_idx = Self::wrap_coord_s(&dt0.ft, s_fp >> 16);
            let tx = Self::sample_decoded_idx(tmem, tlut_tbl, dt0, s_idx, t_idx, tlut);
            if ((tx >> 24) as u8) >= min_a {
                *px = tx | 0xFF00_0000;
            } else {
                all_opaque = false;
            }
            s_fp = s_fp.wrapping_add(s_step_fp);
        }
        all_opaque
    }

    fn tex_rect_1cyc_row(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        cd: &CombDecoded,
        bd: &BlendDecoded,
        t_idx: usize,
        s_start_fp: i32,
        s_step_fp: i32,
        px_row: &mut [u32],
        tlut: bool,
    ) -> bool {
        let mut s_fp = s_start_fp;
        let mut all_opaque = true;
        let row_off = t_idx << dt0.stride_shift;
        let s_direct = dt0.can_direct_s && range_in_bounds(s_start_fp, s_step_fp, px_row.len(), dt0.direct_s_max);
        let fast_simple = dt0.use_fast && dt0.ft.simple_wrap_s;
        let s_mask = dt0.s_mask;
        let tex = &*dt0.fast_tex;

        // Ultra-fast hoisted path: TEX0 opaque / cutout
        if dt0.use_fast && cd.fast_rgb == RGB_TEX0 && cd.fast_a == A_TEX0 && bd.simple_opaque {
            let min_a = if bd.alpha_cmp { bd.bl_thresh } else if bd.cvg_alpha { 1 } else { 0 };
            if min_a == 0 {
                if s_direct {
                    for px in px_row.iter_mut() {
                        *px = tex[(row_off | ((s_fp >> 16) as usize)) & 4095] | 0xFF00_0000;
                        s_fp = s_fp.wrapping_add(s_step_fp);
                    }
                } else if fast_simple {
                    for px in px_row.iter_mut() {
                        *px = tex[(row_off | (((s_fp >> 16) as usize) & s_mask)) & 4095] | 0xFF00_0000;
                        s_fp = s_fp.wrapping_add(s_step_fp);
                    }
                } else {
                    for px in px_row.iter_mut() {
                        let s_idx = Self::wrap_coord_s(&dt0.ft, s_fp >> 16);
                        *px = tex[(row_off | s_idx) & 4095] | 0xFF00_0000;
                        s_fp = s_fp.wrapping_add(s_step_fp);
                    }
                }
                return true;
            }
            for px in px_row.iter_mut() {
                let s_idx = if s_direct { (s_fp >> 16) as usize } else if fast_simple { ((s_fp >> 16) as usize) & s_mask } else { Self::wrap_coord_s(&dt0.ft, s_fp >> 16) };
                let tx = tex[(row_off | s_idx) & 4095];
                if ((tx >> 24) as u8) >= min_a {
                    *px = tx | 0xFF00_0000;
                } else {
                    all_opaque = false;
                }
                s_fp = s_fp.wrapping_add(s_step_fp);
            }
            return all_opaque;
        }

        // Ultra-fast hoisted path: TEX0 alpha-blended (font / HUD / UI sprites)
        if dt0.use_fast && bd.std_alpha_blend {
            let min_a = if bd.alpha_cmp { bd.bl_thresh } else { 1 };
            if cd.fast_rgb == RGB_TEX0 && cd.fast_a == A_TEX0 {
                if s_direct {
                    for px in px_row.iter_mut() {
                        let tx = tex[(row_off | ((s_fp >> 16) as usize)) & 4095];
                        s_fp = s_fp.wrapping_add(s_step_fp);
                        let ca = (tx >> 24) as u8;
                        if ca == 255 {
                            *px = tx | 0xFF00_0000;
                        } else if ca >= min_a && ca != 0 {
                            *px = blend_src_over_u32(*px, tx);
                            all_opaque = false;
                        } else {
                            all_opaque = false;
                        }
                    }
                    return all_opaque;
                }
            } else if cd.fast_rgb == RGB_PRIM && cd.fast_a == A_TEX0_MUL_PRIM {
                let prgb = (cd.prim[0] as u32) | ((cd.prim[1] as u32) << 8) | ((cd.prim[2] as u32) << 16);
                let pa = cd.prim[3] as u32;
                if pa == 0 { return false; }
                for px in px_row.iter_mut() {
                    let s_idx = if s_direct { (s_fp >> 16) as usize } else if fast_simple { ((s_fp >> 16) as usize) & s_mask } else { Self::wrap_coord_s(&dt0.ft, s_fp >> 16) };
                    let t0a = (tex[(row_off | s_idx) & 4095] >> 24) & 0xFF;
                    s_fp = s_fp.wrapping_add(s_step_fp);
                    if t0a == 0 {
                        all_opaque = false;
                        continue;
                    }
                    let ca = if pa == 255 { t0a } else { (t0a * pa + 128) >> 8 };
                    if ca == 255 {
                        *px = prgb | 0xFF00_0000;
                    } else if (ca as u8) >= min_a && ca != 0 {
                        *px = blend_src_over_u32(*px, prgb | (ca << 24));
                        all_opaque = false;
                    } else {
                        all_opaque = false;
                    }
                }
                return all_opaque;
            } else if cd.fast_rgb == RGB_TEX0_MUL_PRIM && cd.fast_a == A_TEX0_MUL_PRIM {
                let pr = cd.prim[0] as u32;
                let pg = cd.prim[1] as u32;
                let pb = cd.prim[2] as u32;
                let pa = cd.prim[3] as u32;
                if pa == 0 { return false; }
                let full_rgb = pr == 255 && pg == 255 && pb == 255;
                for px in px_row.iter_mut() {
                    let s_idx = if s_direct { (s_fp >> 16) as usize } else if fast_simple { ((s_fp >> 16) as usize) & s_mask } else { Self::wrap_coord_s(&dt0.ft, s_fp >> 16) };
                    let tx = tex[(row_off | s_idx) & 4095];
                    s_fp = s_fp.wrapping_add(s_step_fp);
                    let t0a = (tx >> 24) & 0xFF;
                    if t0a == 0 {
                        all_opaque = false;
                        continue;
                    }
                    let ca = if pa == 255 { t0a } else { (t0a * pa + 128) >> 8 };
                    if (ca as u8) >= min_a && ca != 0 {
                        let rgb = if full_rgb { tx } else { mul_rgb_u32(tx, pr, pg, pb) };
                        if ca == 255 {
                            *px = rgb | 0xFF00_0000;
                        } else {
                            *px = blend_src_over_u32(*px, (rgb & 0x00FF_FFFF) | (ca << 24));
                            all_opaque = false;
                        }
                    } else {
                        all_opaque = false;
                    }
                }
                return all_opaque;
            }
        }

        let std_bl = bd.std_alpha_blend;
        let opaque = bd.simple_opaque;
        let skip_zero_a = cd.zero_t0a_means_zero_a && (std_bl || bd.cvg_alpha || (bd.alpha_cmp && bd.bl_thresh > 0));
        for px in px_row.iter_mut() {
            let t0_px = if fast_simple {
                tex[(row_off | (((s_fp >> 16) as usize) & s_mask)) & 4095]
            } else if dt0.use_fast {
                tex[(row_off | Self::wrap_coord_s(&dt0.ft, s_fp >> 16)) & 4095]
            } else {
                Self::sample_decoded_idx(tmem, tlut_tbl, dt0, Self::wrap_coord_s(&dt0.ft, s_fp >> 16), t_idx, tlut)
            };
            s_fp = s_fp.wrapping_add(s_step_fp);
            if skip_zero_a && (t0_px >> 24) == 0 {
                all_opaque = false;
                continue;
            }
            let col_px = Self::eval_combiner_u32(cd, t0_px, 0xFFFF_FFFF, [255; 4]);
            let ca = (col_px >> 24) as u8;
            if (!bd.alpha_cmp || ca >= bd.bl_thresh) && (!bd.cvg_alpha || ca != 0) {
                if opaque {
                    *px = col_px | 0xFF00_0000;
                } else if std_bl {
                    if ca == 255 {
                        *px = col_px | 0xFF00_0000;
                    } else if ca != 0 {
                        *px = blend_src_over_u32(*px, col_px);
                        all_opaque = false;
                    } else {
                        all_opaque = false;
                    }
                } else if let Some(out) = Self::blend_pixel_decoded(bd, *px, col_px, 255) {
                    *px = out;
                    all_opaque = false;
                } else {
                    all_opaque = false;
                }
            } else {
                all_opaque = false;
            }
        }
        all_opaque
    }

    fn tex_rect_general_row(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        dt1: &DecodedTile,
        cd: &CombDecoded,
        bd: &BlendDecoded,
        cyc: u32,
        mut st_s: f32,
        mut st_t: f32,
        ds_px: f32,
        dt_px: f32,
        flip: bool,
        px_row: &mut [u32],
        tlut: bool,
    ) {
        for px in px_row.iter_mut() {
            let t0_px = Self::sample_tmem_f32(tmem, tlut_tbl, dt0, st_s, st_t, tlut);
            if cyc == 2 {
                let a = (t0_px >> 24) as u8;
                if if bd.alpha_cmp { a >= bd.bl_thresh } else { a != 0 } {
                    *px = t0_px | 0xFF00_0000;
                }
            } else {
                let t1_px = if cd.uses_t1 {
                    Self::sample_tmem_f32(tmem, tlut_tbl, dt1, st_s, st_t, tlut)
                } else {
                    0xFFFF_FFFF
                };
                let col_px = Self::eval_combiner_u32(cd, t0_px, t1_px, [255; 4]);
                if let Some(out) = Self::blend_pixel_decoded(bd, *px, col_px, 255) {
                    *px = out;
                }
            }
            if flip { st_t += dt_px; } else { st_s += ds_px; }
        }
    }

    pub fn tex_rect(
        &mut self,
        xl: f32,
        yl: f32,
        xh: f32,
        yh: f32,
        tile: usize,
        s0: f32,
        t0: f32,
        dsdx: f32,
        dtdy: f32,
        flip: bool,
        rdram: &mut [u8],
    ) {
        self.cmds_last_frame += 1;
        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 { return; }
        let cyc = self.cycle_type();
        let pad = if cyc >= 2 { 1.0 } else { 0.0 };
        let eff_dsdx = if cyc == 2 { dsdx * 0.25 } else { dsdx };
        self.ensure_comb();
        let t_idx0 = tile & 7;
        let t_idx1 = (tile + 1) & 7;
        self.ensure_decoded_tile(t_idx0);
        if self.cached_comb.uses_t1 {
            self.ensure_decoded_tile(t_idx1);
        }
        let tlut = self.tlut_enabled();
        let tlut_ia16 = self.tlut_is_ia16();

        if self.cimg_offscreen {
            let x0 = (xl.max(self.sc_x0).floor() as i32).max(0);
            let y0 = (yl.max(self.sc_y0).floor() as i32).max(0);
            let x1 = ((xh + pad).min(self.sc_x1).ceil() as i32).min(self.cimg_width as i32);
            let y1 = ((yh + pad).min(self.sc_y1).ceil() as i32).min(240);
            let tlut_tbl = if tlut_ia16 { &self.tlut_ia16 } else { &self.tlut_rgba };
            let mut py = y0;
            while py < y1 {
                let dy = py as f32 - yl;
                let mut px = x0;
                while px < x1 {
                    let dx = px as f32 - xl;
                    let (st_s, st_t) = if flip {
                        (s0 + dy * eff_dsdx, t0 + dx * dtdy)
                    } else {
                        (s0 + dx * eff_dsdx, t0 + dy * dtdy)
                    };
                    let t0_px = Self::sample_tmem_f32(&self.tmem, tlut_tbl, &self.decoded_tiles[t_idx0], st_s, st_t, tlut);
                    let col_px = if cyc == 2 {
                        t0_px
                    } else {
                        Self::eval_combiner_u32(&self.cached_comb, t0_px, 0xFFFF_FFFF, [255; 4])
                    };
                    if (col_px >> 24) != 0 {
                        self.write_offscreen_pixel(rdram, px, py, col_px);
                    }
                    px += 1;
                }
                py += 1;
            }
            return;
        }

        if self.slots[self.active_slot].width == 0 {
            self.select_color_slot(self.cimg_addr, self.cimg_width);
        }

        let scale_f = self.scale as f32;
        let inv_sc = 1.0 / scale_f;
        let w = self.slots[self.active_slot].width as i32;
        let h = self.slots[self.active_slot].height as i32;
        let x0 = ((xl.max(self.sc_x0) * scale_f).floor() as i32).max(0).min(w);
        let y0 = ((yl.max(self.sc_y0) * scale_f).floor() as i32).max(0).min(h);
        let x1 = (((xh + pad).min(self.sc_x1) * scale_f).ceil() as i32).max(0).min(w);
        let y1 = (((yh + pad).min(self.sc_y1) * scale_f).ceil() as i32).max(0).min(h);
        if x0 >= x1 || y0 >= y1 { return; }

        let bd = self.decode_blend(self.cached_comb.two_cycle);
        let slot_idx = self.active_slot;
        self.slots[slot_idx].dirty_frame = self.frame_seq;
        let px_area = ((x1 - x0) as u64) * ((y1 - y0) as u64);
        let use_fast = !flip && (cyc == 2 || !self.cached_comb.uses_t1);
        if use_fast {
            self.px_tr_fast += px_area;
        } else {
            self.px_tr_gen += px_area;
            self.hot_gen_comb = (self.combine_hi, self.combine_lo, bd.oml);
        }

        let tmem = &self.tmem;
        let tlut_tbl = if tlut_ia16 { &self.tlut_ia16 } else { &self.tlut_rgba };
        let cd = &self.cached_comb;
        let dt0 = &self.decoded_tiles[t_idx0];
        let dt1 = &self.decoded_tiles[t_idx1];
        let pixels = &mut self.slots[slot_idx].pixels;
        let ds_px = eff_dsdx * inv_sc;
        let dt_px = dtdy * inv_sc;
        let xs = x0 as usize;
        let xe = x1 as usize;
        let w_u = w as usize;

        if !flip && cyc == 2 {
            let s_start_f = (s0 + ((x0 as f32 + 0.5) * inv_sc - xl) * eff_dsdx) * dt0.ft.scale_s;
            let s_step_fp = ((ds_px * dt0.ft.scale_s) * 65536.0) as i32;
            let s_start_fp = (s_start_f * 65536.0) as i32 - (dt0.ft.uls << 16);
            let mut prev_t_idx = usize::MAX;
            let mut prev_row_off = 0usize;
            let mut prev_all_opaque = false;
            let mut py = y0;
            while py < y1 {
                let tf = (t0 + ((py as f32 + 0.5) * inv_sc - yl) * dtdy) * dt0.ft.scale_t;
                let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
                let t_idx = Self::wrap_coord_t(&dt0.ft, ti_raw - dt0.ft.ult);
                let row = (py as usize) * w_u;
                if prev_all_opaque && t_idx == prev_t_idx {
                    pixels.copy_within(prev_row_off + xs..prev_row_off + xe, row + xs);
                } else {
                    let px_row = &mut pixels[row + xs..row + xe];
                    prev_all_opaque = Self::tex_rect_copy_row(
                        tmem, tlut_tbl, dt0, t_idx, s_start_fp, s_step_fp, px_row,
                        bd.alpha_cmp, bd.bl_thresh, tlut,
                    );
                    prev_t_idx = t_idx;
                    prev_row_off = row;
                }
                py += 1;
            }
        } else if !flip && !cd.uses_t1 {
            let s_start_f = (s0 + ((x0 as f32 + 0.5) * inv_sc - xl) * eff_dsdx) * dt0.ft.scale_s;
            let s_step_fp = ((ds_px * dt0.ft.scale_s) * 65536.0) as i32;
            let s_start_fp = (s_start_f * 65536.0) as i32 - (dt0.ft.uls << 16);
            let mut prev_t_idx = usize::MAX;
            let mut prev_row_off = 0usize;
            let mut prev_all_opaque = false;
            let mut py = y0;
            while py < y1 {
                let tf = (t0 + ((py as f32 + 0.5) * inv_sc - yl) * dtdy) * dt0.ft.scale_t;
                let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
                let t_idx = Self::wrap_coord_t(&dt0.ft, ti_raw - dt0.ft.ult);
                let row = (py as usize) * w_u;
                if prev_all_opaque && t_idx == prev_t_idx {
                    pixels.copy_within(prev_row_off + xs..prev_row_off + xe, row + xs);
                } else {
                    let px_row = &mut pixels[row + xs..row + xe];
                    prev_all_opaque = Self::tex_rect_1cyc_row(
                        tmem, tlut_tbl, dt0, cd, &bd, t_idx, s_start_fp, s_step_fp, px_row, tlut,
                    );
                    prev_t_idx = t_idx;
                    prev_row_off = row;
                }
                py += 1;
            }
        } else {
            let mut py = y0;
            while py < y1 {
                let dy = (py as f32 + 0.5) * inv_sc - yl;
                let row = (py as usize) * w_u;
                let px_row = &mut pixels[row + xs..row + xe];
                let dx0 = (x0 as f32 + 0.5) * inv_sc - xl;
                let st_s = if flip { s0 + dy * eff_dsdx } else { s0 + dx0 * eff_dsdx };
                let st_t = if flip { t0 + dx0 * dtdy } else { t0 + dy * dtdy };
                Self::tex_rect_general_row(
                    tmem, tlut_tbl, dt0, dt1, cd, &bd, cyc, st_s, st_t, ds_px, dt_px, flip, px_row, tlut,
                );
                py += 1;
            }
        }
    }

    fn draw_tri_offscreen(
        &self,
        v0: &ScreenVert,
        v1: &ScreenVert,
        v2: &ScreenVert,
        cd: &CombDecoded,
        rdram: &mut [u8],
    ) {
        let x0 = v0.x; let y0 = v0.y;
        let x1 = v1.x; let y1 = v1.y;
        let x2 = v2.x; let y2 = v2.y;
        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if area.abs() < 1e-4 { return; }
        let min_x = (x0.min(x1).min(x2).floor() as i32).max(self.sc_x0.floor() as i32).max(0);
        let max_x = (x0.max(x1).max(x2).ceil() as i32).min(self.sc_x1.ceil() as i32).min(self.cimg_width as i32);
        let min_y = (y0.min(y1).min(y2).floor() as i32).max(self.sc_y0.floor() as i32).max(0);
        let max_y = (y0.max(y1).max(y2).ceil() as i32).min(self.sc_y1.ceil() as i32).min(240);
        if min_x >= max_x || min_y >= max_y { return; }
        let sign = if area > 0.0 { 1.0f32 } else { -1.0f32 };
        let e12_a = (y1 - y2) * sign; let e12_b = (x2 - x1) * sign;
        let e20_a = (y2 - y0) * sign; let e20_b = (x0 - x2) * sign;
        let e01_a = (y0 - y1) * sign; let e01_b = (x1 - x0) * sign;
        let col_px = Self::eval_combiner_u32(cd, 0xFFFF_FFFF, 0xFFFF_FFFF, [v0.r as i32, v0.g as i32, v0.b as i32, v0.a as i32]);
        let mut py = min_y;
        while py < max_y {
            let fy = py as f32 + 0.5;
            let fx0 = min_x as f32 + 0.5;
            let mut w0 = (fx0 - x1) * e12_a + (fy - y1) * e12_b;
            let mut w1 = (fx0 - x2) * e20_a + (fy - y2) * e20_b;
            let mut w2 = (fx0 - x0) * e01_a + (fy - y0) * e01_b;
            let mut px = min_x;
            while px < max_x {
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    self.write_offscreen_pixel(rdram, px, py, col_px);
                }
                w0 += e12_a; w1 += e20_a; w2 += e01_a;
                px += 1;
            }
            py += 1;
        }
    }

    // -----------------------------------------------------------------------
    // Specialized Zero-Bounds-Check Triangle Span Rasterizers
    // -----------------------------------------------------------------------

    fn tri_span_untex(
        cd: &CombDecoded,
        px_row: &mut [u32],
        z_row: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        rgba: [f32; 4],
        drgba: [f32; 4],
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
    ) {
        let span_len = px_row.len();
        if cd.fast_rgb <= RGB_ENV && cd.fast_rgb != RGB_SHADE {
            let packed = match cd.fast_rgb {
                RGB_ZERO => 0xFF00_0000u32,
                RGB_ONE => 0xFFFF_FFFFu32,
                RGB_PRIM => (cd.prim[0] as u32) | ((cd.prim[1] as u32) << 8) | ((cd.prim[2] as u32) << 16) | 0xFF00_0000,
                _ => (cd.env_c[0] as u32) | ((cd.env_c[1] as u32) << 8) | ((cd.env_c[2] as u32) << 16) | 0xFF00_0000,
            };
            if !z_cmp && !z_upd {
                px_row.fill(packed);
            } else if z_cmp && z_upd && z_bias_fp == 0 {
                for (px, zb) in px_row.iter_mut().zip(z_row.iter_mut()) {
                    let zi = z_fp_to_u16(z_fp);
                    if zi <= *zb { *zb = zi; *px = packed; }
                    z_fp = z_fp.wrapping_add(dz_fp);
                }
            } else {
                for (px, zb) in px_row.iter_mut().zip(z_row.iter_mut()) {
                    let zi = z_fp_to_u16(z_fp);
                    if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                        if z_upd { *zb = zi; }
                        *px = packed;
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                }
            }
            return;
        }

        let mut r_fp = (rgba[0] * 65536.0) as i32;
        let mut g_fp = (rgba[1] * 65536.0) as i32;
        let mut b_fp = (rgba[2] * 65536.0) as i32;
        let mut a_fp = (rgba[3] * 65536.0) as i32;
        let dr_fp = (drgba[0] * 65536.0) as i32;
        let dg_fp = (drgba[1] * 65536.0) as i32;
        let db_fp = (drgba[2] * 65536.0) as i32;
        let da_fp = (drgba[3] * 65536.0) as i32;

        if cd.fast_rgb == RGB_SHADE {
            if !z_cmp && !z_upd {
                let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(span_len as i32));
                let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(span_len as i32));
                let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(span_len as i32));
                if span_len >= 8 && r_fp >= 0 && g_fp >= 0 && b_fp >= 0
                    && r_end >= 0 && r_end < 0x00FF_FFFF
                    && g_end >= 0 && g_end < 0x00FF_FFFF
                    && b_end >= 0 && b_end < 0x00FF_FFFF
                {
                    let step_r8 = [(dr_fp.wrapping_mul(8)) as u32; 8];
                    let step_g8 = [(dg_fp.wrapping_mul(8)) as u32; 8];
                    let step_b8 = [(db_fp.wrapping_mul(8)) as u32; 8];
                    let mask_ff = [0xFFu32; 8];
                    let alpha_v = [0xFF00_0000u32; 8];
                    let mut vr = [0u32; 8];
                    let mut vg = [0u32; 8];
                    let mut vb = [0u32; 8];
                    let mut k = 0usize;
                    while k < 8 {
                        vr[k] = r_fp.wrapping_add(dr_fp.wrapping_mul(k as i32)) as u32;
                        vg[k] = g_fp.wrapping_add(dg_fp.wrapping_mul(k as i32)) as u32;
                        vb[k] = b_fp.wrapping_add(db_fp.wrapping_mul(k as i32)) as u32;
                        k += 1;
                    }
                    let mut chunks = px_row.chunks_exact_mut(8);
                    loop {
                        let d = match chunks.next() {
                            Some(v) => v,
                            None => break,
                        };
                        let rr = gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(vr, 16), mask_ff);
                        let gg = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(vg, 16), mask_ff), 8);
                        let bb = gamepkg::simd_u32x8_shl(gamepkg::simd_u32x8_and(gamepkg::simd_u32x8_shr(vb, 16), mask_ff), 16);
                        let out = gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(gamepkg::simd_u32x8_or(rr, gg), bb), alpha_v);
                        d[0] = out[0]; d[1] = out[1]; d[2] = out[2]; d[3] = out[3];
                        d[4] = out[4]; d[5] = out[5]; d[6] = out[6]; d[7] = out[7];
                        vr = gamepkg::simd_u32x8_add(vr, step_r8);
                        vg = gamepkg::simd_u32x8_add(vg, step_g8);
                        vb = gamepkg::simd_u32x8_add(vb, step_b8);
                        r_fp = r_fp.wrapping_add(dr_fp.wrapping_mul(8));
                        g_fp = g_fp.wrapping_add(dg_fp.wrapping_mul(8));
                        b_fp = b_fp.wrapping_add(db_fp.wrapping_mul(8));
                    }
                    for px in chunks.into_remainder().iter_mut() {
                        *px = clamp_u8_i32(r_fp >> 16)
                            | (clamp_u8_i32(g_fp >> 16) << 8)
                            | (clamp_u8_i32(b_fp >> 16) << 16)
                            | 0xFF00_0000;
                        r_fp = r_fp.wrapping_add(dr_fp);
                        g_fp = g_fp.wrapping_add(dg_fp);
                        b_fp = b_fp.wrapping_add(db_fp);
                    }
                    return;
                }
                for px in px_row.iter_mut() {
                    *px = clamp_u8_i32(r_fp >> 16)
                        | (clamp_u8_i32(g_fp >> 16) << 8)
                        | (clamp_u8_i32(b_fp >> 16) << 16)
                        | 0xFF00_0000;
                    r_fp = r_fp.wrapping_add(dr_fp);
                    g_fp = g_fp.wrapping_add(dg_fp);
                    b_fp = b_fp.wrapping_add(db_fp);
                }
            } else {
                for (px, zb) in px_row.iter_mut().zip(z_row.iter_mut()) {
                    let zi = z_fp_to_u16(z_fp);
                    if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                        if z_upd { *zb = zi; }
                        *px = clamp_u8_i32(r_fp >> 16)
                            | (clamp_u8_i32(g_fp >> 16) << 8)
                            | (clamp_u8_i32(b_fp >> 16) << 16)
                            | 0xFF00_0000;
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                    r_fp = r_fp.wrapping_add(dr_fp);
                    g_fp = g_fp.wrapping_add(dg_fp);
                    b_fp = b_fp.wrapping_add(db_fp);
                }
            }
        } else {
            for (px, zb) in px_row.iter_mut().zip(z_row.iter_mut()) {
                let zi = z_fp_to_u16(z_fp);
                if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                    let sh = [
                        clamp_u8_i32(r_fp >> 16) as i32,
                        clamp_u8_i32(g_fp >> 16) as i32,
                        clamp_u8_i32(b_fp >> 16) as i32,
                        clamp_u8_i32(a_fp >> 16) as i32,
                    ];
                    let col = Self::eval_combiner_u32(cd, 0xFFFF_FFFF, 0xFFFF_FFFF, sh);
                    if z_upd { *zb = zi; }
                    *px = col | 0xFF00_0000;
                }
                z_fp = z_fp.wrapping_add(dz_fp);
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                a_fp = a_fp.wrapping_add(da_fp);
            }
        }
    }

    fn tri_chunk_tex0_mul_z8(
        tex: &[u32; 4096],
        sh_shift: u32,
        s_mask: usize,
        t_mask: usize,
        px_c: &mut [u32],
        z_c: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        mut s_fp: i32,
        mut t_fp: i32,
        ds_fp: i32,
        dt_fp: i32,
        mut r_fp: i32,
        mut g_fp: i32,
        mut b_fp: i32,
        dr_fp: i32,
        dg_fp: i32,
        db_fp: i32,
    ) {
        let flat_shade = dr_fp == 0 && dg_fp == 0 && db_fp == 0;
        let flat_r = (r_fp >> 16) as u32;
        let flat_g = (g_fp >> 16) as u32;
        let flat_b = (b_fp >> 16) as u32;
        if flat_shade && flat_r == 255 && flat_g == 255 && flat_b == 255 {
            for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                let zi = (z_fp >> 14) as u16;
                if zi <= *zb {
                    *zb = zi;
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    *px = tex[idx & 4095] | 0xFF00_0000;
                }
                z_fp = z_fp.wrapping_add(dz_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
            return;
        }
        if flat_shade {
            if flat_r == flat_g && flat_g == flat_b {
                for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                    let zi = (z_fp >> 14) as u16;
                    if zi <= *zb {
                        *zb = zi;
                        let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                        *px = mul_gray_u32(tex[idx & 4095], flat_r);
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
                return;
            }
            for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                let zi = (z_fp >> 14) as u16;
                if zi <= *zb {
                    *zb = zi;
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    *px = mul_rgb_u32(tex[idx & 4095], flat_r, flat_g, flat_b);
                }
                z_fp = z_fp.wrapping_add(dz_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
            return;
        }
        for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
            let zi = (z_fp >> 14) as u16;
            if zi <= *zb {
                *zb = zi;
                let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                *px = mul_rgb_u32(tex[idx & 4095], (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
            }
            z_fp = z_fp.wrapping_add(dz_fp);
            r_fp = r_fp.wrapping_add(dr_fp);
            g_fp = g_fp.wrapping_add(dg_fp);
            b_fp = b_fp.wrapping_add(db_fp);
            s_fp = s_fp.wrapping_add(ds_fp);
            t_fp = t_fp.wrapping_add(dt_fp);
        }
    }

    // Zero-bounds-check opaque textured inner chunk (`fast_tex[.. & 4095]` + zip iterators + pre-checked Z/RGB!)
    fn tri_chunk_tex0_opaque_fast(
        tex: &[u32; 4096],
        sh_shift: u32,
        s_mask: usize,
        t_mask: usize,
        is_mul_shade: bool,
        px_c: &mut [u32],
        z_c: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        mut s_fp: i32,
        mut t_fp: i32,
        ds_fp: i32,
        dt_fp: i32,
        mut r_fp: i32,
        mut g_fp: i32,
        mut b_fp: i32,
        dr_fp: i32,
        dg_fp: i32,
        db_fp: i32,
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
    ) {
        let len_i = px_c.len() as i32;
        let z_end = z_fp.wrapping_add(dz_fp.wrapping_mul(len_i));
        let z_safe = z_fp >= 0 && z_end >= 0 && z_fp <= Z_MAX_SAFE_FP && z_end <= Z_MAX_SAFE_FP;

        if !is_mul_shade {
            if z_cmp && z_upd && z_bias_fp == 0 && z_safe {
                for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                    let zi = (z_fp >> 14) as u16;
                    if zi <= *zb {
                        *zb = zi;
                        let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                        *px = tex[idx & 4095] | 0xFF00_0000;
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
            } else if !z_cmp && !z_upd {
                for px in px_c.iter_mut() {
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    *px = tex[idx & 4095] | 0xFF00_0000;
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
            } else {
                for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                    let zi = z_fp_to_u16(z_fp);
                    if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                        if z_upd { *zb = zi; }
                        let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                        *px = tex[idx & 4095] | 0xFF00_0000;
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
            }
            return;
        }

        let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(len_i));
        let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(len_i));
        let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(len_i));
        let rgb_safe = r_fp >= 0 && g_fp >= 0 && b_fp >= 0
            && r_end >= 0 && r_end < 0x00FF_FFFF
            && g_end >= 0 && g_end < 0x00FF_FFFF
            && b_end >= 0 && b_end < 0x00FF_FFFF;

        if z_cmp && z_upd && z_bias_fp == 0 && z_safe && rgb_safe {
            Self::tri_chunk_tex0_mul_z8(
                tex, sh_shift, s_mask, t_mask, px_c, z_c,
                z_fp, dz_fp, s_fp, t_fp, ds_fp, dt_fp,
                r_fp, g_fp, b_fp, dr_fp, dg_fp, db_fp,
            );
        } else if !z_cmp && !z_upd && rgb_safe {
            for px in px_c.iter_mut() {
                let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                let tx = tex[idx & 4095];
                *px = mul_rgb_u32(tx, (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
        } else {
            for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                let zi = z_fp_to_u16(z_fp);
                if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                    if z_upd { *zb = zi; }
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    let tx = tex[idx & 4095];
                    *px = mul_rgb_u32(tx, clamp_u8_i32(r_fp >> 16), clamp_u8_i32(g_fp >> 16), clamp_u8_i32(b_fp >> 16));
                }
                z_fp = z_fp.wrapping_add(dz_fp);
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
        }
    }

    // Fast alpha-blended 1-texture inner chunk with early-out on transparent texels (`t0_a == 0`)!
    fn tri_chunk_tex0_blend(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        cd: &CombDecoded,
        bd: &BlendDecoded,
        px_c: &mut [u32],
        z_c: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        mut s_fp: i32,
        mut t_fp: i32,
        ds_fp: i32,
        dt_fp: i32,
        mut r_fp: i32,
        mut g_fp: i32,
        mut b_fp: i32,
        mut a_fp: i32,
        dr_fp: i32,
        dg_fp: i32,
        db_fp: i32,
        da_fp: i32,
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
        tlut: bool,
    ) {
        let fast_sw = dt0.use_fast && dt0.simple_wrap;
        let direct_uv = dt0.can_direct_s && dt0.can_direct_t
            && range_in_bounds(s_fp, ds_fp, px_c.len(), dt0.direct_s_max)
            && range_in_bounds(t_fp, dt_fp, px_c.len(), dt0.direct_t_max);
        let fast_clamp = dt0.use_fast && dt0.ft.cs && dt0.ft.ct && !dt0.ft.ms && !dt0.ft.mt
            && dt0.ft.mask_s_m == 0 && dt0.ft.mask_t_m == 0;
        let tex = &*dt0.fast_tex;
        let sh_shift = dt0.stride_shift;
        let s_mask = dt0.s_mask;
        let t_mask = dt0.t_mask;
        let max_s = dt0.ft.max_s;
        let max_t = dt0.ft.max_t;
        let skip_zero_t0a = cd.zero_t0a_means_zero_a;
        let alpha_cmp = bd.alpha_cmp;
        let bl_thresh = bd.bl_thresh;
        let len_i = px_c.len() as i32;
        let z_end = z_fp.wrapping_add(dz_fp.wrapping_mul(len_i));
        let z_safe = z_fp >= 0 && z_end >= 0 && z_fp <= Z_MAX_SAFE_FP && z_end <= Z_MAX_SAFE_FP;
        let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(len_i));
        let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(len_i));
        let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(len_i));
        let a_end = a_fp.wrapping_add(da_fp.wrapping_mul(len_i));
        let rgb_safe = r_fp >= 0 && g_fp >= 0 && b_fp >= 0
            && r_end >= 0 && r_end < 0x00FF_FFFF
            && g_end >= 0 && g_end < 0x00FF_FFFF
            && b_end >= 0 && b_end < 0x00FF_FFFF;
        let a_safe = a_fp >= 0 && a_end >= 0 && a_fp < 0x00FF_FFFF && a_end < 0x00FF_FFFF;

        let is_mul_sh = cd.fast_rgb == RGB_TEX0_MUL_SHADE || cd.fast_rgb == RGB_TRILERP_MUL_SHADE;
        let is_a_sh = cd.fast_a == A_TEX0_MUL_SHADE || cd.fast_a == A_TEX0;
        let min_a = if alpha_cmp { bl_thresh } else { 1 };

        // Ultra-fast 2D/UI/overlay alpha-blended path (`!z_cmp && !z_upd`, e.g. G_RM_XLU_SURF):
        // covers 100% of Name Entry & Blast Corps HUD/logo/emblem triangles!
        if !z_cmp && !z_upd && is_mul_sh && is_a_sh && rgb_safe && a_safe && (direct_uv || fast_sw || fast_clamp) {
            let flat_rgba = dr_fp == 0 && dg_fp == 0 && db_fp == 0 && da_fp == 0;
            let flat_r = (r_fp >> 16) as u32;
            let flat_g = (g_fp >> 16) as u32;
            let flat_b = (b_fp >> 16) as u32;
            let flat_a = if cd.fast_a == A_TEX0 { 255u32 } else { (a_fp >> 16) as u32 };
            let full_bright_a255 = flat_rgba && flat_r == 255 && flat_g == 255 && flat_b == 255 && flat_a == 255;

            if full_bright_a255 && direct_uv {
                for px in px_c.iter_mut() {
                    let idx = (((t_fp >> 16) as usize) << sh_shift) | ((s_fp >> 16) as usize);
                    let tx = tex[idx & 4095];
                    let ca = (tx >> 24) as u8;
                    if ca == 255 {
                        *px = tx;
                    } else if ca >= min_a && ca != 0 {
                        *px = blend_src_over_u32(*px, tx);
                    }
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
                return;
            }
            if full_bright_a255 && fast_sw {
                for px in px_c.iter_mut() {
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    let tx = tex[idx & 4095];
                    let ca = (tx >> 24) as u8;
                    if ca == 255 {
                        *px = tx;
                    } else if ca >= min_a && ca != 0 {
                        *px = blend_src_over_u32(*px, tx);
                    }
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
                return;
            }
            if flat_rgba && flat_r == 255 && flat_g == 255 && flat_b == 255 && direct_uv {
                for px in px_c.iter_mut() {
                    let idx = (((t_fp >> 16) as usize) << sh_shift) | ((s_fp >> 16) as usize);
                    let tx = tex[idx & 4095];
                    let t0a = (tx >> 24) & 0xFF;
                    if t0a != 0 {
                        let ca = (t0a * flat_a + 128) >> 8;
                        if (ca as u8) >= min_a && ca != 0 {
                            *px = if ca == 255 { tx | 0xFF00_0000 } else { blend_src_over_u32(*px, (tx & 0x00FF_FFFF) | (ca << 24)) };
                        }
                    }
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
                return;
            }
            let mul_a = cd.fast_a == A_TEX0_MUL_SHADE;
            if direct_uv {
                for px in px_c.iter_mut() {
                    let idx = (((t_fp >> 16) as usize) << sh_shift) | ((s_fp >> 16) as usize);
                    let tx = tex[idx & 4095];
                    let t0a = (tx >> 24) & 0xFF;
                    if t0a != 0 {
                        let ca = if mul_a { (t0a * ((a_fp >> 16) as u32) + 128) >> 8 } else { t0a };
                        if (ca as u8) >= min_a && ca != 0 {
                            let rgb = mul_rgb_u32(tx, (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
                            *px = if ca == 255 { rgb } else { blend_src_over_u32(*px, (rgb & 0x00FF_FFFF) | (ca << 24)) };
                        }
                    }
                    r_fp = r_fp.wrapping_add(dr_fp);
                    g_fp = g_fp.wrapping_add(dg_fp);
                    b_fp = b_fp.wrapping_add(db_fp);
                    a_fp = a_fp.wrapping_add(da_fp);
                    s_fp = s_fp.wrapping_add(ds_fp);
                    t_fp = t_fp.wrapping_add(dt_fp);
                }
                return;
            }
            for px in px_c.iter_mut() {
                let idx = if fast_sw {
                    ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask)
                } else {
                    (((t_fp >> 16).max(0).min(max_t) as usize) << sh_shift) | ((s_fp >> 16).max(0).min(max_s) as usize)
                };
                let tx = tex[idx & 4095];
                let t0a = (tx >> 24) & 0xFF;
                if t0a != 0 {
                    let ca = if mul_a { (t0a * ((a_fp >> 16) as u32) + 128) >> 8 } else { t0a };
                    if (ca as u8) >= min_a && ca != 0 {
                        let rgb = mul_rgb_u32(tx, (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
                        *px = if ca == 255 { rgb } else { blend_src_over_u32(*px, (rgb & 0x00FF_FFFF) | (ca << 24)) };
                    }
                }
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                a_fp = a_fp.wrapping_add(da_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
            return;
        }

        if (fast_sw || direct_uv) && z_cmp && z_bias_fp == 0 && z_safe && rgb_safe && a_safe && is_mul_sh && is_a_sh {
            let mul_a = cd.fast_a == A_TEX0_MUL_SHADE;
            for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                let zi = (z_fp >> 14) as u16;
                if zi <= *zb {
                    let idx = if direct_uv {
                        (((t_fp >> 16) as usize) << sh_shift) | ((s_fp >> 16) as usize)
                    } else {
                        ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask)
                    };
                    let t0_px = tex[idx & 4095];
                    let t0a = (t0_px >> 24) & 0xFF;
                    if t0a != 0 {
                        let ca = if mul_a { (t0a * ((a_fp >> 16) as u32) + 128) >> 8 } else { t0a };
                        if (ca as u8) >= min_a && ca != 0 {
                            if z_upd { *zb = zi; }
                            let rgb = mul_rgb_u32(t0_px, (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
                            *px = if ca == 255 {
                                rgb
                            } else {
                                blend_src_over_u32(*px, (rgb & 0x00FF_FFFF) | (ca << 24))
                            };
                        }
                    }
                }
                z_fp = z_fp.wrapping_add(dz_fp);
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                a_fp = a_fp.wrapping_add(da_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
            }
            return;
        }

        for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
            let zi = z_fp_to_u16(z_fp);
            if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                let t0_px = if fast_sw {
                    let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                    tex[idx & 4095]
                } else {
                    Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s_fp, t_fp, tlut)
                };
                if !skip_zero_t0a || (t0_px >> 24) != 0 {
                    let sh = [
                        clamp_u8_i32(r_fp >> 16) as i32,
                        clamp_u8_i32(g_fp >> 16) as i32,
                        clamp_u8_i32(b_fp >> 16) as i32,
                        clamp_u8_i32(a_fp >> 16) as i32,
                    ];
                    let col_px = Self::eval_combiner_u32(cd, t0_px, t0_px, sh);
                    let ca = (col_px >> 24) as u8;
                    if ca != 0 && (!alpha_cmp || ca >= bl_thresh) {
                        if z_upd { *zb = zi; }
                        *px = if ca == 255 { col_px | 0xFF00_0000 } else { blend_src_over_u32(*px, col_px) };
                    }
                }
            }
            z_fp = z_fp.wrapping_add(dz_fp);
            r_fp = r_fp.wrapping_add(dr_fp);
            g_fp = g_fp.wrapping_add(dg_fp);
            b_fp = b_fp.wrapping_add(db_fp);
            a_fp = a_fp.wrapping_add(da_fp);
            s_fp = s_fp.wrapping_add(ds_fp);
            t_fp = t_fp.wrapping_add(dt_fp);
        }
    }

    // Fast 1-texture span with 32-pixel affine perspective subdivision!
    fn tri_span_tex0_fast(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        cd: &CombDecoded,
        bd: &BlendDecoded,
        px_row: &mut [u32],
        z_row: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        rgba: [f32; 4],
        drgba: [f32; 4],
        mut sw: f32,
        mut tw: f32,
        mut iw: f32,
        dsw_dx: f32,
        dtw_dx: f32,
        diw_dx: f32,
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
        tlut: bool,
    ) {
        let span_len = px_row.len();
        let mut r_fp = (rgba[0] * 65536.0) as i32;
        let mut g_fp = (rgba[1] * 65536.0) as i32;
        let mut b_fp = (rgba[2] * 65536.0) as i32;
        let mut a_fp = (rgba[3] * 65536.0) as i32;
        let dr_fp = (drgba[0] * 65536.0) as i32;
        let dg_fp = (drgba[1] * 65536.0) as i32;
        let db_fp = (drgba[2] * 65536.0) as i32;
        let da_fp = (drgba[3] * 65536.0) as i32;

        let w0_rec = if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
        let mut s_cur = sw * w0_rec * dt0.ft.scale_s;
        let mut t_cur = tw * w0_rec * dt0.ft.scale_t;
        let uls_fp = dt0.ft.uls << 16;
        let ult_fp = dt0.ft.ult << 16;

        let ultra_opaque = dt0.use_fast && dt0.simple_wrap && bd.simple_opaque && !bd.alpha_cmp && !bd.cvg_alpha
            && (cd.fast_rgb == RGB_TEX0 || cd.fast_rgb == RGB_TEX0_MUL_SHADE
                || cd.fast_rgb == RGB_TRILERP || cd.fast_rgb == RGB_TRILERP_MUL_SHADE);
        let fast_cutout = dt0.use_fast && dt0.simple_wrap && bd.simple_opaque && (bd.cvg_alpha || bd.alpha_cmp)
            && (cd.fast_rgb == RGB_TEX0_MUL_SHADE || cd.fast_rgb == RGB_TRILERP_MUL_SHADE)
            && (cd.fast_a == A_TEX0 || cd.fast_a == A_TEX0_MUL_SHADE);
        let skip_zero_t0a = cd.zero_t0a_means_zero_a && (bd.cvg_alpha || (bd.alpha_cmp && bd.bl_thresh > 0));
        let is_affine = diw_dx.abs() < 1e-8;

        let mut i = 0usize;
        while i < span_len {
            let chunk = if is_affine { span_len - i } else { (span_len - i).min(32) };
            let cf = chunk as f32;
            let ci = chunk as i32;
            sw += dsw_dx * cf;
            tw += dtw_dx * cf;
            iw += diw_dx * cf;
            let w_end = if is_affine { w0_rec } else if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
            let s_next = sw * w_end * dt0.ft.scale_s;
            let t_next = tw * w_end * dt0.ft.scale_t;
            let inv_c = if chunk <= 32 { INV_CHUNK_65536[chunk] } else { 65536.0 / cf };
            let mut s_fp = (s_cur * 65536.0) as i32 - uls_fp;
            let mut t_fp = (t_cur * 65536.0) as i32 - ult_fp;
            let ds_fp = ((s_next - s_cur) * inv_c) as i32;
            let dt_fp = ((t_next - t_cur) * inv_c) as i32;
            let end_i = i + chunk;
            let px_c = &mut px_row[i..end_i];
            let z_c = &mut z_row[i..end_i];

            if ultra_opaque {
                let is_mul_sh = cd.fast_rgb == RGB_TEX0_MUL_SHADE || cd.fast_rgb == RGB_TRILERP_MUL_SHADE;
                Self::tri_chunk_tex0_opaque_fast(
                    &dt0.fast_tex, dt0.stride_shift, dt0.s_mask, dt0.t_mask, is_mul_sh,
                    px_c, z_c, z_fp, dz_fp, s_fp, t_fp, ds_fp, dt_fp,
                    r_fp, g_fp, b_fp, dr_fp, dg_fp, db_fp,
                    z_cmp, z_upd, z_bias_fp,
                );
            } else if bd.std_alpha_blend {
                Self::tri_chunk_tex0_blend(
                    tmem, tlut_tbl, dt0, cd, bd, px_c, z_c,
                    z_fp, dz_fp, s_fp, t_fp, ds_fp, dt_fp,
                    r_fp, g_fp, b_fp, a_fp, dr_fp, dg_fp, db_fp, da_fp,
                    z_cmp, z_upd, z_bias_fp, tlut,
                );
            } else if fast_cutout && z_cmp && z_upd && z_bias_fp == 0 {
                let z_end = z_fp.wrapping_add(dz_fp.wrapping_mul(ci));
                let z_safe = z_fp >= 0 && z_end >= 0 && z_fp <= Z_MAX_SAFE_FP && z_end <= Z_MAX_SAFE_FP;
                let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(ci));
                let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(ci));
                let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(ci));
                let a_end = a_fp.wrapping_add(da_fp.wrapping_mul(ci));
                let rgb_safe = r_fp >= 0 && g_fp >= 0 && b_fp >= 0 && a_fp >= 0
                    && r_end >= 0 && r_end < 0x00FF_FFFF
                    && g_end >= 0 && g_end < 0x00FF_FFFF
                    && b_end >= 0 && b_end < 0x00FF_FFFF
                    && a_end >= 0 && a_end < 0x00FF_FFFF;
                let tex = &*dt0.fast_tex;
                let sh_shift = dt0.stride_shift;
                let s_mask = dt0.s_mask;
                let t_mask = dt0.t_mask;
                let min_a = if bd.alpha_cmp { bd.bl_thresh } else { 1 };
                let mul_a = cd.fast_a == A_TEX0_MUL_SHADE;
                let mut z = z_fp; let mut r = r_fp; let mut g = g_fp; let mut b = b_fp; let mut a = a_fp;
                if z_safe && rgb_safe {
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = (z >> 14) as u16;
                        if zi <= *zb {
                            let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                            let tx = tex[idx & 4095];
                            let t0a = (tx >> 24) & 0xFF;
                            if t0a != 0 {
                                let ca = if mul_a { (t0a * ((a >> 16) as u32) + 128) >> 8 } else { t0a };
                                if (ca as u8) >= min_a && (!bd.cvg_alpha || ca != 0) {
                                    *zb = zi;
                                    *px = mul_rgb_u32(tx, (r >> 16) as u32, (g >> 16) as u32, (b >> 16) as u32);
                                }
                            }
                        }
                        z = z.wrapping_add(dz_fp); r = r.wrapping_add(dr_fp); g = g.wrapping_add(dg_fp);
                        b = b.wrapping_add(db_fp); a = a.wrapping_add(da_fp);
                        s_fp = s_fp.wrapping_add(ds_fp); t_fp = t_fp.wrapping_add(dt_fp);
                    }
                } else {
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = z_fp_to_u16(z);
                        if zi <= *zb {
                            let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                            let tx = tex[idx & 4095];
                            let t0a = (tx >> 24) & 0xFF;
                            if t0a != 0 {
                                let ca = if mul_a { (t0a * clamp_u8_i32(a >> 16) + 128) >> 8 } else { t0a };
                                if (ca as u8) >= min_a && (!bd.cvg_alpha || ca != 0) {
                                    *zb = zi;
                                    *px = mul_rgb_u32(tx, clamp_u8_i32(r >> 16), clamp_u8_i32(g >> 16), clamp_u8_i32(b >> 16));
                                }
                            }
                        }
                        z = z.wrapping_add(dz_fp); r = r.wrapping_add(dr_fp); g = g.wrapping_add(dg_fp);
                        b = b.wrapping_add(db_fp); a = a.wrapping_add(da_fp);
                        s_fp = s_fp.wrapping_add(ds_fp); t_fp = t_fp.wrapping_add(dt_fp);
                    }
                }
            } else if bd.fog_opaque {
                let mut z = z_fp; let mut r = r_fp; let mut g = g_fp; let mut b = b_fp; let mut a = a_fp;
                let z_end = z_fp.wrapping_add(dz_fp.wrapping_mul(ci));
                let z_safe = z_fp >= 0 && z_end >= 0 && z_fp <= Z_MAX_SAFE_FP && z_end <= Z_MAX_SAFE_FP;
                let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(ci));
                let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(ci));
                let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(ci));
                let rgb_safe = r_fp >= 0 && g_fp >= 0 && b_fp >= 0
                    && r_end >= 0 && r_end < 0x00FF_FFFF
                    && g_end >= 0 && g_end < 0x00FF_FFFF
                    && b_end >= 0 && b_end < 0x00FF_FFFF;
                if dt0.use_fast && dt0.simple_wrap && !bd.alpha_cmp && !bd.cvg_alpha
                    && z_cmp && z_upd && z_bias_fp == 0 && z_safe && rgb_safe
                    && (cd.fast_rgb == RGB_TEX0_MUL_SHADE || cd.fast_rgb == RGB_TRILERP_MUL_SHADE)
                {
                    let tex = &*dt0.fast_tex;
                    let sh_shift = dt0.stride_shift;
                    let s_mask = dt0.s_mask;
                    let t_mask = dt0.t_mask;
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = (z >> 14) as u16;
                        if zi <= *zb {
                            *zb = zi;
                            let idx = ((((t_fp >> 16) as usize) & t_mask) << sh_shift) | (((s_fp >> 16) as usize) & s_mask);
                            let col_px = mul_rgb_u32(tex[idx & 4095], (r >> 16) as u32, (g >> 16) as u32, (b >> 16) as u32);
                            let fa = if bd.fog_use_shade_a { clamp_u8_i32(a >> 16) } else { bd.fog_c[3] as u32 };
                            *px = blend_fog_u32(col_px, bd.fog_c, fa, bd.fog_p0_is_fog);
                        }
                        z = z.wrapping_add(dz_fp); r = r.wrapping_add(dr_fp); g = g.wrapping_add(dg_fp);
                        b = b.wrapping_add(db_fp); a = a.wrapping_add(da_fp);
                        s_fp = s_fp.wrapping_add(ds_fp); t_fp = t_fp.wrapping_add(dt_fp);
                    }
                } else {
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = z_fp_to_u16(z);
                        if !z_cmp || z_fp_to_u16(z.wrapping_sub(z_bias_fp)) <= *zb {
                            let t0_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s_fp, t_fp, tlut);
                            if !skip_zero_t0a || (t0_px >> 24) != 0 {
                                let sh = [
                                    clamp_u8_i32(r >> 16) as i32, clamp_u8_i32(g >> 16) as i32,
                                    clamp_u8_i32(b >> 16) as i32, clamp_u8_i32(a >> 16) as i32,
                                ];
                                let col_px = Self::eval_combiner_u32(cd, t0_px, t0_px, sh);
                                let ca = (col_px >> 24) as u8;
                                if (!bd.alpha_cmp || ca >= bd.bl_thresh) && (!bd.cvg_alpha || ca != 0) {
                                    if z_upd { *zb = zi; }
                                    let fa = if bd.fog_use_shade_a { sh[3] as u32 } else { bd.fog_c[3] as u32 };
                                    *px = blend_fog_u32(col_px, bd.fog_c, fa, bd.fog_p0_is_fog);
                                }
                            }
                        }
                        z = z.wrapping_add(dz_fp); r = r.wrapping_add(dr_fp); g = g.wrapping_add(dg_fp);
                        b = b.wrapping_add(db_fp); a = a.wrapping_add(da_fp);
                        s_fp = s_fp.wrapping_add(ds_fp); t_fp = t_fp.wrapping_add(dt_fp);
                    }
                }
            } else {
                let mut z = z_fp; let mut r = r_fp; let mut g = g_fp; let mut b = b_fp; let mut a = a_fp;
                for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                    let zi = z_fp_to_u16(z);
                    if !z_cmp || z_fp_to_u16(z.wrapping_sub(z_bias_fp)) <= *zb {
                        let t0_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s_fp, t_fp, tlut);
                        if !skip_zero_t0a || (t0_px >> 24) != 0 {
                            let sh = [
                                clamp_u8_i32(r >> 16) as i32, clamp_u8_i32(g >> 16) as i32,
                                clamp_u8_i32(b >> 16) as i32, clamp_u8_i32(a >> 16) as i32,
                            ];
                            let col_px = Self::eval_combiner_u32(cd, t0_px, t0_px, sh);
                            if bd.simple_opaque {
                                let ca = (col_px >> 24) as u8;
                                if (!bd.alpha_cmp || ca >= bd.bl_thresh) && (!bd.cvg_alpha || ca != 0) {
                                    if z_upd { *zb = zi; }
                                    *px = col_px | 0xFF00_0000;
                                }
                            } else if let Some(out) = Self::blend_pixel_decoded(bd, *px, col_px, sh[3] as u8) {
                                if z_upd { *zb = zi; }
                                *px = out;
                            }
                        }
                    }
                    z = z.wrapping_add(dz_fp); r = r.wrapping_add(dr_fp); g = g.wrapping_add(dg_fp);
                    b = b.wrapping_add(db_fp); a = a.wrapping_add(da_fp);
                    s_fp = s_fp.wrapping_add(ds_fp); t_fp = t_fp.wrapping_add(dt_fp);
                }
            }
            z_fp = z_fp.wrapping_add(dz_fp.wrapping_mul(ci));
            r_fp = r_fp.wrapping_add(dr_fp.wrapping_mul(ci));
            g_fp = g_fp.wrapping_add(dg_fp.wrapping_mul(ci));
            b_fp = b_fp.wrapping_add(db_fp.wrapping_mul(ci));
            a_fp = a_fp.wrapping_add(da_fp.wrapping_mul(ci));
            s_cur = s_next;
            t_cur = t_next;
            i = end_i;
        }
    }

    // Fast 2-texture span (trilinear mipmapping + T1A multi-texturing) with 32px chunks & zip iterators!
    fn tri_span_dual_tex_fast(
        tmem: &[u8; 4096],
        tlut_tbl: &[u32; 256],
        dt0: &DecodedTile,
        dt1: &DecodedTile,
        cd: &CombDecoded,
        bd: &BlendDecoded,
        px_row: &mut [u32],
        z_row: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        rgba: [f32; 4],
        drgba: [f32; 4],
        mut sw: f32,
        mut tw: f32,
        mut iw: f32,
        dsw_dx: f32,
        dtw_dx: f32,
        diw_dx: f32,
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
        tlut: bool,
    ) {
        let span_len = px_row.len();
        let mut r_fp = (rgba[0] * 65536.0) as i32;
        let mut g_fp = (rgba[1] * 65536.0) as i32;
        let mut b_fp = (rgba[2] * 65536.0) as i32;
        let mut a_fp = (rgba[3] * 65536.0) as i32;
        let dr_fp = (drgba[0] * 65536.0) as i32;
        let dg_fp = (drgba[1] * 65536.0) as i32;
        let db_fp = (drgba[2] * 65536.0) as i32;
        let da_fp = (drgba[3] * 65536.0) as i32;

        let w0_rec = if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
        let mut s_cur = sw * w0_rec;
        let mut t_cur = tw * w0_rec;
        let uls0_fp = dt0.ft.uls << 16;
        let ult0_fp = dt0.ft.ult << 16;
        let uls1_fp = dt1.ft.uls << 16;
        let ult1_fp = dt1.ft.ult << 16;
        let frac = cd.prim_lod as u32;
        let fast_tri_opaque = bd.simple_opaque && !bd.alpha_cmp && !bd.cvg_alpha
            && cd.fast_rgb == RGB_TRILERP_MUL_SHADE;
        let fast_t1a_opaque = bd.simple_opaque && !bd.alpha_cmp && !bd.cvg_alpha
            && cd.fast_rgb == RGB_LERP_T1_T0_T1A;
        let is_affine = diw_dx.abs() < 1e-8;

        let mut i = 0usize;
        while i < span_len {
            let chunk = if is_affine { span_len - i } else { (span_len - i).min(32) };
            let cf = chunk as f32;
            sw += dsw_dx * cf;
            tw += dtw_dx * cf;
            iw += diw_dx * cf;
            let w_end = if is_affine { w0_rec } else if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
            let s_next = sw * w_end;
            let t_next = tw * w_end;
            let inv_c = if chunk <= 32 { INV_CHUNK_65536[chunk] } else { 65536.0 / cf };

            let mut s0_fp = (s_cur * dt0.ft.scale_s * 65536.0) as i32 - uls0_fp;
            let mut t0_fp = (t_cur * dt0.ft.scale_t * 65536.0) as i32 - ult0_fp;
            let ds0_fp = ((s_next - s_cur) * dt0.ft.scale_s * inv_c) as i32;
            let dt0_fp = ((t_next - t_cur) * dt0.ft.scale_t * inv_c) as i32;

            let mut s1_fp = (s_cur * dt1.ft.scale_s * 65536.0) as i32 - uls1_fp;
            let mut t1_fp = (t_cur * dt1.ft.scale_t * 65536.0) as i32 - ult1_fp;
            let ds1_fp = ((s_next - s_cur) * dt1.ft.scale_s * inv_c) as i32;
            let dt1_fp = ((t_next - t_cur) * dt1.ft.scale_t * inv_c) as i32;
            let end_i = i + chunk;
            let px_c = &mut px_row[i..end_i];
            let z_c = &mut z_row[i..end_i];

            if fast_t1a_opaque && !z_cmp && !z_upd && dt0.use_fast && dt1.use_fast {
                let d0 = dt0.can_direct_s && dt0.can_direct_t
                    && range_in_bounds(s0_fp, ds0_fp, chunk, dt0.direct_s_max)
                    && range_in_bounds(t0_fp, dt0_fp, chunk, dt0.direct_t_max);
                let sw0 = dt0.simple_wrap;
                let d1 = dt1.can_direct_s && dt1.can_direct_t
                    && range_in_bounds(s1_fp, ds1_fp, chunk, dt1.direct_s_max)
                    && range_in_bounds(t1_fp, dt1_fp, chunk, dt1.direct_t_max);
                let sw1 = dt1.simple_wrap;
                let tex0 = &*dt0.fast_tex;
                let tex1 = &*dt1.fast_tex;
                let sh0 = dt0.stride_shift; let sm0 = dt0.s_mask; let tm0 = dt0.t_mask;
                let sh1 = dt1.stride_shift; let sm1 = dt1.s_mask; let tm1 = dt1.t_mask;
                if d0 && sw1 {
                    for px in px_c.iter_mut() {
                        let i1 = ((((t1_fp >> 16) as usize) & tm1) << sh1) | (((s1_fp >> 16) as usize) & sm1);
                        let t1_px = tex1[i1 & 4095];
                        let a1 = (t1_px >> 24) & 0xFF;
                        if a1 == 255 {
                            *px = t1_px | 0xFF00_0000;
                        } else {
                            let i0 = (((t0_fp >> 16) as usize) << sh0) | ((s0_fp >> 16) as usize);
                            let t0_px = tex0[i0 & 4095];
                            *px = if a1 == 0 { t0_px | 0xFF00_0000 } else { lerp_u32_rgba(t0_px, t1_px, a1) | 0xFF00_0000 };
                        }
                        s0_fp = s0_fp.wrapping_add(ds0_fp); t0_fp = t0_fp.wrapping_add(dt0_fp);
                        s1_fp = s1_fp.wrapping_add(ds1_fp); t1_fp = t1_fp.wrapping_add(dt1_fp);
                    }
                } else {
                    for px in px_c.iter_mut() {
                        let t1_px = if d1 {
                            tex1[((((t1_fp >> 16) as usize) << sh1) | ((s1_fp >> 16) as usize)) & 4095]
                        } else if sw1 {
                            tex1[(((((t1_fp >> 16) as usize) & tm1) << sh1) | (((s1_fp >> 16) as usize) & sm1)) & 4095]
                        } else {
                            Self::sample_decoded_fp(tmem, tlut_tbl, dt1, s1_fp, t1_fp, tlut)
                        };
                        let a1 = (t1_px >> 24) & 0xFF;
                        if a1 == 255 {
                            *px = t1_px | 0xFF00_0000;
                        } else {
                            let t0_px = if d0 {
                                tex0[((((t0_fp >> 16) as usize) << sh0) | ((s0_fp >> 16) as usize)) & 4095]
                            } else if sw0 {
                                tex0[(((((t0_fp >> 16) as usize) & tm0) << sh0) | (((s0_fp >> 16) as usize) & sm0)) & 4095]
                            } else {
                                Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s0_fp, t0_fp, tlut)
                            };
                            *px = if a1 == 0 { t0_px | 0xFF00_0000 } else { lerp_u32_rgba(t0_px, t1_px, a1) | 0xFF00_0000 };
                        }
                        s0_fp = s0_fp.wrapping_add(ds0_fp); t0_fp = t0_fp.wrapping_add(dt0_fp);
                        s1_fp = s1_fp.wrapping_add(ds1_fp); t1_fp = t1_fp.wrapping_add(dt1_fp);
                    }
                }
            } else if fast_tri_opaque {
                let ci = chunk as i32;
                let z_end = z_fp.wrapping_add(dz_fp.wrapping_mul(ci));
                let z_safe = z_fp >= 0 && z_end >= 0 && z_fp <= Z_MAX_SAFE_FP && z_end <= Z_MAX_SAFE_FP;
                let r_end = r_fp.wrapping_add(dr_fp.wrapping_mul(ci));
                let g_end = g_fp.wrapping_add(dg_fp.wrapping_mul(ci));
                let b_end = b_fp.wrapping_add(db_fp.wrapping_mul(ci));
                let rgb_safe = r_fp >= 0 && g_fp >= 0 && b_fp >= 0
                    && r_end >= 0 && r_end < 0x00FF_FFFF
                    && g_end >= 0 && g_end < 0x00FF_FFFF
                    && b_end >= 0 && b_end < 0x00FF_FFFF;
                if dt0.use_fast && dt0.simple_wrap && dt1.use_fast && dt1.simple_wrap
                    && z_cmp && z_upd && z_bias_fp == 0 && z_safe && rgb_safe
                {
                    let tex0 = &*dt0.fast_tex;
                    let tex1 = &*dt1.fast_tex;
                    let sh0 = dt0.stride_shift; let sm0 = dt0.s_mask; let tm0 = dt0.t_mask;
                    let sh1 = dt1.stride_shift; let sm1 = dt1.s_mask; let tm1 = dt1.t_mask;
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = (z_fp >> 14) as u16;
                        if zi <= *zb {
                            *zb = zi;
                            let i0 = ((((t0_fp >> 16) as usize) & tm0) << sh0) | (((s0_fp >> 16) as usize) & sm0);
                            let i1 = ((((t1_fp >> 16) as usize) & tm1) << sh1) | (((s1_fp >> 16) as usize) & sm1);
                            let m = lerp_u32_rgba(tex0[i0 & 4095], tex1[i1 & 4095], frac);
                            *px = mul_rgb_u32(m, (r_fp >> 16) as u32, (g_fp >> 16) as u32, (b_fp >> 16) as u32);
                        }
                        z_fp = z_fp.wrapping_add(dz_fp);
                        r_fp = r_fp.wrapping_add(dr_fp);
                        g_fp = g_fp.wrapping_add(dg_fp);
                        b_fp = b_fp.wrapping_add(db_fp);
                        s0_fp = s0_fp.wrapping_add(ds0_fp); t0_fp = t0_fp.wrapping_add(dt0_fp);
                        s1_fp = s1_fp.wrapping_add(ds1_fp); t1_fp = t1_fp.wrapping_add(dt1_fp);
                    }
                } else {
                    for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                        let zi = z_fp_to_u16(z_fp);
                        if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                            if z_upd { *zb = zi; }
                            let t0_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s0_fp, t0_fp, tlut);
                            let t1_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt1, s1_fp, t1_fp, tlut);
                            let m = lerp_u32_rgba(t0_px, t1_px, frac);
                            *px = mul_rgb_u32(m, clamp_u8_i32(r_fp >> 16), clamp_u8_i32(g_fp >> 16), clamp_u8_i32(b_fp >> 16));
                        }
                        z_fp = z_fp.wrapping_add(dz_fp);
                        r_fp = r_fp.wrapping_add(dr_fp);
                        g_fp = g_fp.wrapping_add(dg_fp);
                        b_fp = b_fp.wrapping_add(db_fp);
                        s0_fp = s0_fp.wrapping_add(ds0_fp); t0_fp = t0_fp.wrapping_add(dt0_fp);
                        s1_fp = s1_fp.wrapping_add(ds1_fp); t1_fp = t1_fp.wrapping_add(dt1_fp);
                    }
                }
            } else {
                for (px, zb) in px_c.iter_mut().zip(z_c.iter_mut()) {
                    let zi = z_fp_to_u16(z_fp);
                    if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                        let t0_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt0, s0_fp, t0_fp, tlut);
                        let t1_px = Self::sample_decoded_fp(tmem, tlut_tbl, dt1, s1_fp, t1_fp, tlut);
                        let sh = [
                            clamp_u8_i32(r_fp >> 16) as i32, clamp_u8_i32(g_fp >> 16) as i32,
                            clamp_u8_i32(b_fp >> 16) as i32, clamp_u8_i32(a_fp >> 16) as i32,
                        ];
                        let col_px = Self::eval_combiner_u32(cd, t0_px, t1_px, sh);
                        if bd.simple_opaque {
                            let ca = (col_px >> 24) as u8;
                            if (!bd.alpha_cmp || ca >= bd.bl_thresh) && (!bd.cvg_alpha || ca != 0) {
                                if z_upd { *zb = zi; }
                                *px = col_px | 0xFF00_0000;
                            }
                        } else if bd.std_alpha_blend {
                            let ca = (col_px >> 24) as u8;
                            if ca != 0 && (!bd.alpha_cmp || ca >= bd.bl_thresh) {
                                if z_upd { *zb = zi; }
                                *px = if ca == 255 { col_px | 0xFF00_0000 } else { blend_src_over_u32(*px, col_px) };
                            }
                        } else if let Some(out) = Self::blend_pixel_decoded(bd, *px, col_px, sh[3] as u8) {
                            if z_upd { *zb = zi; }
                            *px = out;
                        }
                    }
                    z_fp = z_fp.wrapping_add(dz_fp);
                    r_fp = r_fp.wrapping_add(dr_fp);
                    g_fp = g_fp.wrapping_add(dg_fp);
                    b_fp = b_fp.wrapping_add(db_fp);
                    a_fp = a_fp.wrapping_add(da_fp);
                    s0_fp = s0_fp.wrapping_add(ds0_fp); t0_fp = t0_fp.wrapping_add(dt0_fp);
                    s1_fp = s1_fp.wrapping_add(ds1_fp); t1_fp = t1_fp.wrapping_add(dt1_fp);
                }
            }
            s_cur = s_next;
            t_cur = t_next;
            i = end_i;
        }
    }

    fn tri_span_untex_blend(
        cd: &CombDecoded,
        bd: &BlendDecoded,
        px_row: &mut [u32],
        z_row: &mut [u16],
        mut z_fp: i32,
        dz_fp: i32,
        rgba: [f32; 4],
        drgba: [f32; 4],
        z_cmp: bool,
        z_upd: bool,
        z_bias_fp: i32,
    ) {
        let mut r_fp = (rgba[0] * 65536.0) as i32;
        let mut g_fp = (rgba[1] * 65536.0) as i32;
        let mut b_fp = (rgba[2] * 65536.0) as i32;
        let mut a_fp = (rgba[3] * 65536.0) as i32;
        let dr_fp = (drgba[0] * 65536.0) as i32;
        let dg_fp = (drgba[1] * 65536.0) as i32;
        let db_fp = (drgba[2] * 65536.0) as i32;
        let da_fp = (drgba[3] * 65536.0) as i32;
        for (px, zb) in px_row.iter_mut().zip(z_row.iter_mut()) {
            let zi = z_fp_to_u16(z_fp);
            if !z_cmp || z_fp_to_u16(z_fp.wrapping_sub(z_bias_fp)) <= *zb {
                let sh = [
                    clamp_u8_i32(r_fp >> 16) as i32, clamp_u8_i32(g_fp >> 16) as i32,
                    clamp_u8_i32(b_fp >> 16) as i32, clamp_u8_i32(a_fp >> 16) as i32,
                ];
                let col_px = Self::eval_combiner_u32(cd, 0xFFFF_FFFF, 0xFFFF_FFFF, sh);
                if let Some(out) = Self::blend_pixel_decoded(bd, *px, col_px, sh[3] as u8) {
                    if z_upd { *zb = zi; }
                    *px = out;
                }
            }
            z_fp = z_fp.wrapping_add(dz_fp);
            r_fp = r_fp.wrapping_add(dr_fp);
            g_fp = g_fp.wrapping_add(dg_fp);
            b_fp = b_fp.wrapping_add(db_fp);
            a_fp = a_fp.wrapping_add(da_fp);
        }
    }

    pub fn draw_triangle(
        &mut self,
        v0: &ScreenVert,
        v1: &ScreenVert,
        v2: &ScreenVert,
        tile: usize,
        textured: bool,
        z_test: bool,
        z_update: bool,
        rdram: &mut [u8],
    ) {
        self.tris_last_frame += 1;
        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 { return; }
        self.ensure_comb();
        if self.cimg_offscreen {
            self.draw_tri_offscreen(v0, v1, v2, &self.cached_comb, rdram);
            return;
        }

        if self.slots[self.active_slot].width == 0 {
            self.select_color_slot(self.cimg_addr, self.cimg_width);
        }

        let scale_f = self.scale as f32;
        let x0 = v0.x * scale_f; let y0 = v0.y * scale_f;
        let x1 = v1.x * scale_f; let y1 = v1.y * scale_f;
        let x2 = v2.x * scale_f; let y2 = v2.y * scale_f;

        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if area.abs() < 1e-4 { return; }
        let abs_inv_area = 1.0 / area.abs();

        let fb_w = self.slots[self.active_slot].width as i32;
        let fb_h = self.slots[self.active_slot].height as i32;
        let min_x = (x0.min(x1).min(x2).floor() as i32).max((self.sc_x0 * scale_f).floor() as i32).max(0);
        let max_x = (x0.max(x1).max(x2).ceil() as i32).min((self.sc_x1 * scale_f).ceil() as i32).min(fb_w);
        let min_y = (y0.min(y1).min(y2).floor() as i32).max((self.sc_y0 * scale_f).floor() as i32).max(0);
        let max_y = (y0.max(y1).max(y2).ceil() as i32).min((self.sc_y1 * scale_f).ceil() as i32).min(fb_h);
        if min_x >= max_x || min_y >= max_y { return; }

        let sample_t0 = textured && self.cached_comb.uses_t0;
        let mut sample_t1 = textured && self.cached_comb.uses_t1;
        let mut t_idx0 = tile & 7;
        let t_idx1 = (tile + 1) & 7;

        let is_trilerp_any = self.cached_comb.fast_rgb == RGB_TRILERP
            || self.cached_comb.fast_rgb == RGB_TRILERP_MUL_SHADE
            || self.cached_comb.fast_rgb == RGB_TRILERP_MUL_PRIM;
        if is_trilerp_any && self.cached_comb.fast_a != A_GENERIC && sample_t0 && sample_t1 {
            if self.cached_comb.prim_lod == 0 {
                sample_t1 = false;
            } else if self.cached_comb.prim_lod == 255 {
                t_idx0 = t_idx1;
                sample_t1 = false;
            }
        }

        if sample_t0 { self.ensure_decoded_tile(t_idx0); }
        if sample_t1 { self.ensure_decoded_tile(t_idx1); }

        let sw0 = v0.s * v0.inv_w; let tw0 = v0.t * v0.inv_w;
        let sw1 = v1.s * v1.inv_w; let tw1 = v1.t * v1.inv_w;
        let sw2 = v2.s * v2.inv_w; let tw2 = v2.t * v2.inv_w;

        let bd = self.decode_blend(self.cached_comb.two_cycle);
        let oml = bd.oml;
        let z_cmp = z_test || ((oml & (1 << 4)) != 0);
        let z_upd = (z_update || ((oml & (1 << 5)) != 0)) && (((oml >> 10) & 3) < 2);
        let z_bias_fp = if ((oml >> 10) & 3) == 3 { Z_DECAL_BIAS_FP } else { 0 };
        let tlut = self.tlut_enabled();
        let tlut_ia16 = self.tlut_is_ia16();
        let slot_idx = self.active_slot;
        self.slots[slot_idx].dirty_frame = self.frame_seq;

        let sign = if area > 0.0 { 1.0f32 } else { -1.0f32 };
        let e0_a = (y1 - y2) * sign; let e0_b = (x2 - x1) * sign;
        let e1_a = (y2 - y0) * sign; let e1_b = (x0 - x2) * sign;
        let e2_a = (y0 - y1) * sign; let e2_b = (x1 - x0) * sign;

        let inv_e0_a = if e0_a.abs() > 1e-6 { -1.0 / e0_a } else { 0.0 };
        let inv_e1_a = if e1_a.abs() > 1e-6 { -1.0 / e1_a } else { 0.0 };
        let inv_e2_a = if e2_a.abs() > 1e-6 { -1.0 / e2_a } else { 0.0 };

        let db0_dx = e0_a * abs_inv_area;
        let db1_dx = e1_a * abs_inv_area;
        let db2_dx = e2_a * abs_inv_area;

        let flat_z = v0.z == v1.z && v1.z == v2.z;
        let flat_vcolor = v0.r == v1.r && v1.r == v2.r
            && v0.g == v1.g && v1.g == v2.g
            && v0.b == v1.b && v1.b == v2.b
            && v0.a == v1.a && v1.a == v2.a;
        let flat_inv_w = v0.inv_w == v1.inv_w && v1.inv_w == v2.inv_w;

        let dz_fp = if flat_z { 0 } else { ((db0_dx * v0.z + db1_dx * v1.z + db2_dx * v2.z) * Z_FIXED_SCALE) as i32 };
        let drgba = if flat_vcolor {
            [0.0f32; 4]
        } else {
            [
                db0_dx * v0.r + db1_dx * v1.r + db2_dx * v2.r,
                db0_dx * v0.g + db1_dx * v1.g + db2_dx * v2.g,
                db0_dx * v0.b + db1_dx * v1.b + db2_dx * v2.b,
                db0_dx * v0.a + db1_dx * v1.a + db2_dx * v2.a,
            ]
        };
        let dsw_dx = db0_dx * sw0 + db1_dx * sw1 + db2_dx * sw2;
        let dtw_dx = db0_dx * tw0 + db1_dx * tw1 + db2_dx * tw2;
        let diw_dx = if flat_inv_w { 0.0 } else { db0_dx * v0.inv_w + db1_dx * v1.inv_w + db2_dx * v2.inv_w };
        let flat_z_fp = (v0.z * Z_FIXED_SCALE) as i32;
        let flat_rgba = [v0.r, v0.g, v0.b, v0.a];

        let untex_fast = !sample_t0 && !sample_t1 && bd.simple_opaque && !bd.alpha_cmp && !bd.cvg_alpha;
        let tex0_fast = sample_t0 && !sample_t1;
        let dual_tex = sample_t0 && sample_t1;
        let mut loc_px = 0u64;

        let tmem = &self.tmem;
        let tlut_tbl = if tlut_ia16 { &self.tlut_ia16 } else { &self.tlut_rgba };
        let cd = &self.cached_comb;
        let dt0 = &self.decoded_tiles[t_idx0];
        let dt1 = &self.decoded_tiles[t_idx1];
        let pixels = &mut self.slots[slot_idx].pixels;
        let zbuf = &mut self.zbuf;

        let fy_init = min_y as f32 + 0.5;
        let mut c0 = (fy_init - y1) * e0_b - x1 * e0_a;
        let mut c1 = (fy_init - y2) * e1_b - x2 * e1_a;
        let mut c2 = (fy_init - y0) * e2_b - x0 * e2_a;
        let xl_min = min_x as f32 + 0.5;
        let xr_max = (max_x - 1) as f32 + 0.5;
        let fb_w_u = fb_w as usize;

        let mut py = min_y;
        while py < max_y {
            let mut xl_f = xl_min;
            let mut xr_f = xr_max;
            let mut skip = false;

            if e0_a > 1e-6 {
                let bnd = c0 * inv_e0_a;
                if bnd > xl_f { xl_f = bnd; }
            } else if e0_a < -1e-6 {
                let bnd = c0 * inv_e0_a;
                if bnd < xr_f { xr_f = bnd; }
            } else if c0 < 0.0 {
                skip = true;
            }
            if !skip {
                if e1_a > 1e-6 {
                    let bnd = c1 * inv_e1_a;
                    if bnd > xl_f { xl_f = bnd; }
                } else if e1_a < -1e-6 {
                    let bnd = c1 * inv_e1_a;
                    if bnd < xr_f { xr_f = bnd; }
                } else if c1 < 0.0 {
                    skip = true;
                }
            }
            if !skip {
                if e2_a > 1e-6 {
                    let bnd = c2 * inv_e2_a;
                    if bnd > xl_f { xl_f = bnd; }
                } else if e2_a < -1e-6 {
                    let bnd = c2 * inv_e2_a;
                    if bnd < xr_f { xr_f = bnd; }
                } else if c2 < 0.0 {
                    skip = true;
                }
            }

            if !skip && xl_f <= xr_f {
                let x_start = ((xl_f - 0.5).ceil() as i32).max(min_x);
                let x_end = ((xr_f - 0.5).floor() as i32 + 1).min(max_x);
                if x_start < x_end {
                    let fx0 = x_start as f32 + 0.5;
                    let b0 = (fx0 * e0_a + c0) * abs_inv_area;
                    let b1 = (fx0 * e1_a + c1) * abs_inv_area;
                    let b2 = (fx0 * e2_a + c2) * abs_inv_area;

                    let z_fp = if flat_z { flat_z_fp } else { ((b0 * v0.z + b1 * v1.z + b2 * v2.z) * Z_FIXED_SCALE) as i32 };
                    let rgba = if flat_vcolor {
                        flat_rgba
                    } else {
                        [
                            b0 * v0.r + b1 * v1.r + b2 * v2.r,
                            b0 * v0.g + b1 * v1.g + b2 * v2.g,
                            b0 * v0.b + b1 * v1.b + b2 * v2.b,
                            b0 * v0.a + b1 * v1.a + b2 * v2.a,
                        ]
                    };
                    let row = (py as usize) * fb_w_u;
                    let xs = x_start as usize;
                    let xe = x_end as usize;
                    let px_row = &mut pixels[row + xs..row + xe];
                    let z_row = &mut zbuf[row + xs..row + xe];

                    loc_px += (xe - xs) as u64;
                    if untex_fast {
                        Self::tri_span_untex(
                            cd, px_row, z_row, z_fp, dz_fp, rgba, drgba,
                            z_cmp, z_upd, z_bias_fp,
                        );
                    } else if tex0_fast {
                        let sw = b0 * sw0 + b1 * sw1 + b2 * sw2;
                        let tw = b0 * tw0 + b1 * tw1 + b2 * tw2;
                        let iw = b0 * v0.inv_w + b1 * v1.inv_w + b2 * v2.inv_w;
                        Self::tri_span_tex0_fast(
                            tmem, tlut_tbl, dt0, cd, &bd, px_row, z_row, z_fp, dz_fp, rgba, drgba,
                            sw, tw, iw, dsw_dx, dtw_dx, diw_dx,
                            z_cmp, z_upd, z_bias_fp, tlut,
                        );
                    } else if dual_tex {
                        let sw = b0 * sw0 + b1 * sw1 + b2 * sw2;
                        let tw = b0 * tw0 + b1 * tw1 + b2 * tw2;
                        let iw = b0 * v0.inv_w + b1 * v1.inv_w + b2 * v2.inv_w;
                        Self::tri_span_dual_tex_fast(
                            tmem, tlut_tbl, dt0, dt1, cd, &bd, px_row, z_row, z_fp, dz_fp, rgba, drgba,
                            sw, tw, iw, dsw_dx, dtw_dx, diw_dx,
                            z_cmp, z_upd, z_bias_fp, tlut,
                        );
                    } else {
                        Self::tri_span_untex_blend(
                            cd, &bd, px_row, z_row, z_fp, dz_fp, rgba, drgba,
                            z_cmp, z_upd, z_bias_fp,
                        );
                    }
                }
            }
            c0 += e0_b;
            c1 += e1_b;
            c2 += e2_b;
            py += 1;
        }
        if untex_fast {
            self.px_untex += loc_px;
        } else if tex0_fast {
            self.px_tex0 += loc_px;
        } else {
            self.px_tri_gen += loc_px;
            if loc_px > 0 && (self.cached_comb.fast_rgb == RGB_GENERIC || self.cached_comb.fast_a == A_GENERIC) {
                self.hot_gen_comb = (self.combine_hi, self.combine_lo, oml);
            }
        }
    }
}
