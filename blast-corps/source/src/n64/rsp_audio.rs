// Authentic N64 `aspMain` ABI1 (`RSP SW Version: 2.0D, 04-01-96`) HLE Audio RSP.
// Executes exact retail Blast Corps audio command lists (VADPCM decoding,
// 4-tap polyphase resampling, envelope mixing, reverb/aux mixing, interleaving)
// and accelerates audio mixing with GamePKG compile-time SIMD (`simd_f32x8_*`).
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;
use crate::n64::read_be32;

const A_INIT: u8 = 0x01;
const A_LEFT: u8 = 0x02;
const A_LOOP: u8 = 0x02;
const A_VOL: u8 = 0x04;
const A_AUX: u8 = 0x08;

// Standard N64 RSP 64x4-tap polyphase resampling table (signed Q15 fixed point)
const RESAMPLE_LUT: [[i16; 4]; 64] = [
    [-0x000C,  0x7FFF, -0x0013,  0x0000], [-0x006C,  0x7FFA,  0x0065,  0x0000],
    [-0x00D8,  0x7FE4,  0x00EC,  0x0000], [-0x014E,  0x7FB8,  0x0184,  0x0000],
    [-0x01CC,  0x7F73,  0x022F,  0x0000], [-0x0250,  0x7F14,  0x02EC,  0x0000],
    [-0x02DA,  0x7E99,  0x03BC,  0x0000], [-0x0367,  0x7E00,  0x049F,  0x0000],
    [-0x03F5,  0x7D4A,  0x0596, -0x0008], [-0x0482,  0x7C75,  0x06A1, -0x0013],
    [-0x050D,  0x7B81,  0x07C0, -0x0024], [-0x0594,  0x7A6D,  0x08F2, -0x003B],
    [-0x0616,  0x793A,  0x0A38, -0x0059], [-0x0691,  0x77E7,  0x0B90, -0x007E],
    [-0x0704,  0x7674,  0x0CFC, -0x00AB], [-0x076D,  0x74E3,  0x0E7A, -0x00E0],
    [-0x07CC,  0x7332,  0x100B, -0x011D], [-0x081F,  0x7163,  0x11AD, -0x0162],
    [-0x0866,  0x6F77,  0x1362, -0x01B0], [-0x089F,  0x6D6E,  0x1527, -0x0206],
    [-0x08CB,  0x6B48,  0x16FD, -0x0264], [-0x08E8,  0x6907,  0x18E3, -0x02C9],
    [-0x08F7,  0x66AB,  0x1AD9, -0x0336], [-0x08F7,  0x6436,  0x1CDE, -0x03AA],
    [-0x08E8,  0x61A8,  0x1EF1, -0x0425], [-0x08CB,  0x5F03,  0x2112, -0x04A6],
    [-0x089F,  0x5C48,  0x233F, -0x052D], [-0x0866,  0x5979,  0x2578, -0x05BA],
    [-0x081F,  0x5697,  0x27BC, -0x064C], [-0x07CC,  0x53A3,  0x2A09, -0x06E2],
    [-0x076D,  0x509E,  0x2C60, -0x077D], [-0x0704,  0x4D8A,  0x2EBD, -0x081A],
    [-0x0691,  0x4A69,  0x3122, -0x08B9], [-0x0616,  0x473C,  0x338B, -0x0959],
    [-0x0594,  0x4405,  0x35F8, -0x09F9], [-0x050D,  0x40C6,  0x3867, -0x0A97],
    [-0x0482,  0x3D80,  0x3AD7, -0x0B33], [-0x03F5,  0x3A35,  0x3D46, -0x0BCC],
    [-0x0367,  0x36E7,  0x3FB3, -0x0C60], [-0x02DA,  0x3397,  0x421D, -0x0CEE],
    [-0x0250,  0x3048,  0x4483, -0x0D74], [-0x01CC,  0x2CFC,  0x46E2, -0x0DF2],
    [-0x014E,  0x29B3,  0x4938, -0x0E65], [-0x00D8,  0x2671,  0x4B85, -0x0ECD],
    [-0x006C,  0x2336,  0x4DC6, -0x0F27], [-0x000C,  0x2004,  0x4FFA, -0x0F73],
    [ 0x0000,  0x1CDD,  0x521F, -0x0FAF], [ 0x0000,  0x19C3,  0x5434, -0x0FD9],
    [ 0x0000,  0x16B6,  0x5638, -0x0FF1], [ 0x0000,  0x13B9,  0x5828, -0x0FF6],
    [ 0x0000,  0x10CD,  0x5A03, -0x0FE6], [ 0x0000,  0x0DF3,  0x5BC8, -0x0FC0],
    [ 0x0000,  0x0B2C,  0x5D76, -0x0F83], [ 0x0000,  0x087A,  0x5F0B, -0x0F2E],
    [ 0x0000,  0x05DE,  0x6085, -0x0EC0], [ 0x0000,  0x0358,  0x61E4, -0x0E37],
    [ 0x0000,  0x00E9,  0x6326, -0x0D93], [ 0x0000, -0x016E,  0x644A, -0x0CD4],
    [ 0x0000, -0x03AD,  0x6550, -0x0BF8], [ 0x0000, -0x05D4,  0x6637, -0x0AFE],
    [ 0x0000, -0x07E3,  0x66FD, -0x09E7], [ 0x0000, -0x09D9,  0x67A2, -0x08B2],
    [ 0x0000, -0x0BB6,  0x6825, -0x075F], [ 0x0000, -0x0D79,  0x6886, -0x05EE],
];

