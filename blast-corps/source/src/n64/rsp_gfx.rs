// Authentic N64 Fast3D (`RSP SW Version: 2.0D, 04-01-96`) HLE Graphics RSP.
// Executes exact retail Blast Corps display lists with GamePKG compile-time SIMD
// (`simd_f32x4_*`) matrix/vertex transforms, near-plane clipping, lighting,
// reflection mapping (LookAt), and fog, feeding the high-resolution RDP rasterizer.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;
use crate::n64::rdp::{Rdp, ScreenVert};
use crate::n64::read_be32;

const GEO_ZBUFFER: u32 = 0x0000_0001;
const GEO_CULL_FRONT: u32 = 0x0000_1000;
const GEO_CULL_BACK: u32 = 0x0000_2000;
const GEO_FOG: u32 = 0x0001_0000;
const GEO_LIGHTING: u32 = 0x0002_0000;
const GEO_TEXTURE_GEN: u32 = 0x0004_0000;
const GEO_TEXTURE_GEN_LINEAR: u32 = 0x0008_0000;

pub struct RspVertex {
    pub cx: f32,
    pub cy: f32,
    pub cz: f32,
    pub cw: f32,
    pub sx: f32,
    pub sy: f32,
    pub sz: f32,
    pub inv_w: f32,
    pub near_ok: bool,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub s: f32,
    pub t: f32,
}

impl RspVertex {
    pub const fn new() -> RspVertex {
        RspVertex {
            cx: 0.0, cy: 0.0, cz: 0.0, cw: 1.0,
            sx: 0.0, sy: 0.0, sz: 0.0, inv_w: 1.0, near_ok: false,
            r: 255.0, g: 255.0, b: 255.0, a: 255.0,
            s: 0.0, t: 0.0,
        }
    }
}

pub struct RspLight {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
}

impl RspLight {
    pub const fn new() -> RspLight {
        RspLight { r: 0.0, g: 0.0, b: 0.0, dx: 0.0, dy: 0.0, dz: 1.0 }
    }
}

const IDENTITY: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

// Row-vector N64 matrix multiply: out = a * b, using GamePKG compile-time SIMD f32x4!
fn mat4_mul(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    let mut i = 0usize;
    while i < 4 {
        let a0 = [a[i][0]; 4];
        let a1 = [a[i][1]; 4];
        let a2 = [a[i][2]; 4];
        let a3 = [a[i][3]; 4];
        let p0 = gamepkg::simd_f32x4_mul(a0, b[0]);
        let p1 = gamepkg::simd_f32x4_mul_add(a1, b[1], p0);
        let p2 = gamepkg::simd_f32x4_mul_add(a2, b[2], p1);
        out[i] = gamepkg::simd_f32x4_mul_add(a3, b[3], p2);
        i += 1;
    }
    out
}

// Row-vector transform: v_out = [x, y, z, 1] * m, using GamePKG SIMD f32x4!
fn vec4_mul_mat4(x: f32, y: f32, z: f32, m: &[[f32; 4]; 4]) -> [f32; 4] {
    let p0 = gamepkg::simd_f32x4_mul([x; 4], m[0]);
    let p1 = gamepkg::simd_f32x4_mul_add([y; 4], m[1], p0);
    let p2 = gamepkg::simd_f32x4_mul_add([z; 4], m[2], p1);
    gamepkg::simd_f32x4_add(p2, m[3])
}

pub struct RspGfx {
    pub segments: [u32; 16],
    pub proj: [[f32; 4]; 4],
    pub mv_stack: [[[f32; 4]; 4]; 18],
    pub mv_top: usize,
    pub mvp: [[f32; 4]; 4],
    pub mvp_dirty: bool,

    pub vbuf: [RspVertex; 32],
    pub geometry_mode: u32,

    pub vp_sx: f32,
    pub vp_sy: f32,
    pub vp_sz: f32,
    pub vp_tx: f32,
    pub vp_ty: f32,
    pub vp_tz: f32,

