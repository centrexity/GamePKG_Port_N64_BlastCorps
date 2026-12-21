// High-Resolution N64 RDP Software Rasterizer (1x/2x/3x/4x internal resolution).
// Supports all N64 TMEM texture formats (RGBA16, split-plane RGBA32, CI4, CI8,
// IA4, IA8, IA16, I4, I8), 1-cycle & 2-cycle Color Combiner with fast-path
// specialization, Copy & Fill modes, analytical scanline span clipping with
// incremental slopes, Z-buffering, alpha compare, fog, blending, scissor clipping,
// offscreen RDRAM render-to-texture (e.g. dynamic vehicle shadows), and
// multi-buffered hi-res framebuffers.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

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
            fmt: 0,
            siz: 2,
            line: 0,
            tmem: 0,
            palette: 0,
            ct: false,
            mt: false,
            mask_t: 0,
            shift_t: 0,
            cs: false,
            ms: false,
            mask_s: 0,
            shift_s: 0,
            uls: 0,
            ult: 0,
            lrs: 0,
            lrt: 0,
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
            phys_addr: 0,
            base_w: 320,
            base_h: 240,
            width: 0,
            height: 0,
            pixels: Vec::new(),
            dirty_frame: 0,
        }
    }
}

const FAST_SHADE: u8 = 0;
const FAST_PRIM: u8 = 1;
const FAST_TEX0: u8 = 2;
const FAST_TEX0_MUL_SHADE: u8 = 3;
const FAST_TEX0_MUL_PRIM: u8 = 4;
const FAST_GENERIC: u8 = 5;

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
    fast: u8,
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
    mask_s_m: i32, // 1<<mask_s, or 0 if no mask
    mask_t_m: i32,
    simple_wrap_s: bool,
    simple_wrap_t: bool,
}

pub struct Rdp {
    pub scale: u32,
    pub tmem: [u8; 4096],
    pub tiles: [RdpTile; 8],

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

    pub other_mode_h: u32,
    pub other_mode_l: u32,

    pub sc_x0: f32,
    pub sc_y0: f32,
    pub sc_x1: f32,
    pub sc_y1: f32,

    pub slots: [HiResSlot; 4],
    pub active_slot: usize,
    pub zbuf: Vec<f32>,
    pub zbuf_w: u32,
    pub zbuf_h: u32,

    pub frame_seq: u64,
    pub tris_last_frame: u32,
    pub cmds_last_frame: u32,
}