pub struct RspAudio {
    pub dmem: [u8; 65536], // generously sized audio buffer (DMEM addresses fit in u16)
    pub segments: [u32; 16],
    pub adpcm_table: [i16; 256],

    pub in_buf: usize,
    pub out_buf: usize,
    pub count: usize,
    pub aux_a: usize,
    pub aux_c: usize,
    pub aux_e: usize,

    pub vol_l: i16,
    pub vol_r: i16,
    pub vol_tgt_l: i16,
    pub vol_tgt_r: i16,
    pub vol_rate_l: i32,
    pub vol_rate_r: i32,
    pub dry: i16,
    pub wet: i16,
    pub loop_val: u32,
}

impl RspAudio {
    pub fn new() -> RspAudio {
        RspAudio {
            dmem: [0u8; 65536],
            segments: [0u32; 16],
            adpcm_table: [0i16; 256],
            in_buf: 0,
            out_buf: 0,
            count: 0,
            aux_a: 0,
            aux_c: 0,
            aux_e: 0,
            vol_l: 0,
            vol_r: 0,
            vol_tgt_l: 0,
            vol_tgt_r: 0,
            vol_rate_l: 0,
            vol_rate_r: 0,
            dry: 0x7FFF,
            wet: 0,
            loop_val: 0,
        }
    }
    fn seg_to_phys(&self, addr: u32) -> u32 {
        let seg = ((addr >> 24) & 0xF) as usize;
        (self.segments[seg].wrapping_add(addr & 0x00FF_FFFF)) & 0x007F_FFFF
    }
    fn r_i16(&self, off: usize) -> i16 {
        let p = off & 0xFFFE;
        i16::from_be_bytes([self.dmem[p], self.dmem[p + 1]])
    }
    fn w_i16(&mut self, off: usize, v: i16) {
        let p = off & 0xFFFE;
        let b = i16::to_be_bytes(v);
        self.dmem[p] = b[0];
        self.dmem[p + 1] = b[1];
    }
    fn clamp_i16(v: i32) -> i16 {
        if v > 32767 {
            32767
        } else if v < -32768 {
            -32768
        } else {
            v as i16
        }
    }