    pub tex_on: bool,
    pub tex_tile: usize,
    pub tex_scale_s: f32,
    pub tex_scale_t: f32,

    pub lights: [RspLight; 10],
    pub num_lights: usize,
    pub lookat_x: [f32; 3],
    pub lookat_y: [f32; 3],

    pub fog_mul: f32,
    pub fog_off: f32,

    pub rdp_half_1: u32,
    pub rdp_half_2: u32,
}

impl RspGfx {
    pub fn new() -> RspGfx {
        RspGfx {
            segments: [0u32; 16],
            proj: IDENTITY,
            mv_stack: [IDENTITY; 18],
            mv_top: 0,
            mvp: IDENTITY,
            mvp_dirty: true,
            vbuf: [
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
                RspVertex::new(), RspVertex::new(), RspVertex::new(), RspVertex::new(),
            ],
            geometry_mode: 0,
            vp_sx: 160.0,
            vp_sy: 120.0,
            vp_sz: 511.0,
            vp_tx: 160.0,
            vp_ty: 120.0,
            vp_tz: 511.0,
            tex_on: false,
            tex_tile: 0,
            tex_scale_s: 1.0,
            tex_scale_t: 1.0,
            lights: [
                RspLight::new(), RspLight::new(), RspLight::new(), RspLight::new(),
                RspLight::new(), RspLight::new(), RspLight::new(), RspLight::new(),
                RspLight::new(), RspLight::new(),
            ],
            num_lights: 0,
            lookat_x: [1.0, 0.0, 0.0],
            lookat_y: [0.0, 1.0, 0.0],
            fog_mul: 1.0,
            fog_off: 0.0,
            rdp_half_1: 0,
            rdp_half_2: 0,
        }
    }
    fn seg_to_phys(&self, addr: u32) -> u32 {
        let seg = ((addr >> 24) & 0xF) as usize;
        (self.segments[seg].wrapping_add(addr & 0x00FF_FFFF)) & 0x007F_FFFF
    }