impl Rdp {
    pub fn new(scale: u32) -> Rdp {
        let s = scale.max(1).min(4);
        Rdp {
            scale: s,
            tmem: [0u8; 4096],
            tiles: [
                RdpTile::new(), RdpTile::new(), RdpTile::new(), RdpTile::new(),
                RdpTile::new(), RdpTile::new(), RdpTile::new(), RdpTile::new(),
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
            other_mode_h: 0,
            other_mode_l: 0,
            sc_x0: 0.0,
            sc_y0: 0.0,
            sc_x1: 320.0,
            sc_y1: 240.0,
            slots: [
                HiResSlot::new(),
                HiResSlot::new(),
                HiResSlot::new(),
                HiResSlot::new(),
            ],
            active_slot: 0,
            zbuf: Vec::new(),
            zbuf_w: 0,
            zbuf_h: 0,
            frame_seq: 1,
            tris_last_frame: 0,
            cmds_last_frame: 0,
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
    fn decode_combine(&self) -> CombDecoded {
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

        let uses_t0 = a0 == 1 || b0 == 1 || c0 == 1 || c0 == 8 || d0 == 1
            || aa0 == 1 || ab0 == 1 || ac0 == 1 || ad0 == 1
            || (two_cycle && (a1 == 2 || b1 == 2 || c1 == 2 || c1 == 9 || d1 == 2
                || aa1 == 2 || ab1 == 2 || ac1 == 2 || ad1 == 2));

        let uses_t1 = a0 == 2 || b0 == 2 || c0 == 2 || c0 == 9 || d0 == 2
            || aa0 == 2 || ab0 == 2 || ac0 == 2 || ad0 == 2
            || (two_cycle && (a1 == 1 || b1 == 1 || c1 == 1 || c1 == 8 || d1 == 1
                || aa1 == 1 || ab1 == 1 || ac1 == 1 || ad1 == 1));

        let pass2 = !two_cycle
            || (c1 >= 15 && d1 == 0 && ac1 == 7 && ad1 == 0);

        let fast = if pass2 {
            if c0 >= 15 && d0 == 4 && ac0 == 7 && ad0 == 4 {
                FAST_SHADE
            } else if c0 >= 15 && d0 == 3 && ac0 == 7 && ad0 == 3 {
                FAST_PRIM
            } else if c0 >= 15 && d0 == 1 && ac0 == 7 && ad0 == 1 {
                FAST_TEX0
            } else if a0 == 1 && b0 >= 8 && c0 == 4 && d0 >= 7 && aa0 == 1 && ab0 == 7 && ac0 == 4 && ad0 == 7 {
                FAST_TEX0_MUL_SHADE
            } else if a0 == 1 && b0 >= 8 && c0 == 3 && d0 >= 7 && aa0 == 1 && ab0 == 7 && ac0 == 3 && ad0 == 7 {
                FAST_TEX0_MUL_PRIM
            } else {
                FAST_GENERIC
            }
        } else {
            FAST_GENERIC
        };

        CombDecoded {
            a0, b0, c0, d0, aa0, ab0, ac0, ad0,
            a1, b1, c1, d1, aa1, ab1, ac1, ad1,
            prim: self.prim_color,
            env_c: self.env_color,
            prim_lod: self.prim_lod_frac,
            two_cycle,
            uses_t0,
            uses_t1,
            fast,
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
            self.zbuf.resize((sw * sh) as usize, 1.0f32);
        }
    }

    pub fn find_slot_for_vi(&self, vi_origin: u32) -> Option<&HiResSlot> {
        let phys = vi_origin & 0x007F_FFFF;
        if phys == 0 {
            return None;
        }
        let mut best: Option<&HiResSlot> = None;
        let mut i = 0usize;
        while i < 4 {
            let s = &self.slots[i];
            if s.width > 0 {
                if s.phys_addr == phys {
                    return Some(s);
                }
                let diff = if phys >= s.phys_addr { phys - s.phys_addr } else { s.phys_addr - phys };
                if diff <= 1280 {
                    best = Some(s);
                }
            }
            i += 1;
        }
        best
    }

    // -----------------------------------------------------------------------
    // RDP Commands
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
        t.fmt = ((w0 >> 21) & 7) as u8;
        t.siz = ((w0 >> 19) & 3) as u8;
        t.line = ((w0 >> 9) & 0x1FF) as u16;
        t.tmem = (w0 & 0x1FF) as u16;
        t.palette = ((w1 >> 20) & 0xF) as u8;
        t.ct = ((w1 >> 19) & 1) != 0;
        t.mt = ((w1 >> 18) & 1) != 0;
        t.mask_t = ((w1 >> 14) & 0xF) as u8;
        t.shift_t = ((w1 >> 10) & 0xF) as u8;
        t.cs = ((w1 >> 9) & 1) != 0;
        t.ms = ((w1 >> 8) & 1) != 0;
        t.mask_s = ((w1 >> 4) & 0xF) as u8;
        t.shift_s = (w1 & 0xF) as u8;
    }

    pub fn set_tile_size(&mut self, w0: u32, w1: u32) {
        let idx = ((w1 >> 24) & 7) as usize;
        let t = &mut self.tiles[idx];
        t.uls = ((w0 >> 12) & 0xFFF) as u16;
        t.ult = (w0 & 0xFFF) as u16;
        t.lrs = ((w1 >> 12) & 0xFFF) as u16;
        t.lrt = (w1 & 0xFFF) as u16;
    }

    pub fn load_block(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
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
                if (q & 1) == 1 {
                    t += dxt;
                }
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
        let uls = (((w0 >> 12) & 0xFFF) >> 2) as usize;
        let ult = ((w0 & 0xFFF) >> 2) as usize;
        let idx = ((w1 >> 24) & 7) as usize;
        let lrs = (((w1 >> 12) & 0xFFF) >> 2) as usize;
        let lrt = ((w1 & 0xFFF) >> 2) as usize;

        // Hardware note: G_LOADTILE copies the RDRAM sub-rect into TMEM using tile `idx`'s
        // tmem/line fields, and does NOT overwrite tile `idx`'s uls/ult/lrs/lrt (only G_SETTILESIZE does).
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
                + match siz {
                    0 => uls / 2,
                    1 => uls,
                    _ => uls * 2,
                };
            let dst_row = tmem_base + y * line_bytes;
            let odd = (y & 1) != 0;
            let mut x = 0usize;
            while x < copy_bytes {
                let d_off = if odd { x ^ 4 } else { x };
                let dst = (dst_row + d_off) & 0xFFF;
                let src = src_row + x;
                if src < rdram.len() {
                    self.tmem[dst] = rdram[src];
                }
                x += 1;
            }
            y += 1;
        }
    }

    pub fn load_tlut(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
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
                self.tmem[dst] = hi;
                self.tmem[dst + 1] = lo;
                self.tmem[dst + 2] = hi;
                self.tmem[dst + 3] = lo;
                self.tmem[dst + 4] = hi;
                self.tmem[dst + 5] = lo;
                self.tmem[dst + 6] = hi;
                self.tmem[dst + 7] = lo;
            }
            i += 1;
        }
    }

    // -----------------------------------------------------------------------
    // Fast Precomputed Texel Sampling
    // -----------------------------------------------------------------------
    fn sample_tmem_coord(tmem: &[u8; 4096], ft: &FastTile, s: usize, t: usize, tlut: bool, tlut_ia16: bool) -> [u8; 4] {
        let row_base = ft.tmem_base + t * ft.line_bytes;
        let odd_xor = (t & 1) << 2;

        match (ft.fmt, ft.siz) {
            (0, 2) => {
                let p = (row_base + ((s * 2) ^ odd_xor)) & 0xFFE;
                let v = u16::from_be_bytes([tmem[p], tmem[p + 1]]);
                let r5 = ((v >> 11) & 31) as u8;
                let g5 = ((v >> 6) & 31) as u8;
                let b5 = ((v >> 1) & 31) as u8;
                [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), if (v & 1) != 0 { 255 } else { 0 }]
            }
            (0, 3) => {
                let p_lo = (row_base + ((s * 2) ^ odd_xor)) & 0x7FE;
                let p_hi = p_lo | 0x800;
                [tmem[p_lo], tmem[p_lo + 1], tmem[p_hi], tmem[p_hi + 1]]
            }
            (2, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let nib = if (s & 1) == 0 { b >> 4 } else { b & 0xF };
                Self::lookup_tlut_tmem(tmem, ft.palette_base | (nib as usize), tlut_ia16)
            }
            (2, 1) => {
                let idx = tmem[(row_base + (s ^ odd_xor)) & 0xFFF] as usize;
                Self::lookup_tlut_tmem(tmem, idx, tlut_ia16)
            }
            (3, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let nib = if (s & 1) == 0 { b >> 4 } else { b & 0xF };
                let i3 = nib >> 1;
                let i8 = (i3 << 5) | (i3 << 2) | (i3 >> 1);
                [i8, i8, i8, if (nib & 1) != 0 { 255 } else { 0 }]
            }
            (3, 1) => {
                let b = tmem[(row_base + (s ^ odd_xor)) & 0xFFF];
                let i4 = b >> 4;
                let a4 = b & 0xF;
                [(i4 << 4) | i4, (i4 << 4) | i4, (i4 << 4) | i4, (a4 << 4) | a4]
            }
            (3, 2) => {
                let p = (row_base + ((s * 2) ^ odd_xor)) & 0xFFE;
                let i8 = tmem[p];
                [i8, i8, i8, tmem[p + 1]]
            }
            (4, 0) => {
                let b = tmem[(row_base + ((s >> 1) ^ odd_xor)) & 0xFFF];
                let i4 = if (s & 1) == 0 { b >> 4 } else { b & 0xF };
                if tlut {
                    Self::lookup_tlut_tmem(tmem, ft.palette_base | (i4 as usize), tlut_ia16)
                } else {
                    let i8 = (i4 << 4) | i4;
                    [i8, i8, i8, i8]
                }
            }
            (4, 1) => {
                let i8 = tmem[(row_base + (s ^ odd_xor)) & 0xFFF];
                if tlut {
                    Self::lookup_tlut_tmem(tmem, i8 as usize, tlut_ia16)
                } else {
                    [i8, i8, i8, i8]
                }
            }
            _ => {
                if tlut {
                    let idx = tmem[(row_base + (s ^ odd_xor)) & 0xFFF] as usize;
                    Self::lookup_tlut_tmem(tmem, idx, tlut_ia16)
                } else {
                    [255, 255, 255, 255]
                }
            }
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
                if sp <= 1 {
                    c = 0;
                } else {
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
                if sp <= 1 {
                    c = 0;
                } else {
                    c %= sp;
                    if c < 0 { c += sp; }
                }
            }
            c.max(0) as usize
        }
    }
    fn sample_tmem(tmem: &[u8; 4096], ft: &FastTile, s_tex: f32, t_tex: f32, tlut: bool, tlut_ia16: bool) -> [u8; 4] {
        let sf = s_tex * ft.scale_s;
        let tf = t_tex * ft.scale_t;
        let si_raw = sf as i32 - if sf < 0.0 { 1 } else { 0 };
        let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
        let s = Self::wrap_coord_s(ft, si_raw - ft.uls);
        let t = Self::wrap_coord_t(ft, ti_raw - ft.ult);
        Self::sample_tmem_coord(tmem, ft, s, t, tlut, tlut_ia16)
    }
    fn sample_fast(&self, ft: &FastTile, s_tex: f32, t_tex: f32, tlut: bool, tlut_ia16: bool) -> [u8; 4] {
        Self::sample_tmem(&self.tmem, ft, s_tex, t_tex, tlut, tlut_ia16)
    }
    fn lookup_tlut_tmem(tmem: &[u8; 4096], idx: usize, ia16: bool) -> [u8; 4] {
        let p = (0x800 + (idx & 0xFF) * 8) & 0xFFE;
        let v = u16::from_be_bytes([tmem[p], tmem[p + 1]]);
        if ia16 {
            let i8 = (v >> 8) as u8;
            [i8, i8, i8, (v & 0xFF) as u8]
        } else {
            let r5 = ((v >> 11) & 31) as u8;
            let g5 = ((v >> 6) & 31) as u8;
            let b5 = ((v >> 1) & 31) as u8;
            [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), if (v & 1) != 0 { 255 } else { 0 }]
        }
    }

    // -----------------------------------------------------------------------
    // Combiner & Blender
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
    fn eval_combiner_fast(cd: &CombDecoded, t0_u8: [u8; 4], t1_u8: [u8; 4], sh: [i32; 4]) -> [u8; 4] {
        match cd.fast {
            FAST_SHADE => [sh[0] as u8, sh[1] as u8, sh[2] as u8, sh[3] as u8],
            FAST_PRIM => cd.prim,
            FAST_TEX0 => t0_u8,
            FAST_TEX0_MUL_SHADE => [
                ((t0_u8[0] as i32 * sh[0] + 128) >> 8) as u8,
                ((t0_u8[1] as i32 * sh[1] + 128) >> 8) as u8,
                ((t0_u8[2] as i32 * sh[2] + 128) >> 8) as u8,
                ((t0_u8[3] as i32 * sh[3] + 128) >> 8) as u8,
            ],
            FAST_TEX0_MUL_PRIM => [
                ((t0_u8[0] as u32 * cd.prim[0] as u32 + 128) >> 8) as u8,
                ((t0_u8[1] as u32 * cd.prim[1] as u32 + 128) >> 8) as u8,
                ((t0_u8[2] as u32 * cd.prim[2] as u32 + 128) >> 8) as u8,
                ((t0_u8[3] as u32 * cd.prim[3] as u32 + 128) >> 8) as u8,
            ],
            _ => Self::eval_combiner_generic(cd, t0_u8, t1_u8, sh),
        }
    }
    fn eval_combiner_generic(cd: &CombDecoded, t0_u8: [u8; 4], t1_u8: [u8; 4], sh: [i32; 4]) -> [u8; 4] {
        let t0 = [t0_u8[0] as i32, t0_u8[1] as i32, t0_u8[2] as i32, t0_u8[3] as i32];
        let t1 = [t1_u8[0] as i32, t1_u8[1] as i32, t1_u8[2] as i32, t1_u8[3] as i32];
        let zero = [0i32; 4];

        let va = Self::cc_rgb_a(cd, cd.a0, zero, t0, t1, sh);
        let vb = Self::cc_rgb_b(cd, cd.b0, zero, t0, t1, sh);
        let vc = Self::cc_rgb_c(cd, cd.c0, zero, t0, t1, sh);
        let vd = Self::cc_rgb_d(cd, cd.d0, zero, t0, t1, sh);

        let r0 = ((((va[0] - vb[0]) * vc[0] + 128) >> 8) + vd[0]).max(0).min(255);
        let g0 = ((((va[1] - vb[1]) * vc[1] + 128) >> 8) + vd[1]).max(0).min(255);
        let b0v = ((((va[2] - vb[2]) * vc[2] + 128) >> 8) + vd[2]).max(0).min(255);
        let al_a = Self::cc_alpha_abd(cd, cd.aa0, zero, t0, t1, sh);
        let al_b = Self::cc_alpha_abd(cd, cd.ab0, zero, t0, t1, sh);
        let al_c = Self::cc_alpha_c(cd, cd.ac0, t0, t1, sh);
        let al_d = Self::cc_alpha_abd(cd, cd.ad0, zero, t0, t1, sh);
        let alp0 = ((((al_a - al_b) * al_c + 128) >> 8) + al_d).max(0).min(255);

        if !cd.two_cycle {
            return [r0 as u8, g0 as u8, b0v as u8, alp0 as u8];
        }

        let comb = [r0, g0, b0v, alp0];
        let va1 = Self::cc_rgb_a(cd, cd.a1, comb, t1, t0, sh);
        let vb1 = Self::cc_rgb_b(cd, cd.b1, comb, t1, t0, sh);
        let vc1 = Self::cc_rgb_c(cd, cd.c1, comb, t1, t0, sh);
        let vd1 = Self::cc_rgb_d(cd, cd.d1, comb, t1, t0, sh);

        let r1 = ((((va1[0] - vb1[0]) * vc1[0] + 128) >> 8) + vd1[0]).max(0).min(255);
        let g1 = ((((va1[1] - vb1[1]) * vc1[1] + 128) >> 8) + vd1[1]).max(0).min(255);
        let b1v = ((((va1[2] - vb1[2]) * vc1[2] + 128) >> 8) + vd1[2]).max(0).min(255);
        let al_a1 = Self::cc_alpha_abd(cd, cd.aa1, comb, t1, t0, sh);
        let al_b1 = Self::cc_alpha_abd(cd, cd.ab1, comb, t1, t0, sh);
        let al_c1 = Self::cc_alpha_c(cd, cd.ac1, t1, t0, sh);
        let al_d1 = Self::cc_alpha_abd(cd, cd.ad1, comb, t1, t0, sh);
        let alp1 = ((((al_a1 - al_b1) * al_c1 + 128) >> 8) + al_d1).max(0).min(255);

        [r1 as u8, g1 as u8, b1v as u8, alp1 as u8]
    }
    fn blend_pixel(
        oml: u32,
        fog_c: [u8; 4],
        bl_c: [u8; 4],
        dst_px: u32,
        mut col: [u8; 4],
        shade_a: u8,
        two_cycle: bool,
    ) -> Option<u32> {
        if (oml & 1) != 0 && col[3] < bl_c[3] {
            return None;
        }
        if (oml & (1 << 12)) != 0 && col[3] == 0 {
            return None;
        }

        if two_cycle {
            let m0 = (oml >> 22) & 3;
            let p0 = (oml >> 30) & 3;
            let a0 = (oml >> 26) & 3;
            if (p0 == 2 || m0 == 2) && (a0 == 1 || a0 == 2) {
                let fa = if a0 == 1 { shade_a as u32 } else { fog_c[3] as u32 };
                let inv = 255 - fa;
                if p0 == 2 {
                    col[0] = ((fog_c[0] as u32 * fa + col[0] as u32 * inv + 128) >> 8) as u8;
                    col[1] = ((fog_c[1] as u32 * fa + col[1] as u32 * inv + 128) >> 8) as u8;
                    col[2] = ((fog_c[2] as u32 * fa + col[2] as u32 * inv + 128) >> 8) as u8;
                } else {
                    col[0] = ((col[0] as u32 * fa + fog_c[0] as u32 * inv + 128) >> 8) as u8;
                    col[1] = ((col[1] as u32 * fa + fog_c[1] as u32 * inv + 128) >> 8) as u8;
                    col[2] = ((col[2] as u32 * fa + fog_c[2] as u32 * inv + 128) >> 8) as u8;
                }
            }
        }

        if (oml & (1 << 14)) != 0 {
            let a_sel = if two_cycle { (oml >> 24) & 3 } else { (oml >> 26) & 3 };
            let m_sel = if two_cycle { (oml >> 20) & 3 } else { (oml >> 22) & 3 };
            let b_sel = if two_cycle { (oml >> 16) & 3 } else { (oml >> 18) & 3 };
            let a = match a_sel {
                0 => col[3] as u32,
                1 => fog_c[3] as u32,
                2 => shade_a as u32,
                _ => 0,
            };
            let dr = (dst_px & 0xFF) as u32;
            let dg = ((dst_px >> 8) & 0xFF) as u32;
            let db = ((dst_px >> 16) & 0xFF) as u32;
            let (mr, mg, mb) = match m_sel {
                1 => (dr, dg, db),
                2 => (bl_c[0] as u32, bl_c[1] as u32, bl_c[2] as u32),
                3 => (fog_c[0] as u32, fog_c[1] as u32, fog_c[2] as u32),
                _ => (col[0] as u32, col[1] as u32, col[2] as u32),
            };
            if b_sel == 0 {
                let inv = 255 - a;
                let rr = ((col[0] as u32 * a + mr * inv + 128) >> 8).min(255);
                let gg = ((col[1] as u32 * a + mg * inv + 128) >> 8).min(255);
                let bb = ((col[2] as u32 * a + mb * inv + 128) >> 8).min(255);
                Some(rr | (gg << 8) | (bb << 16) | 0xFF00_0000)
            } else {
                let b_fac = if b_sel == 3 { 0u32 } else { 255u32 };
                let denom = (a + b_fac).max(1);
                let rr = ((col[0] as u32 * a + mr * b_fac) / denom).min(255);
                let gg = ((col[1] as u32 * a + mg * b_fac) / denom).min(255);
                let bb = ((col[2] as u32 * a + mb * b_fac) / denom).min(255);
                Some(rr | (gg << 8) | (bb << 16) | 0xFF00_0000)
            }
        } else {
            Some(
                (col[0] as u32)
                    | ((col[1] as u32) << 8)
                    | ((col[2] as u32) << 16)
                    | 0xFF00_0000,
            )
        }
    }
    fn write_offscreen_pixel(&self, rdram: &mut [u8], px: i32, py: i32, col: [u8; 4]) {
        if px < 0 || py < 0 || px >= self.cimg_width as i32 {
            return;
        }
        let w = self.cimg_width as usize;
        let idx = (py as usize) * w + (px as usize);
        let base = self.cimg_addr as usize;
        match self.cimg_siz {
            1 => {
                let p = base + idx;
                if p < rdram.len() {
                    rdram[p] = col[0];
                }
            }
            2 => {
                let p = base + idx * 2;
                if p + 2 <= rdram.len() {
                    let v: u16 = (((col[0] as u16) >> 3) << 11)
                        | (((col[1] as u16) >> 3) << 6)
                        | (((col[2] as u16) >> 3) << 1)
                        | if col[3] >= 128 { 1 } else { 0 };
                    let b = u16::to_be_bytes(v);
                    rdram[p] = b[0];
                    rdram[p + 1] = b[1];
                }
            }
            3 => {
                let p = base + idx * 4;
                if p + 4 <= rdram.len() {
                    rdram[p] = col[0];
                    rdram[p + 1] = col[1];
                    rdram[p + 2] = col[2];
                    rdram[p + 3] = col[3];
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Primitives: FillRect, TexRect, Analytical-Span Triangle
    // -----------------------------------------------------------------------

    pub fn fill_rect(&mut self, xl: f32, yl: f32, xh: f32, yh: f32, rdram: &mut [u8]) {
        self.cmds_last_frame += 1;

        if self.cimg_offscreen {
            let cyc = self.cycle_type();
            let pad = if cyc >= 2 { 1.0 } else { 0.0 };
            let x0 = (xl.max(self.sc_x0).floor() as i32).max(0);
            let y0 = (yl.max(self.sc_y0).floor() as i32).max(0);
            let x1 = ((xh + pad).min(self.sc_x1).ceil() as i32).min(self.cimg_width as i32);
            let y1 = ((yh + pad).min(self.sc_y1).ceil() as i32).min(240);
            let col = if cyc == 3 {
                let v = (self.fill_color >> 16) as u16;
                if self.cimg_siz == 1 {
                    let i8 = (self.fill_color >> 24) as u8;
                    [i8, i8, i8, 255]
                } else {
                    let r5 = ((v >> 11) & 31) as u8;
                    let g5 = ((v >> 6) & 31) as u8;
                    let b5 = ((v >> 1) & 31) as u8;
                    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), if (v & 1) != 0 { 255 } else { 0 }]
                }
            } else {
                let cd = self.decode_combine();
                Self::eval_combiner_fast(&cd, [255; 4], [255; 4], [255; 4])
            };
            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    self.write_offscreen_pixel(rdram, x, y, col);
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
            if x0 >= x1 || y0 >= y1 {
                return;
            }
            let zval = (((self.fill_color & 0xFFFF) as f32) / 65532.0).min(1.0);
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
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        if cyc == 3 {
            let px = if self.cimg_siz == 3 {
                let r = (self.fill_color >> 24) & 0xFF;
                let g = (self.fill_color >> 16) & 0xFF;
                let b = (self.fill_color >> 8) & 0xFF;
                r | (g << 8) | (b << 16) | 0xFF00_0000
            } else {
                let v = (self.fill_color >> 16) as u16;
                let r5 = ((v >> 11) & 31) as u32;
                let g5 = ((v >> 6) & 31) as u32;
                let b5 = ((v >> 1) & 31) as u32;
                ((r5 << 3) | (r5 >> 2))
                    | (((g5 << 3) | (g5 >> 2)) << 8)
                    | (((b5 << 3) | (b5 >> 2)) << 16)
                    | 0xFF00_0000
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
            let cd = self.decode_combine();
            let col = Self::eval_combiner_fast(&cd, [255; 4], [255; 4], [255; 4]);
            let oml = self.other_mode_l;
            let fog_c = self.fog_color;
            let bl_c = self.blend_color;
            let slot = &mut self.slots[self.active_slot];
            slot.dirty_frame = self.frame_seq;
            let mut y = y0;
            while y < y1 {
                let row = (y as usize) * (w as usize);
                let px_row = &mut slot.pixels[row + x0 as usize..row + x1 as usize];
                let mut i = 0usize;
                while i < px_row.len() {
                    if let Some(out) = Self::blend_pixel(oml, fog_c, bl_c, px_row[i], col, 255, cd.two_cycle) {
                        px_row[i] = out;
                    }
                    i += 1;
                }
                y += 1;
            }
        }
    }
    fn tex_rect_copy_row(
        tmem: &[u8; 4096],
        ft0: &FastTile,
        t_idx: usize,
        s_start_fp: i32,
        s_step_fp: i32,
        px_row: &mut [u32],
        alpha_cmp: bool,
        bl_thresh: u8,
        tlut: bool,
        tlut_ia16: bool,
    ) {
        let mut s_fp = s_start_fp;
        if ft0.fmt == 0 && ft0.siz == 2 {
            let row_base = ft0.tmem_base + t_idx * ft0.line_bytes;
            let odd_xor = (t_idx & 1) << 2;
            let mut i = 0usize;
            while i < px_row.len() {
                let s_idx = Self::wrap_coord_s(ft0, s_fp >> 16);
                let p = (row_base + ((s_idx * 2) ^ odd_xor)) & 0xFFE;
                let v = ((tmem[p] as u32) << 8) | (tmem[p + 1] as u32);
                let a = if (v & 1) != 0 { 255u8 } else { 0u8 };
                let pass = if alpha_cmp { a >= bl_thresh } else { a != 0 };
                if pass {
                    let r5 = (v >> 11) & 31;
                    let g5 = (v >> 6) & 31;
                    let b5 = (v >> 1) & 31;
                    px_row[i] = ((r5 << 3) | (r5 >> 2))
                        | (((g5 << 3) | (g5 >> 2)) << 8)
                        | (((b5 << 3) | (b5 >> 2)) << 16)
                        | 0xFF00_0000;
                }
                s_fp = s_fp.wrapping_add(s_step_fp);
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < px_row.len() {
                let s_idx = Self::wrap_coord_s(ft0, s_fp >> 16);
                let t0_col = Self::sample_tmem_coord(tmem, ft0, s_idx, t_idx, tlut, tlut_ia16);
                let pass = if alpha_cmp { t0_col[3] >= bl_thresh } else { t0_col[3] != 0 };
                if pass {
                    px_row[i] = (t0_col[0] as u32)
                        | ((t0_col[1] as u32) << 8)
                        | ((t0_col[2] as u32) << 16)
                        | 0xFF00_0000;
                }
                s_fp = s_fp.wrapping_add(s_step_fp);
                i += 1;
            }
        }
    }
    fn tex_rect_1cyc_row(
        tmem: &[u8; 4096],
        ft0: &FastTile,
        cd: &CombDecoded,
        t_idx: usize,
        s_start_fp: i32,
        s_step_fp: i32,
        px_row: &mut [u32],
        alpha_cmp: bool,
        cvg_alpha: bool,
        bl_thresh: u8,
        tlut: bool,
        tlut_ia16: bool,
    ) {
        let mut s_fp = s_start_fp;
        let mut i = 0usize;
        while i < px_row.len() {
            let s_idx = Self::wrap_coord_s(ft0, s_fp >> 16);
            let t0_col = Self::sample_tmem_coord(tmem, ft0, s_idx, t_idx, tlut, tlut_ia16);
            let col = Self::eval_combiner_fast(cd, t0_col, [255; 4], [255; 4]);
            if (!alpha_cmp || col[3] >= bl_thresh) && (!cvg_alpha || col[3] != 0) {
                px_row[i] = (col[0] as u32)
                    | ((col[1] as u32) << 8)
                    | ((col[2] as u32) << 16)
                    | 0xFF00_0000;
            }
            s_fp = s_fp.wrapping_add(s_step_fp);
            i += 1;
        }
    }
    fn tex_rect_general_row(
        tmem: &[u8; 4096],
        ft0: &FastTile,
        ft1: &FastTile,
        cd: &CombDecoded,
        cyc: u32,
        oml: u32,
        fog_c: [u8; 4],
        bl_c: [u8; 4],
        mut st_s: f32,
        mut st_t: f32,
        ds_px: f32,
        dt_px: f32,
        flip: bool,
        px_row: &mut [u32],
        tlut: bool,
        tlut_ia16: bool,
    ) {
        let alpha_cmp = (oml & 1) != 0;
        let bl_thresh = bl_c[3];
        let mut i = 0usize;
        while i < px_row.len() {
            let t0_col = Self::sample_tmem(tmem, ft0, st_s, st_t, tlut, tlut_ia16);
            if cyc == 2 {
                let pass = if alpha_cmp { t0_col[3] >= bl_thresh } else { t0_col[3] != 0 };
                if pass {
                    px_row[i] = (t0_col[0] as u32)
                        | ((t0_col[1] as u32) << 8)
                        | ((t0_col[2] as u32) << 16)
                        | 0xFF00_0000;
                }
            } else {
                let t1_col = if cd.uses_t1 {
                    Self::sample_tmem(tmem, ft1, st_s, st_t, tlut, tlut_ia16)
                } else {
                    [255; 4]
                };
                let col = Self::eval_combiner_fast(cd, t0_col, t1_col, [255; 4]);
                if let Some(out) = Self::blend_pixel(oml, fog_c, bl_c, px_row[i], col, 255, cd.two_cycle) {
                    px_row[i] = out;
                }
            }
            if flip {
                st_t += dt_px;
            } else {
                st_s += ds_px;
            }
            i += 1;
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
        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 {
            return;
        }
        let cyc = self.cycle_type();
        let pad = if cyc >= 2 { 1.0 } else { 0.0 };
        let eff_dsdx = if cyc == 2 { dsdx * 0.25 } else { dsdx };
        let cd = self.decode_combine();
        let ft0 = self.prep_tile(tile);
        let ft1 = self.prep_tile((tile + 1) & 7);
        let tlut = self.tlut_enabled();
        let tlut_ia16 = self.tlut_is_ia16();

        if self.cimg_offscreen {
            let x0 = (xl.max(self.sc_x0).floor() as i32).max(0);
            let y0 = (yl.max(self.sc_y0).floor() as i32).max(0);
            let x1 = ((xh + pad).min(self.sc_x1).ceil() as i32).min(self.cimg_width as i32);
            let y1 = ((yh + pad).min(self.sc_y1).ceil() as i32).min(240);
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
                    let t0_col = self.sample_fast(&ft0, st_s, st_t, tlut, tlut_ia16);
                    let col = if cyc == 2 {
                        t0_col
                    } else {
                        Self::eval_combiner_fast(&cd, t0_col, [255; 4], [255; 4])
                    };
                    if col[3] != 0 {
                        self.write_offscreen_pixel(rdram, px, py, col);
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
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let oml = self.other_mode_l;
        let fog_c = self.fog_color;
        let bl_c = self.blend_color;
        let slot_idx = self.active_slot;
        self.slots[slot_idx].dirty_frame = self.frame_seq;
        let tmem = &self.tmem;
        let pixels = &mut self.slots[slot_idx].pixels;
        let ds_px = eff_dsdx * inv_sc;
        let dt_px = dtdy * inv_sc;
        let alpha_cmp = (oml & 1) != 0;
        let cvg_alpha = (oml & (1 << 12)) != 0;
        let force_bl = (oml & (1 << 14)) != 0;
        let bl_thresh = bl_c[3];

        if !flip && cyc == 2 {
            let s_start_f = (s0 + ((x0 as f32 + 0.5) * inv_sc - xl) * eff_dsdx) * ft0.scale_s;
            let s_step_fp = ((ds_px * ft0.scale_s) * 65536.0) as i32;
            let s_start_fp = (s_start_f * 65536.0) as i32 - (ft0.uls << 16);
            let mut py = y0;
            while py < y1 {
                let tf = (t0 + ((py as f32 + 0.5) * inv_sc - yl) * dtdy) * ft0.scale_t;
                let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
                let t_idx = Self::wrap_coord_t(&ft0, ti_raw - ft0.ult);
                let row = (py as usize) * (w as usize);
                let px_row = &mut pixels[row + x0 as usize..row + x1 as usize];
                Self::tex_rect_copy_row(tmem, &ft0, t_idx, s_start_fp, s_step_fp, px_row, alpha_cmp, bl_thresh, tlut, tlut_ia16);
                py += 1;
            }
        } else if !flip && !cd.uses_t1 && !force_bl && !cd.two_cycle {
            let s_start_f = (s0 + ((x0 as f32 + 0.5) * inv_sc - xl) * eff_dsdx) * ft0.scale_s;
            let s_step_fp = ((ds_px * ft0.scale_s) * 65536.0) as i32;
            let s_start_fp = (s_start_f * 65536.0) as i32 - (ft0.uls << 16);
            let mut py = y0;
            while py < y1 {
                let tf = (t0 + ((py as f32 + 0.5) * inv_sc - yl) * dtdy) * ft0.scale_t;
                let ti_raw = tf as i32 - if tf < 0.0 { 1 } else { 0 };
                let t_idx = Self::wrap_coord_t(&ft0, ti_raw - ft0.ult);
                let row = (py as usize) * (w as usize);
                let px_row = &mut pixels[row + x0 as usize..row + x1 as usize];
                Self::tex_rect_1cyc_row(tmem, &ft0, &cd, t_idx, s_start_fp, s_step_fp, px_row, alpha_cmp, cvg_alpha, bl_thresh, tlut, tlut_ia16);
                py += 1;
            }
        } else {
            let mut py = y0;
            while py < y1 {
                let dy = (py as f32 + 0.5) * inv_sc - yl;
                let row = (py as usize) * (w as usize);
                let px_row = &mut pixels[row + x0 as usize..row + x1 as usize];
                let dx0 = (x0 as f32 + 0.5) * inv_sc - xl;
                let st_s = if flip { s0 + dy * eff_dsdx } else { s0 + dx0 * eff_dsdx };
                let st_t = if flip { t0 + dx0 * dtdy } else { t0 + dy * dtdy };
                Self::tex_rect_general_row(tmem, &ft0, &ft1, &cd, cyc, oml, fog_c, bl_c, st_s, st_t, ds_px, dt_px, flip, px_row, tlut, tlut_ia16);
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
        let x0 = v0.x;
        let y0 = v0.y;
        let x1 = v1.x;
        let y1 = v1.y;
        let x2 = v2.x;
        let y2 = v2.y;
        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if area.abs() < 1e-4 {
            return;
        }
        let min_x = (x0.min(x1).min(x2).floor() as i32).max(self.sc_x0.floor() as i32).max(0);
        let max_x = (x0.max(x1).max(x2).ceil() as i32).min(self.sc_x1.ceil() as i32).min(self.cimg_width as i32);
        let min_y = (y0.min(y1).min(y2).floor() as i32).max(self.sc_y0.floor() as i32).max(0);
        let max_y = (y0.max(y1).max(y2).ceil() as i32).min(self.sc_y1.ceil() as i32).min(240);
        if min_x >= max_x || min_y >= max_y {
            return;
        }
        let sign = if area > 0.0 { 1.0f32 } else { -1.0f32 };
        let e12_a = (y1 - y2) * sign;
        let e12_b = (x2 - x1) * sign;
        let e20_a = (y2 - y0) * sign;
        let e20_b = (x0 - x2) * sign;
        let e01_a = (y0 - y1) * sign;
        let e01_b = (x1 - x0) * sign;
        let col = Self::eval_combiner_fast(cd, [255; 4], [255; 4], [v0.r as i32, v0.g as i32, v0.b as i32, v0.a as i32]);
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
                    self.write_offscreen_pixel(rdram, px, py, col);
                }
                w0 += e12_a;
                w1 += e20_a;
                w2 += e01_a;
                px += 1;
            }
            py += 1;
        }
    }
    fn tri_span_untex(
        cd: &CombDecoded,
        px_row: &mut [u32],
        z_row: &mut [f32],
        mut z: f32,
        dz_dx: f32,
        mut r: f32,
        mut g: f32,
        mut b: f32,
        mut a: f32,
        dr_dx: f32,
        dg_dx: f32,
        db_dx: f32,
        da_dx: f32,
        z_cmp: bool,
        z_upd: bool,
        z_decal_bias: f32,
    ) {
        let span_len = px_row.len();
        match cd.fast {
            FAST_PRIM => {
                let packed = (cd.prim[0] as u32)
                    | ((cd.prim[1] as u32) << 8)
                    | ((cd.prim[2] as u32) << 16)
                    | 0xFF00_0000;
                if !z_cmp && !z_upd {
                    px_row.fill(packed);
                } else {
                    let mut i = 0usize;
                    while i < span_len {
                        if !z_cmp || (z <= z_row[i] + z_decal_bias) {
                            if z_upd { z_row[i] = z; }
                            px_row[i] = packed;
                        }
                        z += dz_dx;
                        i += 1;
                    }
                }
            }
            FAST_SHADE => {
                let mut i = 0usize;
                while i < span_len {
                    if !z_cmp || (z <= z_row[i] + z_decal_bias) {
                        if z_upd { z_row[i] = z; }
                        let ri = (r as i32).max(0).min(255) as u32;
                        let gi = (g as i32).max(0).min(255) as u32;
                        let bi = (b as i32).max(0).min(255) as u32;
                        px_row[i] = ri | (gi << 8) | (bi << 16) | 0xFF00_0000;
                    }
                    z += dz_dx;
                    r += dr_dx;
                    g += dg_dx;
                    b += db_dx;
                    i += 1;
                }
            }
            _ => {
                let mut i = 0usize;
                while i < span_len {
                    if !z_cmp || (z <= z_row[i] + z_decal_bias) {
                        let sh = [
                            (r as i32).max(0).min(255),
                            (g as i32).max(0).min(255),
                            (b as i32).max(0).min(255),
                            (a as i32).max(0).min(255),
                        ];
                        let col = Self::eval_combiner_fast(cd, [255; 4], [255; 4], sh);
                        if z_upd { z_row[i] = z; }
                        px_row[i] = (col[0] as u32)
                            | ((col[1] as u32) << 8)
                            | ((col[2] as u32) << 16)
                            | 0xFF00_0000;
                    }
                    z += dz_dx;
                    r += dr_dx;
                    g += dg_dx;
                    b += db_dx;
                    a += da_dx;
                    i += 1;
                }
            }
        }
    }
    fn tri_span_tex0(
        tmem: &[u8; 4096],
        ft0: &FastTile,
        cd: &CombDecoded,
        px_row: &mut [u32],
        z_row: &mut [f32],
        mut z: f32,
        dz_dx: f32,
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
        z_decal_bias: f32,
        alpha_cmp: bool,
        cvg_alpha: bool,
        bl_thresh: u8,
        tlut: bool,
        tlut_ia16: bool,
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
        let mut s_cur = sw * w0_rec * ft0.scale_s;
        let mut t_cur = tw * w0_rec * ft0.scale_t;
        let uls_fp = ft0.uls << 16;
        let ult_fp = ft0.ult << 16;

        let mut i = 0usize;
        while i < span_len {
            let chunk = (span_len - i).min(16);
            let cf = chunk as f32;
            sw += dsw_dx * cf;
            tw += dtw_dx * cf;
            iw += diw_dx * cf;
            let w_end = if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
            let s_next = sw * w_end * ft0.scale_s;
            let t_next = tw * w_end * ft0.scale_t;
            let inv_c = 65536.0 / cf;
            let mut s_fp = (s_cur * 65536.0) as i32 - uls_fp;
            let mut t_fp = (t_cur * 65536.0) as i32 - ult_fp;
            let ds_fp = ((s_next - s_cur) * inv_c) as i32;
            let dt_fp = ((t_next - t_cur) * inv_c) as i32;

            let end_i = i + chunk;
            while i < end_i {
                if !z_cmp || (z <= z_row[i] + z_decal_bias) {
                    let s_idx = Self::wrap_coord_s(ft0, s_fp >> 16);
                    let t_idx = Self::wrap_coord_t(ft0, t_fp >> 16);
                    let t0_col = Self::sample_tmem_coord(tmem, ft0, s_idx, t_idx, tlut, tlut_ia16);
                    let sh = [
                        (r_fp >> 16).max(0).min(255),
                        (g_fp >> 16).max(0).min(255),
                        (b_fp >> 16).max(0).min(255),
                        (a_fp >> 16).max(0).min(255),
                    ];
                    let col = Self::eval_combiner_fast(cd, t0_col, [255; 4], sh);
                    if (!alpha_cmp || col[3] >= bl_thresh) && (!cvg_alpha || col[3] != 0) {
                        if z_upd { z_row[i] = z; }
                        px_row[i] = (col[0] as u32)
                            | ((col[1] as u32) << 8)
                            | ((col[2] as u32) << 16)
                            | 0xFF00_0000;
                    }
                }
                z += dz_dx;
                r_fp = r_fp.wrapping_add(dr_fp);
                g_fp = g_fp.wrapping_add(dg_fp);
                b_fp = b_fp.wrapping_add(db_fp);
                a_fp = a_fp.wrapping_add(da_fp);
                s_fp = s_fp.wrapping_add(ds_fp);
                t_fp = t_fp.wrapping_add(dt_fp);
                i += 1;
            }
            s_cur = s_next;
            t_cur = t_next;
        }
    }
    fn tri_span_general(
        tmem: &[u8; 4096],
        ft0: &FastTile,
        ft1: &FastTile,
        cd: &CombDecoded,
        px_row: &mut [u32],
        z_row: &mut [f32],
        mut z: f32,
        dz_dx: f32,
        mut rgba: [f32; 4],
        drgba: [f32; 4],
        mut sw: f32,
        mut tw: f32,
        mut iw: f32,
        dsw_dx: f32,
        dtw_dx: f32,
        diw_dx: f32,
        sample_t0: bool,
        sample_t1: bool,
        z_cmp: bool,
        z_upd: bool,
        z_decal_bias: f32,
        simple_opaque: bool,
        oml: u32,
        fog_c: [u8; 4],
        bl_c: [u8; 4],
        tlut: bool,
        tlut_ia16: bool,
    ) {
        let span_len = px_row.len();
        let alpha_cmp = (oml & 1) != 0;
        let cvg_alpha = (oml & (1 << 12)) != 0;
        let bl_thresh = bl_c[3];
        let do_tex = sample_t0 || sample_t1;
        let w0_rec = if do_tex && iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
        let mut s_cur = sw * w0_rec;
        let mut t_cur = tw * w0_rec;

        let mut i = 0usize;
        while i < span_len {
            let chunk = (span_len - i).min(16);
            let cf = chunk as f32;
            let (s_next, t_next, ds, dt) = if do_tex {
                sw += dsw_dx * cf;
                tw += dtw_dx * cf;
                iw += diw_dx * cf;
                let w_end = if iw.abs() > 1e-9 { 1.0 / iw } else { 1.0 };
                let sn = sw * w_end;
                let tn = tw * w_end;
                let inv_c = 1.0 / cf;
                (sn, tn, (sn - s_cur) * inv_c, (tn - t_cur) * inv_c)
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };

            let end_i = i + chunk;
            while i < end_i {
                if !z_cmp || (z <= z_row[i] + z_decal_bias) {
                    let sh = [
                        (rgba[0] as i32).max(0).min(255),
                        (rgba[1] as i32).max(0).min(255),
                        (rgba[2] as i32).max(0).min(255),
                        (rgba[3] as i32).max(0).min(255),
                    ];
                    let t0_col = if sample_t0 {
                        Self::sample_tmem(tmem, ft0, s_cur, t_cur, tlut, tlut_ia16)
                    } else {
                        [255; 4]
                    };
                    let t1_col = if sample_t1 {
                        Self::sample_tmem(tmem, ft1, s_cur, t_cur, tlut, tlut_ia16)
                    } else {
                        [255; 4]
                    };
                    let col = Self::eval_combiner_fast(cd, t0_col, t1_col, sh);
                    if (!alpha_cmp || col[3] >= bl_thresh) && (!cvg_alpha || col[3] != 0) {
                        if z_upd { z_row[i] = z; }
                        if simple_opaque {
                            px_row[i] = (col[0] as u32)
                                | ((col[1] as u32) << 8)
                                | ((col[2] as u32) << 16)
                                | 0xFF00_0000;
                        } else if let Some(out) = Self::blend_pixel(oml, fog_c, bl_c, px_row[i], col, sh[3] as u8, cd.two_cycle) {
                            px_row[i] = out;
                        }
                    }
                }
                z += dz_dx;
                rgba[0] += drgba[0];
                rgba[1] += drgba[1];
                rgba[2] += drgba[2];
                rgba[3] += drgba[3];
                s_cur += ds;
                t_cur += dt;
                i += 1;
            }
            s_cur = s_next;
            t_cur = t_next;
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
        if self.cimg_addr == self.zimg_addr && self.zimg_addr != 0 {
            return;
        }
        let cd = self.decode_combine();
        if self.cimg_offscreen {
            self.draw_tri_offscreen(v0, v1, v2, &cd, rdram);
            return;
        }

        if self.slots[self.active_slot].width == 0 {
            self.select_color_slot(self.cimg_addr, self.cimg_width);
        }

        let scale_f = self.scale as f32;
        let x0 = v0.x * scale_f;
        let y0 = v0.y * scale_f;
        let x1 = v1.x * scale_f;
        let y1 = v1.y * scale_f;
        let x2 = v2.x * scale_f;
        let y2 = v2.y * scale_f;

        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if area.abs() < 1e-4 {
            return;
        }
        let abs_inv_area = 1.0 / area.abs();

        let fb_w = self.slots[self.active_slot].width as i32;
        let fb_h = self.slots[self.active_slot].height as i32;
        let min_x = (x0.min(x1).min(x2).floor() as i32).max((self.sc_x0 * scale_f).floor() as i32).max(0);
        let max_x = (x0.max(x1).max(x2).ceil() as i32).min((self.sc_x1 * scale_f).ceil() as i32).min(fb_w);
        let min_y = (y0.min(y1).min(y2).floor() as i32).max((self.sc_y0 * scale_f).floor() as i32).max(0);
        let max_y = (y0.max(y1).max(y2).ceil() as i32).min((self.sc_y1 * scale_f).ceil() as i32).min(fb_h);
        if min_x >= max_x || min_y >= max_y {
            return;
        }

        let sw0 = v0.s * v0.inv_w;
        let tw0 = v0.t * v0.inv_w;
        let sw1 = v1.s * v1.inv_w;
        let tw1 = v1.t * v1.inv_w;
        let sw2 = v2.s * v2.inv_w;
        let tw2 = v2.t * v2.inv_w;

        let oml = self.other_mode_l;
        let z_cmp = z_test || ((oml & (1 << 4)) != 0);
        let z_upd = (z_update || ((oml & (1 << 5)) != 0)) && (((oml >> 10) & 3) < 2);
        let z_decal_bias = if ((oml >> 10) & 3) == 3 { 0.0005f32 } else { 0.0f32 };
        let alpha_cmp = (oml & 1) != 0;
        let cvg_alpha = (oml & (1 << 12)) != 0;
        let force_bl = (oml & (1 << 14)) != 0;
        let bl_thresh = self.blend_color[3];
        let has_fog = cd.two_cycle && {
            let m0 = (oml >> 22) & 3;
            let p0 = (oml >> 30) & 3;
            let a0 = (oml >> 26) & 3;
            (p0 == 2 || m0 == 2) && (a0 == 1 || a0 == 2)
        };
        let simple_opaque = !force_bl && !has_fog;

        let sample_t0 = textured && cd.uses_t0;
        let sample_t1 = textured && cd.uses_t1;
        let ft0 = self.prep_tile(tile);
        let ft1 = self.prep_tile((tile + 1) & 7);
        let tlut = self.tlut_enabled();
        let tlut_ia16 = self.tlut_is_ia16();
        let fog_c = self.fog_color;
        let bl_c = self.blend_color;
        let slot_idx = self.active_slot;
        self.slots[slot_idx].dirty_frame = self.frame_seq;
        let tmem = &self.tmem;
        let pixels = &mut self.slots[slot_idx].pixels;
        let zbuf = &mut self.zbuf;

        let sign = if area > 0.0 { 1.0f32 } else { -1.0f32 };
        let e0_a = (y1 - y2) * sign;
        let e0_b = (x2 - x1) * sign;
        let e1_a = (y2 - y0) * sign;
        let e1_b = (x0 - x2) * sign;
        let e2_a = (y0 - y1) * sign;
        let e2_b = (x1 - x0) * sign;

        let db0_dx = e0_a * abs_inv_area;
        let db1_dx = e1_a * abs_inv_area;
        let db2_dx = e2_a * abs_inv_area;

        let dz_dx = db0_dx * v0.z + db1_dx * v1.z + db2_dx * v2.z;
        let drgba = [
            db0_dx * v0.r + db1_dx * v1.r + db2_dx * v2.r,
            db0_dx * v0.g + db1_dx * v1.g + db2_dx * v2.g,
            db0_dx * v0.b + db1_dx * v1.b + db2_dx * v2.b,
            db0_dx * v0.a + db1_dx * v1.a + db2_dx * v2.a,
        ];
        let dsw_dx = db0_dx * sw0 + db1_dx * sw1 + db2_dx * sw2;
        let dtw_dx = db0_dx * tw0 + db1_dx * tw1 + db2_dx * tw2;
        let diw_dx = db0_dx * v0.inv_w + db1_dx * v1.inv_w + db2_dx * v2.inv_w;

        let untex_fast = !sample_t0 && !sample_t1 && simple_opaque && !alpha_cmp && !cvg_alpha;
        let tex0_opaque = sample_t0 && !sample_t1 && simple_opaque;

        let mut py = min_y;
        while py < max_y {
            let fy = py as f32 + 0.5;
            let mut xl_f = min_x as f32 + 0.5;
            let mut xr_f = (max_x - 1) as f32 + 0.5;

            let c0 = (fy - y1) * e0_b - x1 * e0_a;
            let c1 = (fy - y2) * e1_b - x2 * e1_a;
            let c2 = (fy - y0) * e2_b - x0 * e2_a;

            let mut skip = false;
            if e0_a > 1e-6 {
                let bnd = -c0 / e0_a;
                if bnd > xl_f { xl_f = bnd; }
            } else if e0_a < -1e-6 {
                let bnd = -c0 / e0_a;
                if bnd < xr_f { xr_f = bnd; }
            } else if c0 < 0.0 {
                skip = true;
            }
            if !skip {
                if e1_a > 1e-6 {
                    let bnd = -c1 / e1_a;
                    if bnd > xl_f { xl_f = bnd; }
                } else if e1_a < -1e-6 {
                    let bnd = -c1 / e1_a;
                    if bnd < xr_f { xr_f = bnd; }
                } else if c1 < 0.0 {
                    skip = true;
                }
            }
            if !skip {
                if e2_a > 1e-6 {
                    let bnd = -c2 / e2_a;
                    if bnd > xl_f { xl_f = bnd; }
                } else if e2_a < -1e-6 {
                    let bnd = -c2 / e2_a;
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

                    let z = b0 * v0.z + b1 * v1.z + b2 * v2.z;
                    let rgba = [
                        b0 * v0.r + b1 * v1.r + b2 * v2.r,
                        b0 * v0.g + b1 * v1.g + b2 * v2.g,
                        b0 * v0.b + b1 * v1.b + b2 * v2.b,
                        b0 * v0.a + b1 * v1.a + b2 * v2.a,
                    ];
                    let row = (py as usize) * (fb_w as usize);
                    let xs = x_start as usize;
                    let xe = x_end as usize;
                    let px_row = &mut pixels[row + xs..row + xe];
                    let z_row = &mut zbuf[row + xs..row + xe];

                    if untex_fast {
                        Self::tri_span_untex(
                            &cd, px_row, z_row, z, dz_dx,
                            rgba[0], rgba[1], rgba[2], rgba[3],
                            drgba[0], drgba[1], drgba[2], drgba[3],
                            z_cmp, z_upd, z_decal_bias,
                        );
                    } else if tex0_opaque {
                        let sw = b0 * sw0 + b1 * sw1 + b2 * sw2;
                        let tw = b0 * tw0 + b1 * tw1 + b2 * tw2;
                        let iw = b0 * v0.inv_w + b1 * v1.inv_w + b2 * v2.inv_w;
                        Self::tri_span_tex0(
                            tmem, &ft0, &cd, px_row, z_row, z, dz_dx, rgba, drgba,
                            sw, tw, iw, dsw_dx, dtw_dx, diw_dx,
                            z_cmp, z_upd, z_decal_bias, alpha_cmp, cvg_alpha, bl_thresh, tlut, tlut_ia16,
                        );
                    } else {
                        let sw = b0 * sw0 + b1 * sw1 + b2 * sw2;
                        let tw = b0 * tw0 + b1 * tw1 + b2 * tw2;
                        let iw = b0 * v0.inv_w + b1 * v1.inv_w + b2 * v2.inv_w;
                        Self::tri_span_general(
                            tmem, &ft0, &ft1, &cd, px_row, z_row, z, dz_dx, rgba, drgba,
                            sw, tw, iw, dsw_dx, dtw_dx, diw_dx,
                            sample_t0, sample_t1, z_cmp, z_upd, z_decal_bias, simple_opaque,
                            oml, fog_c, bl_c, tlut, tlut_ia16,
                        );
                    }
                }
            }
            py += 1;
        }
    }
}