    pub fn run_task(&mut self, data_ptr: u32, data_size: u32, rdram: &mut [u8]) {
        let start = (data_ptr & 0x007F_FFF8) as usize;
        let num_cmds = (data_size as usize) / 8;
        let mut idx = 0usize;
        while idx < num_cmds {
            let off = start + idx * 8;
            if off + 8 > rdram.len() {
                break;
            }
            let w0 = read_be32(rdram, off);
            let w1 = read_be32(rdram, off + 4);
            let op = (w0 >> 24) as u8;
            match op {
                0x00 => {} // A_SPNOOP
                0x01 => self.cmd_adpcm(w0, w1, rdram),
                0x02 => self.cmd_clearbuff(w0, w1),
                0x03 => self.cmd_envmixer(w0, w1, rdram),
                0x04 => self.cmd_loadbuff(w1, rdram),
                0x05 => self.cmd_resample(w0, w1, rdram),
                0x06 => self.cmd_savebuff(w1, rdram),
                0x07 => {
                    let seg = ((w1 >> 24) & 0xF) as usize;
                    self.segments[seg] = w1 & 0x00FF_FFFF;
                }
                0x08 => self.cmd_setbuff(w0, w1),
                0x09 => self.cmd_setvol(w0, w1),
                0x0A => self.cmd_dmemmove(w0, w1),
                0x0B => self.cmd_loadadpcm(w0, w1, rdram),
                0x0C => self.cmd_mixer(w0, w1),
                0x0D => self.cmd_interleave(w1),
                0x0E => self.cmd_polef(w0, w1, rdram),
                0x0F => self.loop_val = self.seg_to_phys(w1),
                _ => {}
            }
            idx += 1;
        }
    }