    fn load_n64_mat4(rdram: &[u8], phys: u32) -> [[f32; 4]; 4] {
        let base = (phys & 0x007F_FFF8) as usize;
        let mut m = IDENTITY;
        if base + 64 > rdram.len() {
            return m;
        }
        let mut r = 0usize;
        while r < 4 {
            let mut c = 0usize;
            while c < 4 {
                let idx = (r * 4 + c) * 2;
                let int_part = i16::from_be_bytes([rdram[base + idx], rdram[base + idx + 1]]) as i32;
                let frac_part = u16::from_be_bytes([rdram[base + 32 + idx], rdram[base + 32 + idx + 1]]) as u32;
                let fixed = ((int_part as u32) << 16) | frac_part;
                m[r][c] = (fixed as i32) as f32 * (1.0 / 65536.0);
                c += 1;
            }
            r += 1;
        }
        m
    }
    fn exec_mtx(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        let flags = (w0 >> 16) & 0xFF;
        let is_proj = (flags & 1) != 0;
        let is_load = (flags & 2) != 0;
        let is_push = (flags & 4) != 0;
        let phys = self.seg_to_phys(w1);
        let m = Self::load_n64_mat4(rdram, phys);
        if is_proj {
            if is_load {
                self.proj = m;
            } else {
                self.proj = mat4_mul(&m, &self.proj);
            }
        } else {
            if is_push && self.mv_top + 1 < 18 {
                self.mv_stack[self.mv_top + 1] = self.mv_stack[self.mv_top];
                self.mv_top += 1;
            }
            if is_load {
                self.mv_stack[self.mv_top] = m;
            } else {
                self.mv_stack[self.mv_top] = mat4_mul(&m, &self.mv_stack[self.mv_top]);
            }
        }
        self.mvp_dirty = true;
    }
    fn exec_movemem(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        let ty = (w0 >> 16) & 0xFF;
        let phys = self.seg_to_phys(w1) as usize;
        match ty {
            0x80 => {
                if phys + 16 <= rdram.len() {
                    self.vp_sx = i16::from_be_bytes([rdram[phys], rdram[phys + 1]]) as f32 * 0.25;
                    self.vp_sy = i16::from_be_bytes([rdram[phys + 2], rdram[phys + 3]]) as f32 * 0.25;
                    self.vp_sz = i16::from_be_bytes([rdram[phys + 4], rdram[phys + 5]]) as f32 * 0.25;
                    self.vp_tx = i16::from_be_bytes([rdram[phys + 8], rdram[phys + 9]]) as f32 * 0.25;
                    self.vp_ty = i16::from_be_bytes([rdram[phys + 10], rdram[phys + 11]]) as f32 * 0.25;
                    self.vp_tz = i16::from_be_bytes([rdram[phys + 12], rdram[phys + 13]]) as f32 * 0.25;
                }
            }
            0x82 => {
                if phys + 12 <= rdram.len() {
                    let x = rdram[phys + 8] as i8 as f32;
                    let y = rdram[phys + 9] as i8 as f32;
                    let z = rdram[phys + 10] as i8 as f32;
                    let len = (x * x + y * y + z * z).sqrt().max(1e-5);
                    self.lookat_y = [x / len, y / len, z / len];
                }
            }
            0x84 => {
                if phys + 12 <= rdram.len() {
                    let x = rdram[phys + 8] as i8 as f32;
                    let y = rdram[phys + 9] as i8 as f32;
                    let z = rdram[phys + 10] as i8 as f32;
                    let len = (x * x + y * y + z * z).sqrt().max(1e-5);
                    self.lookat_x = [x / len, y / len, z / len];
                }
            }
            0x86 | 0x88 | 0x8A | 0x8C | 0x8E | 0x90 | 0x92 | 0x94 => {
                let lidx = ((ty - 0x86) >> 1) as usize;
                if lidx < 10 && phys + 12 <= rdram.len() {
                    let r = rdram[phys] as f32;
                    let g = rdram[phys + 1] as f32;
                    let b = rdram[phys + 2] as f32;
                    let dx = rdram[phys + 8] as i8 as f32;
                    let dy = rdram[phys + 9] as i8 as f32;
                    let dz = rdram[phys + 10] as i8 as f32;
                    let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-5);
                    self.lights[lidx] = RspLight {
                        r, g, b,
                        dx: dx / len,
                        dy: dy / len,
                        dz: dz / len,
                    };
                }
            }
            _ => {}
        }
    }
    fn exec_moveword(&mut self, w0: u32, w1: u32) {
        let idx = w0 & 0xFF;
        let off = (w0 >> 8) & 0xFFFF;
        match idx {
            0x02 => {
                let raw = w1.wrapping_sub(0x8000_0000) / 32;
                self.num_lights = raw.saturating_sub(1).min(8) as usize;
            }
            0x06 => {
                let seg = ((off >> 2) & 0xF) as usize;
                self.segments[seg] = w1 & 0x00FF_FFFF;
            }
            0x08 => {
                self.fog_mul = ((w1 >> 16) as i16) as f32;
                self.fog_off = ((w1 & 0xFFFF) as i16) as f32;
            }
            0x0A => {
                let lidx = (off / 32) as usize;
                if lidx < 10 && (off & 0x1F) == 0 {
                    self.lights[lidx].r = ((w1 >> 24) & 0xFF) as f32;
                    self.lights[lidx].g = ((w1 >> 16) & 0xFF) as f32;
                    self.lights[lidx].b = ((w1 >> 8) & 0xFF) as f32;
                }
            }
            _ => {}
        }
    }
    fn exec_texrect(&mut self, cmd: u8, w0: u32, w1: u32, pc: &mut u32, rdram: &mut [u8], rdp: &mut Rdp) {
        let flip = cmd == 0xE5;
        let xh = ((w0 >> 12) & 0xFFF) as f32 * 0.25;
        let yh = (w0 & 0xFFF) as f32 * 0.25;
        let tile = ((w1 >> 24) & 7) as usize;
        let xl = ((w1 >> 12) & 0xFFF) as f32 * 0.25;
        let yl = (w1 & 0xFFF) as f32 * 0.25;

        let mut st_word = self.rdp_half_1;
        let mut dd_word = self.rdp_half_2;
        let p_next = *pc as usize;
        if p_next + 16 <= rdram.len() {
            let nw0 = read_be32(rdram, p_next);
            let nw1 = read_be32(rdram, p_next + 4);
            let nw2 = read_be32(rdram, p_next + 8);
            let nw3 = read_be32(rdram, p_next + 12);
            let op1 = nw0 >> 24;
            let op2 = nw2 >> 24;
            if (op1 == 0xB4 || op1 == 0xB3 || op1 == 0xE1) && (op2 == 0xB3 || op2 == 0xB2 || op2 == 0xF1) {
                st_word = nw1;
                dd_word = nw3;
                *pc = pc.wrapping_add(16);
            }
        }
        let s0 = ((st_word >> 16) as i16) as f32 * (1.0 / 32.0);
        let t0 = ((st_word & 0xFFFF) as i16) as f32 * (1.0 / 32.0);
        let dsdx = ((dd_word >> 16) as i16) as f32 * (1.0 / 1024.0);
        let dtdy = ((dd_word & 0xFFFF) as i16) as f32 * (1.0 / 1024.0);
        rdp.tex_rect(xl, yl, xh, yh, tile, s0, t0, dsdx, dtdy, flip, rdram);
    }

    pub fn run_task(&mut self, data_ptr: u32, _data_size: u32, rdram: &mut [u8], rdp: &mut Rdp) {
        self.mv_top = 0;
        self.mv_stack[0] = IDENTITY;
        self.proj = IDENTITY;
        self.mvp = IDENTITY;
        self.mvp_dirty = true;
        self.geometry_mode = 0;
        self.tex_on = false;
        self.tex_tile = 0;
        self.tex_scale_s = 1.0;
        self.tex_scale_t = 1.0;
        self.num_lights = 0;
        rdp.frame_seq += 1;

        let mut dl_stack = [0u32; 20];
        let mut dl_sp = 0usize;
        let mut pc = data_ptr & 0x007F_FFF8;
        let mut guard = 0u32;

        while guard < 250_000 {
            guard += 1;
            let p = pc as usize;
            if p + 8 > rdram.len() {
                break;
            }
            let w0 = read_be32(rdram, p);
            let w1 = read_be32(rdram, p + 4);
            pc = pc.wrapping_add(8);

            let cmd = (w0 >> 24) as u8;
            match cmd {
                0x00 | 0xBE | 0xE6 | 0xE7 | 0xE8 | 0xE9 => {}
                0x01 => self.exec_mtx(w0, w1, rdram),
                0x03 => self.exec_movemem(w0, w1, rdram),
                0x04 => {
                    let count = (((w0 >> 20) & 0xF) + 1) as usize;
                    let v0 = ((w0 >> 16) & 0xF) as usize;
                    let phys = self.seg_to_phys(w1) as usize;
                    self.load_vertices(rdram, phys, v0, count);
                }
                0x06 => {
                    let push = ((w0 >> 16) & 0xFF) == 0;
                    if push && dl_sp < dl_stack.len() {
                        dl_stack[dl_sp] = pc;
                        dl_sp += 1;
                    }
                    pc = self.seg_to_phys(w1);
                }
                0xB2 | 0xB3 => self.rdp_half_2 = w1,
                0xB4 => self.rdp_half_1 = w1,
                0xB6 => self.geometry_mode &= !w1,
                0xB7 => self.geometry_mode |= w1,
                0xB8 => {
                    if dl_sp == 0 {
                        break;
                    }
                    dl_sp -= 1;
                    pc = dl_stack[dl_sp];
                }
                0xB9 => {
                    let shift = (w0 >> 8) & 0xFF;
                    let len = w0 & 0xFF;
                    let mask = if len >= 32 { u32::MAX } else { ((1u32 << len) - 1) << shift };
                    rdp.other_mode_l = (rdp.other_mode_l & !mask) | (w1 & mask);
                }
                0xBA => {
                    let shift = (w0 >> 8) & 0xFF;
                    let len = w0 & 0xFF;
                    let mask = if len >= 32 { u32::MAX } else { ((1u32 << len) - 1) << shift };
                    rdp.other_mode_h = (rdp.other_mode_h & !mask) | (w1 & mask);
                }
                0xBB => {
                    self.tex_tile = ((w0 >> 8) & 7) as usize;
                    self.tex_on = (w0 & 0xFF) != 0;
                    let sc_s = (w1 >> 16) & 0xFFFF;
                    let sc_t = w1 & 0xFFFF;
                    self.tex_scale_s = if sc_s == 0xFFFF { 1.0 } else { (sc_s as f32) / 65536.0 };
                    self.tex_scale_t = if sc_t == 0xFFFF { 1.0 } else { (sc_t as f32) / 65536.0 };
                }
                0xBC => self.exec_moveword(w0, w1),
                0xBD => {
                    if self.mv_top > 0 {
                        self.mv_top -= 1;
                        self.mvp_dirty = true;
                    }
                }
                0xBF => {
                    let i0 = (((w1 >> 16) & 0xFF) / 10) as usize;
                    let i1 = (((w1 >> 8) & 0xFF) / 10) as usize;
                    let i2 = ((w1 & 0xFF) / 10) as usize;
                    if i0 < 32 && i1 < 32 && i2 < 32 {
                        self.emit_triangle(i0, i1, i2, rdp, rdram);
                    }
                }
                0xE4 | 0xE5 => self.exec_texrect(cmd, w0, w1, &mut pc, rdram, rdp),
                0xED => rdp.set_scissor(w0, w1),
                0xEF => {
                    rdp.other_mode_h = w0 & 0x00FF_FFFF;
                    rdp.other_mode_l = w1;
                }
                0xF0 => rdp.load_tlut(w0, w1, rdram),
                0xF2 => rdp.set_tile_size(w0, w1),
                0xF3 => rdp.load_block(w0, w1, rdram),
                0xF4 => rdp.load_tile(w0, w1, rdram),
                0xF5 => rdp.set_tile(w0, w1),
                0xF6 => {
                    let xh = ((w0 >> 12) & 0xFFF) as f32 * 0.25;
                    let yh = (w0 & 0xFFF) as f32 * 0.25;
                    let xl = ((w1 >> 12) & 0xFFF) as f32 * 0.25;
                    let yl = (w1 & 0xFFF) as f32 * 0.25;
                    rdp.fill_rect(xl, yl, xh, yh, rdram);
                }
                0xF7 => rdp.fill_color = w1,
                0xF8 => {
                    rdp.fog_color = [(w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, w1 as u8];
                }
                0xF9 => {
                    rdp.blend_color = [(w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, w1 as u8];
                }
                0xFA => {
                    rdp.prim_lod_frac = (w0 & 0xFF) as u8;
                    rdp.prim_color = [(w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, w1 as u8];
                }
                0xFB => {
                    rdp.env_color = [(w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, w1 as u8];
                }
                0xFC => {
                    rdp.combine_hi = w0 & 0x00FF_FFFF;
                    rdp.combine_lo = w1;
                }
                0xFD => {
                    let phys = self.seg_to_phys(w1);
                    rdp.set_timg(w0, phys);
                }
                0xFE => {
                    let phys = self.seg_to_phys(w1);
                    rdp.set_zimg(phys);
                }
                0xFF => {
                    // G_SETCIMG
                    let phys = self.seg_to_phys(w1);
                    rdp.set_cimg(w0, phys);
                }
                _ => {}
            }
        }
    }

    fn load_vertices(&mut self, rdram: &[u8], phys: usize, v0: usize, count: usize) {
        if self.mvp_dirty {
            self.mvp = mat4_mul(&self.mv_stack[self.mv_top], &self.proj);
            self.mvp_dirty = false;
        }
        let mv = &self.mv_stack[self.mv_top];
        let mvp = &self.mvp;
        let lighting = (self.geometry_mode & GEO_LIGHTING) != 0;
        let tex_gen = (self.geometry_mode & GEO_TEXTURE_GEN) != 0;
        let tex_gen_lin = (self.geometry_mode & GEO_TEXTURE_GEN_LINEAR) != 0;
        let fog = (self.geometry_mode & GEO_FOG) != 0;

        let mut i = 0usize;
        while i < count {
            let dst = v0 + i;
            let off = phys + i * 16;
            if dst >= 32 || off + 16 > rdram.len() {
                break;
            }
            let x = i16::from_be_bytes([rdram[off], rdram[off + 1]]) as f32;
            let y = i16::from_be_bytes([rdram[off + 2], rdram[off + 3]]) as f32;
            let z = i16::from_be_bytes([rdram[off + 4], rdram[off + 5]]) as f32;
            let s_raw = i16::from_be_bytes([rdram[off + 8], rdram[off + 9]]) as f32;
            let t_raw = i16::from_be_bytes([rdram[off + 10], rdram[off + 11]]) as f32;
            let c0 = rdram[off + 12];
            let c1 = rdram[off + 13];
            let c2 = rdram[off + 14];
            let c3 = rdram[off + 15];

            let clip = vec4_mul_mat4(x, y, z, mvp);
            let mut s = s_raw * self.tex_scale_s * (1.0 / 32.0);
            let mut t = t_raw * self.tex_scale_t * (1.0 / 32.0);

            let (r, g, b, mut a) = if lighting {
                let nx = (c0 as i8) as f32;
                let ny = (c1 as i8) as f32;
                let nz = (c2 as i8) as f32;
                let tx = nx * mv[0][0] + ny * mv[1][0] + nz * mv[2][0];
                let ty = nx * mv[0][1] + ny * mv[1][1] + nz * mv[2][1];
                let tz = nx * mv[0][2] + ny * mv[1][2] + nz * mv[2][2];
                let nlen = (tx * tx + ty * ty + tz * tz).sqrt();
                let (ux, uy, uz) = if nlen > 1e-5 {
                    (tx / nlen, ty / nlen, tz / nlen)
                } else {
                    (0.0, 0.0, 1.0)
                };

                // Ambient light is lights[num_lights]
                let amb = &self.lights[self.num_lights.min(9)];
                let mut lr = amb.r;
                let mut lg = amb.g;
                let mut lb = amb.b;
                let mut li = 0usize;
                while li < self.num_lights {
                    let l = &self.lights[li];
                    let dot = ux * l.dx + uy * l.dy + uz * l.dz;
                    if dot > 0.0 {
                        lr += l.r * dot;
                        lg += l.g * dot;
                        lb += l.b * dot;
                    }
                    li += 1;
                }

                if tex_gen {
                    let dx = ux * self.lookat_x[0] + uy * self.lookat_x[1] + uz * self.lookat_x[2];
                    let dy = ux * self.lookat_y[0] + uy * self.lookat_y[1] + uz * self.lookat_y[2];
                    let (u_n, v_n) = if tex_gen_lin {
                        (
                            dx.max(-1.0).min(1.0).acos() * 0.31830988f32,
                            dy.max(-1.0).min(1.0).acos() * 0.31830988f32,
                        )
                    } else {
                        ((dx + 1.0) * 0.5, (dy + 1.0) * 0.5)
                    };
                    // Convert normalized spherical coords into texels using texture scale
                    s = u_n * self.tex_scale_s * 1024.0;
                    t = v_n * self.tex_scale_t * 1024.0;
                }
                (lr.min(255.0), lg.min(255.0), lb.min(255.0), c3 as f32)
            } else {
                (c0 as f32, c1 as f32, c2 as f32, c3 as f32)
            };

            if fog && clip[3] > 1e-4 {
                let ndc_z = (clip[2] / clip[3]).max(-1.0).min(1.0);
                a = (ndc_z * self.fog_mul + self.fog_off).max(0.0).min(255.0);
            }

            let near_ok = (clip[2] + clip[3]) >= 0.0 && clip[3] >= 0.01;
            let (sx, sy, sz, inv_w) = if near_ok {
                let iw = 1.0 / clip[3];
                let px = self.vp_tx + (clip[0] * iw) * self.vp_sx;
                let py = self.vp_ty - (clip[1] * iw) * self.vp_sy;
                let pz = ((self.vp_tz + (clip[2] * iw) * self.vp_sz) * (1.0 / 1023.0)).max(0.0).min(1.0);
                (px, py, pz, iw)
            } else {
                (0.0, 0.0, 0.0, 1.0)
            };

            self.vbuf[dst] = RspVertex {
                cx: clip[0],
                cy: clip[1],
                cz: clip[2],
                cw: clip[3],
                sx,
                sy,
                sz,
                inv_w,
                near_ok,
                r,
                g,
                b,
                a,
                s,
                t,
            };
            i += 1;
        }
    }

    fn emit_triangle(&self, i0: usize, i1: usize, i2: usize, rdp: &mut Rdp, rdram: &mut [u8]) {
        let a = &self.vbuf[i0];
        let b = &self.vbuf[i1];
        let c = &self.vbuf[i2];

        // Trivial clip-space rejection
        if (a.cw <= 0.0 && b.cw <= 0.0 && c.cw <= 0.0)
            || (a.cx < -a.cw && b.cx < -b.cw && c.cx < -c.cw)
            || (a.cx > a.cw && b.cx > b.cw && c.cx > c.cw)
            || (a.cy < -a.cw && b.cy < -b.cw && c.cy < -c.cw)
            || (a.cy > a.cw && b.cy > b.cw && c.cy > c.cw)
            || (a.cz > a.cw && b.cz > b.cw && c.cz > c.cw)
        {
            return;
        }

        // Fast path: 98%+ of triangles are completely in front of the near plane!
        // Skip polygon allocation/clipping and reuse pre-projected screen coords directly.
        if a.near_ok && b.near_ok && c.near_ok {
            let cull_front = (self.geometry_mode & GEO_CULL_FRONT) != 0;
            let cull_back = (self.geometry_mode & GEO_CULL_BACK) != 0;
            let cross = (b.sx - a.sx) * (c.sy - a.sy) - (b.sy - a.sy) * (c.sx - a.sx);
            let culled = if cull_back && cull_front {
                true
            } else if cull_back {
                cross >= 0.0
            } else if cull_front {
                cross <= 0.0
            } else {
                false
            };
            if !culled {
                let z_en = (self.geometry_mode & GEO_ZBUFFER) != 0;
                let s0 = ScreenVert { x: a.sx, y: a.sy, z: a.sz, inv_w: a.inv_w, r: a.r, g: a.g, b: a.b, a: a.a, s: a.s, t: a.t };
                let s1 = ScreenVert { x: b.sx, y: b.sy, z: b.sz, inv_w: b.inv_w, r: b.r, g: b.g, b: b.b, a: b.a, s: b.s, t: b.t };
                let s2 = ScreenVert { x: c.sx, y: c.sy, z: c.sz, inv_w: c.inv_w, r: c.r, g: c.g, b: c.b, a: c.a, s: c.s, t: c.t };
                rdp.draw_triangle(&s0, &s1, &s2, self.tex_tile, self.tex_on, z_en, z_en, rdram);
            }
            return;
        }

        // Clip against near plane (cz + cw >= 0 AND cw >= 0.01) so vertices behind camera never explode
        let mut poly: [RspVertex; 6] = [
            RspVertex::new(), RspVertex::new(), RspVertex::new(),
            RspVertex::new(), RspVertex::new(), RspVertex::new(),
        ];
        let mut n_poly = 0usize;
        let input = [a, b, c];
        let mut idx = 0usize;
        while idx < 3 {
            let cur = input[idx];
            let nxt = input[(idx + 1) % 3];
            let d_cur = cur.cz + cur.cw;
            let d_nxt = nxt.cz + nxt.cw;
            let in_cur = d_cur >= 0.0 && cur.cw >= 0.01;
            let in_nxt = d_nxt >= 0.0 && nxt.cw >= 0.01;

            if in_cur {
                poly[n_poly] = copy_vert(cur);
                n_poly += 1;
            }
            if in_cur != in_nxt {
                let denom = d_cur - d_nxt;
                let t = if denom.abs() > 1e-6 {
                    (d_cur / denom).max(0.0).min(1.0)
                } else {
                    0.5
                };
                poly[n_poly] = lerp_vert(cur, nxt, t);
                if poly[n_poly].cw < 0.01 {
                    poly[n_poly].cw = 0.01;
                }
                n_poly += 1;
            }
            idx += 1;
        }
        if n_poly < 3 {
            return;
        }

        let cull_front = (self.geometry_mode & GEO_CULL_FRONT) != 0;
        let cull_back = (self.geometry_mode & GEO_CULL_BACK) != 0;
        let z_en = (self.geometry_mode & GEO_ZBUFFER) != 0;

        let s0 = self.project(&poly[0]);
        let mut fan = 1usize;
        while fan + 1 < n_poly {
            let s1 = self.project(&poly[fan]);
            let s2 = self.project(&poly[fan + 1]);

            // Screen-space winding area (y-down screen coords: CCW in N64 clip space has area < 0 or > 0 depending on vp_sy)
            let cross = (s1.x - s0.x) * (s2.y - s0.y) - (s1.y - s0.y) * (s2.x - s0.x);
            let culled = if cull_back && cull_front {
                true
            } else if cull_back {
                cross >= 0.0
            } else if cull_front {
                cross <= 0.0
            } else {
                false
            };

            if !culled {
                rdp.draw_triangle(&s0, &s1, &s2, self.tex_tile, self.tex_on, z_en, z_en, rdram);
            }
            fan += 1;
        }
    }
    fn project(&self, v: &RspVertex) -> ScreenVert {
        let inv_w = if v.cw.abs() > 1e-6 { 1.0 / v.cw } else { 1.0 };
        let sx = self.vp_tx + (v.cx * inv_w) * self.vp_sx;
        let sy = self.vp_ty - (v.cy * inv_w) * self.vp_sy;
        let sz = ((self.vp_tz + (v.cz * inv_w) * self.vp_sz) / 1023.0).max(0.0).min(1.0);
        ScreenVert {
            x: sx,
            y: sy,
            z: sz,
            inv_w,
            r: v.r,
            g: v.g,
            b: v.b,
            a: v.a,
            s: v.s,
            t: v.t,
        }
    }
}
fn copy_vert(v: &RspVertex) -> RspVertex {
    RspVertex {
        cx: v.cx, cy: v.cy, cz: v.cz, cw: v.cw,
        sx: v.sx, sy: v.sy, sz: v.sz, inv_w: v.inv_w, near_ok: v.near_ok,
        r: v.r, g: v.g, b: v.b, a: v.a,
        s: v.s, t: v.t,
    }
}
fn lerp_vert(a: &RspVertex, b: &RspVertex, t: f32) -> RspVertex {
    let inv = 1.0 - t;
    RspVertex {
        cx: a.cx * inv + b.cx * t,
        cy: a.cy * inv + b.cy * t,
        cz: a.cz * inv + b.cz * t,
        cw: a.cw * inv + b.cw * t,
        sx: 0.0, sy: 0.0, sz: 0.0, inv_w: 1.0, near_ok: false,
        r: a.r * inv + b.r * t,
        g: a.g * inv + b.g * t,
        b: a.b * inv + b.b * t,
        a: a.a * inv + b.a * t,
        s: a.s * inv + b.s * t,
        t: a.t * inv + b.t * t,
    }
}