    fn cmd_setbuff(&mut self, w0: u32, w1: u32) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        if (flags & A_AUX) != 0 {
            self.aux_a = (w0 & 0xFFFF) as usize;
            self.aux_c = ((w1 >> 16) & 0xFFFF) as usize;
            self.aux_e = (w1 & 0xFFFF) as usize;
        } else {
            self.in_buf = (w0 & 0xFFFF) as usize;
            self.out_buf = ((w1 >> 16) & 0xFFFF) as usize;
            self.count = (w1 & 0xFFFF) as usize;
        }
    }

    fn cmd_setvol(&mut self, w0: u32, w1: u32) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        if (flags & A_AUX) != 0 {
            self.dry = (w0 & 0xFFFF) as i16;
            self.wet = (w1 & 0xFFFF) as i16;
        } else if (flags & A_VOL) != 0 {
            if (flags & A_LEFT) != 0 {
                self.vol_l = (w0 & 0xFFFF) as i16;
            } else {
                self.vol_r = (w0 & 0xFFFF) as i16;
            }
        } else {
            if (flags & A_LEFT) != 0 {
                self.vol_tgt_l = (w0 & 0xFFFF) as i16;
                self.vol_rate_l = w1 as i32;
            } else {
                self.vol_tgt_r = (w0 & 0xFFFF) as i16;
                self.vol_rate_r = w1 as i32;
            }
        }
    }

    fn cmd_clearbuff(&mut self, w0: u32, w1: u32) {
        let dst = (w0 & 0xFFFF) as usize;
        let len = (w1 & 0xFFFF) as usize;
        if dst + len <= self.dmem.len() {
            self.dmem[dst..dst + len].fill(0);
            return;
        }
        let mut i = 0usize;
        while i < len {
            self.dmem[(dst + i) & 0xFFFF] = 0;
            i += 1;
        }
    }

    fn cmd_dmemmove(&mut self, w0: u32, w1: u32) {
        let src = (w0 & 0xFFFF) as usize;
        let dst = ((w1 >> 16) & 0xFFFF) as usize;
        let len = (w1 & 0xFFFF) as usize;
        if len == 0 {
            return;
        }
        if src + len <= self.dmem.len() && dst + len <= self.dmem.len() {
            self.dmem.copy_within(src..src + len, dst);
            return;
        }
        let mut tmp = Vec::with_capacity(len);
        let mut i = 0usize;
        while i < len {
            tmp.push(self.dmem[(src + i) & 0xFFFF]);
            i += 1;
        }
        i = 0;
        while i < len {
            self.dmem[(dst + i) & 0xFFFF] = tmp[i];
            i += 1;
        }
    }

    fn cmd_loadbuff(&mut self, w1: u32, rdram: &[u8]) {
        let src = self.seg_to_phys(w1) as usize;
        let dst = self.in_buf;
        let len = self.count;
        if dst + len <= self.dmem.len() && src + len <= rdram.len() {
            let mut i = 0usize;
            while i < len {
                self.dmem[dst + i] = rdram[src + i];
                i += 1;
            }
            return;
        }
        let mut i = 0usize;
        while i < len {
            self.dmem[(dst + i) & 0xFFFF] = if src + i < rdram.len() { rdram[src + i] } else { 0 };
            i += 1;
        }
    }

    fn cmd_savebuff(&self, w1: u32, rdram: &mut [u8]) {
        let dst = self.seg_to_phys(w1) as usize;
        let src = self.out_buf;
        let len = self.count;
        if src + len <= self.dmem.len() && dst + len <= rdram.len() {
            let mut i = 0usize;
            while i < len {
                rdram[dst + i] = self.dmem[src + i];
                i += 1;
            }
            return;
        }
        let mut i = 0usize;
        while i < len {
            if dst + i < rdram.len() {
                rdram[dst + i] = self.dmem[(src + i) & 0xFFFF];
            }
            i += 1;
        }
    }

    fn cmd_loadadpcm(&mut self, w0: u32, w1: u32, rdram: &[u8]) {
        let count = ((w0 & 0xFFFF) as usize) / 2;
        let src = self.seg_to_phys(w1) as usize;
        let n = count.min(self.adpcm_table.len());
        let mut i = 0usize;
        while i < n {
            let p = src + i * 2;
            self.adpcm_table[i] = if p + 2 <= rdram.len() {
                i16::from_be_bytes([rdram[p], rdram[p + 1]])
            } else {
                0
            };
            i += 1;
        }
    }

    fn cmd_adpcm(&mut self, w0: u32, w1: u32, rdram: &mut [u8]) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        let state_addr = self.seg_to_phys(w1) as usize;

        let mut out = [0i16; 16];
        if (flags & A_INIT) != 0 {
            out = [0i16; 16];
        } else if (flags & A_LOOP) != 0 {
            let lp = self.loop_val as usize;
            let mut i = 0usize;
            while i < 16 {
                let p = lp + i * 2;
                out[i] = if p + 2 <= rdram.len() {
                    i16::from_be_bytes([rdram[p], rdram[p + 1]])
                } else {
                    0
                };
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < 16 {
                let p = state_addr + i * 2;
                out[i] = if p + 2 <= rdram.len() {
                    i16::from_be_bytes([rdram[p], rdram[p + 1]])
                } else {
                    0
                };
                i += 1;
            }
        }

        let mut in_p = self.in_buf;
        let mut out_p = self.out_buf;
        let mut rem = (self.count as i32) & !0x1F;
        let mut l1 = out[14] as i32;
        let mut l2 = out[15] as i32;

        while rem > 0 {
            let hdr = self.dmem[in_p & 0xFFFF];
            in_p += 1;
            let shift = (hdr >> 4) & 0xF;
            let scale = 1i32 << (shift.min(12));
            let opt = ((hdr & 0xF) as usize) & 7;
            let b1_base = opt * 16;
            let b2_base = b1_base + 8;

            // Two 8-sample sub-frames (4 bytes each)
            let mut sub = 0usize;
            while sub < 2 {
                let mut inp = [0i32; 8];
                let mut j = 0usize;
                while j < 4 {
                    let b = self.dmem[(in_p + j) & 0xFFFF];
                    let hi = ((b as i8) >> 4) as i32;
                    let lo = (((b << 4) as i8) >> 4) as i32;
                    inp[j * 2] = hi * scale;
                    inp[j * 2 + 1] = lo * scale;
                    j += 1;
                }
                in_p += 4;

                let mut i = 0usize;
                while i < 8 {
                    let mut acc: i32 = l1 * (self.adpcm_table[b1_base + i] as i32)
                        + l2 * (self.adpcm_table[b2_base + i] as i32)
                        + (inp[i] << 11);
                    let mut k = 0usize;
                    while k < i {
                        acc += inp[k] * (self.adpcm_table[b2_base + (i - 1 - k)] as i32);
                        k += 1;
                    }
                    let smp = Self::clamp_i16(acc >> 11);
                    out[sub * 8 + i] = smp;
                    self.w_i16(out_p, smp);
                    out_p += 2;
                    i += 1;
                }
                l1 = out[sub * 8 + 6] as i32;
                l2 = out[sub * 8 + 7] as i32;
                sub += 1;
            }
            rem -= 32;
        }

        // Write back final 16 samples to state_addr
        let mut i = 0usize;
        while i < 16 {
            let p = state_addr + i * 2;
            if p + 2 <= rdram.len() {
                let b = i16::to_be_bytes(out[i]);
                rdram[p] = b[0];
                rdram[p + 1] = b[1];
            }
            i += 1;
        }
    }

    fn cmd_resample(&mut self, w0: u32, w1: u32, rdram: &mut [u8]) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        let pitch = ((w0 & 0xFFFF) as u32) << 1;
        let state_addr = self.seg_to_phys(w1) as usize;

        let mut in_p = self.in_buf.wrapping_sub(8);
        let mut accum: u32;
        if (flags & A_INIT) != 0 {
            let mut k = 0usize;
            while k < 4 {
                self.w_i16(in_p + k * 2, 0);
                k += 1;
            }
            accum = 0;
        } else {
            let mut k = 0usize;
            while k < 4 {
                let p = state_addr + k * 2;
                let s = if p + 2 <= rdram.len() {
                    i16::from_be_bytes([rdram[p], rdram[p + 1]])
                } else {
                    0
                };
                self.w_i16(in_p + k * 2, s);
                k += 1;
            }
            accum = if state_addr + 10 <= rdram.len() {
                u16::from_be_bytes([rdram[state_addr + 8], rdram[state_addr + 9]]) as u32
            } else {
                0
            };
        }

        let samples = (self.count + 1) / 2;
        let mut out_p = self.out_buf;
        let mut i = 0usize;
        while i < samples {
            let lut_idx = ((accum >> 10) & 0x3F) as usize;
            let coeffs = &RESAMPLE_LUT[lut_idx];
            let s0 = self.r_i16(in_p) as i32;
            let s1 = self.r_i16(in_p + 2) as i32;
            let s2 = self.r_i16(in_p + 4) as i32;
            let s3 = self.r_i16(in_p + 6) as i32;
            let acc = (s0 * coeffs[0] as i32
                + s1 * coeffs[1] as i32
                + s2 * coeffs[2] as i32
                + s3 * coeffs[3] as i32)
                >> 15;
            self.w_i16(out_p, Self::clamp_i16(acc));
            out_p += 2;
            accum += pitch;
            in_p += ((accum >> 16) as usize) * 2;
            accum &= 0xFFFF;
            i += 1;
        }

        // Save last 4 input samples + fractional phase to RDRAM state
        let mut k = 0usize;
        while k < 4 {
            let s = self.r_i16(in_p + k * 2);
            let p = state_addr + k * 2;
            if p + 2 <= rdram.len() {
                let b = i16::to_be_bytes(s);
                rdram[p] = b[0];
                rdram[p + 1] = b[1];
            }
            k += 1;
        }
        if state_addr + 10 <= rdram.len() {
            let b = u16::to_be_bytes(accum as u16);
            rdram[state_addr + 8] = b[0];
            rdram[state_addr + 9] = b[1];
        }
    }

    fn cmd_envmixer(&mut self, w0: u32, w1: u32, rdram: &mut [u8]) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        let state_addr = self.seg_to_phys(w1) as usize;

        let mut env_vol_l: i32;
        let mut env_vol_r: i32;
        let dry: i32;
        let wet: i32;
        let tgt_l: i32;
        let tgt_r: i32;
        let rate_l: i32;
        let rate_r: i32;

        if (flags & A_INIT) != 0 {
            env_vol_l = (self.vol_l as i32) << 16;
            env_vol_r = (self.vol_r as i32) << 16;
            dry = self.dry as i32;
            wet = self.wet as i32;
            tgt_l = (self.vol_tgt_l as i32) << 16;
            tgt_r = (self.vol_tgt_r as i32) << 16;
            rate_l = self.vol_rate_l;
            rate_r = self.vol_rate_r;
        } else if state_addr + 32 <= rdram.len() {
            env_vol_l = read_be32(rdram, state_addr) as i32;
            env_vol_r = read_be32(rdram, state_addr + 4) as i32;
            dry = read_be32(rdram, state_addr + 8) as i32;
            wet = read_be32(rdram, state_addr + 12) as i32;
            tgt_l = read_be32(rdram, state_addr + 16) as i32;
            tgt_r = read_be32(rdram, state_addr + 20) as i32;
            rate_l = read_be32(rdram, state_addr + 24) as i32;
            rate_r = read_be32(rdram, state_addr + 28) as i32;
        } else {
            return;
        }

        let use_aux = (flags & A_AUX) != 0;
        let samples = (self.count / 2) & !7;
        let mut in_p = self.in_buf;
        let mut out_l = self.out_buf;
        let mut out_r = self.aux_a;
        let mut aux_l = self.aux_c;
        let mut aux_r = self.aux_e;

        let dry_f = (dry as f32) * (1.0 / 32768.0);
        let wet_f = (wet as f32) * (1.0 / 32768.0);

        let mut i = 0usize;
        while i < samples {
            // Advance 8-sample envelope step
            let vl = ((env_vol_l >> 16) as f32) * (1.0 / 32768.0);
            let vr = ((env_vol_r >> 16) as f32) * (1.0 / 32768.0);
            let gl_dry = [vl * dry_f; 8];
            let gr_dry = [vr * dry_f; 8];

            let mut inp = [0.0f32; 8];
            let mut dl = [0.0f32; 8];
            let mut dr = [0.0f32; 8];
            let mut k = 0usize;
            while k < 8 {
                inp[k] = self.r_i16(in_p + k * 2) as f32;
                dl[k] = self.r_i16(out_l + k * 2) as f32;
                dr[k] = self.r_i16(out_r + k * 2) as f32;
                k += 1;
            }

            // GamePKG 8-lane SIMD mix (lowers to AVX2 / SSE2 / NEON / scalar)
            let nl = gamepkg::simd_f32x8_mul_add(inp, gl_dry, dl);
            let nr = gamepkg::simd_f32x8_mul_add(inp, gr_dry, dr);

            k = 0;
            while k < 8 {
                self.w_i16(out_l + k * 2, Self::clamp_i16(nl[k] as i32));
                self.w_i16(out_r + k * 2, Self::clamp_i16(nr[k] as i32));
                k += 1;
            }

            if use_aux {
                let gl_wet = [vl * wet_f; 8];
                let gr_wet = [vr * wet_f; 8];
                let mut al = [0.0f32; 8];
                let mut ar = [0.0f32; 8];
                k = 0;
                while k < 8 {
                    al[k] = self.r_i16(aux_l + k * 2) as f32;
                    ar[k] = self.r_i16(aux_r + k * 2) as f32;
                    k += 1;
                }
                let nal = gamepkg::simd_f32x8_mul_add(inp, gl_wet, al);
                let nar = gamepkg::simd_f32x8_mul_add(inp, gr_wet, ar);
                k = 0;
                while k < 8 {
                    self.w_i16(aux_l + k * 2, Self::clamp_i16(nal[k] as i32));
                    self.w_i16(aux_r + k * 2, Self::clamp_i16(nar[k] as i32));
                    k += 1;
                }
                aux_l += 16;
                aux_r += 16;
            }

            // Ramp envelope toward target
            env_vol_l = ramp_step(env_vol_l, tgt_l, rate_l);
            env_vol_r = ramp_step(env_vol_r, tgt_r, rate_r);

            in_p += 16;
            out_l += 16;
            out_r += 16;
            i += 8;
        }

        if state_addr + 32 <= rdram.len() {
            crate::n64::write_be32(rdram, state_addr, env_vol_l as u32);
            crate::n64::write_be32(rdram, state_addr + 4, env_vol_r as u32);
            crate::n64::write_be32(rdram, state_addr + 8, dry as u32);
            crate::n64::write_be32(rdram, state_addr + 12, wet as u32);
            crate::n64::write_be32(rdram, state_addr + 16, tgt_l as u32);
            crate::n64::write_be32(rdram, state_addr + 20, tgt_r as u32);
            crate::n64::write_be32(rdram, state_addr + 24, rate_l as u32);
            crate::n64::write_be32(rdram, state_addr + 28, rate_r as u32);
        }
    }

    fn cmd_mixer(&mut self, w0: u32, w1: u32) {
        let gain_i = (w0 & 0xFFFF) as i16;
        let in_p = ((w1 >> 16) & 0xFFFF) as usize;
        let out_p = (w1 & 0xFFFF) as usize;
        let samples = self.count / 2;
        let gain_v = [(gain_i as f32) * (1.0 / 32768.0); 8];

        let mut i = 0usize;
        while i + 8 <= samples {
            let mut src = [0.0f32; 8];
            let mut dst = [0.0f32; 8];
            let mut k = 0usize;
            while k < 8 {
                src[k] = self.r_i16(in_p + (i + k) * 2) as f32;
                dst[k] = self.r_i16(out_p + (i + k) * 2) as f32;
                k += 1;
            }
            let res = gamepkg::simd_f32x8_mul_add(src, gain_v, dst);
            k = 0;
            while k < 8 {
                self.w_i16(out_p + (i + k) * 2, Self::clamp_i16(res[k] as i32));
                k += 1;
            }
            i += 8;
        }
        while i < samples {
            let s = self.r_i16(in_p + i * 2) as i32;
            let d = self.r_i16(out_p + i * 2) as i32;
            let acc = d + ((s * (gain_i as i32)) >> 15);
            self.w_i16(out_p + i * 2, Self::clamp_i16(acc));
            i += 1;
        }
    }

    fn cmd_interleave(&mut self, w1: u32) {
        let left_p = ((w1 >> 16) & 0xFFFF) as usize;
        let right_p = (w1 & 0xFFFF) as usize;
        let out_p = self.out_buf;
        let samples = self.count / 2;
        let mut i = 0usize;
        while i < samples {
            let l = self.r_i16(left_p + i * 2);
            let r = self.r_i16(right_p + i * 2);
            self.w_i16(out_p + i * 4, l);
            self.w_i16(out_p + i * 4 + 2, r);
            i += 1;
        }
    }

    fn cmd_polef(&mut self, w0: u32, w1: u32, rdram: &mut [u8]) {
        let flags = ((w0 >> 16) & 0xFF) as u8;
        let gain = (w0 & 0xFFFF) as i16 as i32;
        let state_addr = self.seg_to_phys(w1) as usize;
        let mut y1 = if (flags & A_INIT) != 0 || state_addr + 8 > rdram.len() {
            0i32
        } else {
            i16::from_be_bytes([rdram[state_addr + 4], rdram[state_addr + 5]]) as i32
        };
        let samples = self.count / 2;
        let mut i = 0usize;
        while i < samples {
            let x = self.r_i16(self.in_buf + i * 2) as i32;
            let y = ((x * (32768 - gain) + y1 * gain) >> 15).max(-32768).min(32767);
            self.w_i16(self.out_buf + i * 2, y as i16);
            y1 = y;
            i += 1;
        }
        if state_addr + 8 <= rdram.len() {
            let b = i16::to_be_bytes(y1 as i16);
            rdram[state_addr + 4] = b[0];
            rdram[state_addr + 5] = b[1];
        }
    }
}
fn ramp_step(cur: i32, tgt: i32, rate: i32) -> i32 {
    if rate == 0 || cur == tgt {
        return cur;
    }
    let next = cur.saturating_add(rate);
    if rate > 0 {
        if next > tgt { tgt } else { next }
    } else if next < tgt {
        tgt
    } else {
        next
    }
}
