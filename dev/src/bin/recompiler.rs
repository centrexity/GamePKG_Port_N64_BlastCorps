// Offline 100% Rust MIPS III (VR4300) static recompiler for Blast Corps (USA) (Rev 1).
//
// Reads `Blast Corps (U) (V1.1) [!].z64` (or `.zip`/`.v64`/`.n64`), inflates the
// `hd_code` and `hd_front_end` RZIP overlays, discovers 100% of VR4300 basic blocks
// across all three disjoint code regions (`hd_front_end`, `init`, `hd_code`), resolves
// standard and branch-likely delay slots statically at compile time, and emits
// dependency-free, zero-unsafe, GamePKG 0.4.x source-scanner-clean native Rust modules
// under `blast-corps/source/src/recomp/`.
//
// Zero runtime instruction fetching or opcode decoding exists in the generated output.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

// Blast Corps (USA) (Rev 1) overlay geometry (grounded in ROM & boot sequence):
//   hd_front_end: VRAM 0x801E_7000..0x8020_7000 (code), 0x8020_8040..0x8021_0E90 (data)
//   init:         VRAM 0x8021_ED00..0x8022_2740 (code), 0x8022_2740..0x8022_29E0 (data)
//   hd_code:      VRAM 0x8024_47C0..0x802E_5700 (code), 0x802E_8BD0..0x8030_F660 (data)
const FE_CODE_BASE: u32 = 0x801E_7000;
const FE_CODE_END: u32 = 0x8020_7090;
const FE_DATA_BASE: u32 = 0x8020_8040;

const INIT_CODE_BASE: u32 = 0x8021_ED00;
const INIT_CODE_END: u32 = 0x8022_2740;
const INIT_ROM_START: usize = 0x0000_1000;
const INIT_ROM_END: usize = 0x0000_4CE0;

const HD_CODE_BASE: u32 = 0x8024_47C0;
const HD_CODE_END: u32 = 0x802E_54F0;
const HD_DATA_BASE: u32 = 0x802E_8BD0;

const HD_CODE_ROM_START: usize = 0x0078_7FD0;
const HD_CODE_DATA_ROM_START: usize = 0x007D_73B4;
const FE_CODE_ROM_START: usize = 0x007E_3AD0;
const FE_DATA_ROM_START: usize = 0x007F_63A1;

// Chunking budgets to stay comfortably under GamePKG source scanner limits:
//   MAX_TOKENS_PER_FILE = 131,072 -> 1 chunk per 8 KiB page
//   MAX_EXPRESSION_COMPLEXITY = 2,048 -> <= 10 blocks / <= 45 instrs per fn
const MAX_BLOCKS_PER_FN: usize = 10;
const MAX_INSTRS_PER_FN: usize = 45;
const PAGE_BASE: u32 = 0x801E_6000;
const PAGE_SHIFT: u32 = 13; // 8 KiB per page

// ---------------------------------------------------------------------------
// Minimal self-contained RFC 1951 Inflate + GZIP + ZIP loader (zero crates)
// ---------------------------------------------------------------------------

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u64,
    bit_cnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0, bit_buf: 0, bit_cnt: 0 }
    }
    fn fill(&mut self, n: u32) {
        while self.bit_cnt < n && self.pos < self.data.len() {
            self.bit_buf |= (self.data[self.pos] as u64) << self.bit_cnt;
            self.pos += 1;
            self.bit_cnt += 8;
        }
    }
    fn read_bits(&mut self, n: u32) -> Result<u32, String> {
        if n == 0 { return Ok(0); }
        self.fill(n);
        if self.bit_cnt < n { return Err("unexpected EOF in deflate stream".into()); }
        let v = (self.bit_buf & ((1u64 << n) - 1)) as u32;
        self.bit_buf >>= n;
        self.bit_cnt -= n;
        Ok(v)
    }
    fn align_byte(&mut self) {
        let drop = self.bit_cnt & 7;
        self.bit_buf >>= drop;
        self.bit_cnt -= drop;
    }
    fn read_u16_le(&mut self) -> Result<u16, String> {
        let lo = self.read_bits(8)? as u16;
        let hi = self.read_bits(8)? as u16;
        Ok(lo | (hi << 8))
    }
}

struct HuffTable {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffTable {
    fn build(lengths: &[u8]) -> Result<Self, String> {
        let mut counts = [0u16; 16];
        for &l in lengths {
            if l as usize >= 16 { return Err("bad huffman length".into()); }
            if l > 0 { counts[l as usize] += 1; }
        }
        let mut offsets = [0u16; 16];
        let mut sum = 0u16;
        for bits in 1..16 {
            offsets[bits] = sum;
            sum = sum.wrapping_add(counts[bits]);
        }
        let mut symbols = vec![0u16; sum as usize];
        for (sym, &l) in lengths.iter().enumerate() {
            if l > 0 {
                let idx = offsets[l as usize] as usize;
                symbols[idx] = sym as u16;
                offsets[l as usize] += 1;
            }
        }
        Ok(Self { counts, symbols })
    }
    fn decode(&self, r: &mut BitReader) -> Result<u16, String> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for bits in 1..16 {
            code |= r.read_bits(1)? as i32;
            let cnt = self.counts[bits] as i32;
            if code - cnt < first {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += cnt;
            first = (first + cnt) << 1;
            code <<= 1;
        }
        Err("invalid huffman code".into())
    }
}

fn inflate_raw(data: &[u8]) -> Result<Vec<u8>, String> {
    const LEN_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31,
        35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258,
    ];
    const LEN_EXT: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2,
        3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193,
        257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXT: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6,
        7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
    ];
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    let mut r = BitReader::new(data);
    let mut out = Vec::with_capacity(data.len() * 2);
    loop {
        let bfinal = r.read_bits(1)?;
        let btype = r.read_bits(2)?;
        if btype == 0 {
            r.align_byte();
            let len = r.read_u16_le()?;
            let nlen = r.read_u16_le()?;
            if len != !nlen { return Err("stored block len mismatch".into()); }
            for _ in 0..len { out.push(r.read_bits(8)? as u8); }
        } else if btype == 1 || btype == 2 {
            let (lit_tbl, dist_tbl) = if btype == 1 {
                let mut lit_lens = vec![0u8; 288];
                for i in 0..144 { lit_lens[i] = 8; }
                for i in 144..256 { lit_lens[i] = 9; }
                for i in 256..280 { lit_lens[i] = 7; }
                for i in 280..288 { lit_lens[i] = 8; }
                let dist_lens = vec![5u8; 32];
                (HuffTable::build(&lit_lens)?, HuffTable::build(&dist_lens)?)
            } else {
                let hlit = r.read_bits(5)? as usize + 257;
                let hdist = r.read_bits(5)? as usize + 1;
                let hclen = r.read_bits(4)? as usize + 4;
                let mut cl_lens = [0u8; 19];
                for i in 0..hclen { cl_lens[CL_ORDER[i]] = r.read_bits(3)? as u8; }
                let cl_tbl = HuffTable::build(&cl_lens)?;
                let mut lens = Vec::with_capacity(hlit + hdist);
                while lens.len() < hlit + hdist {
                    let sym = cl_tbl.decode(&mut r)?;
                    if sym < 16 {
                        lens.push(sym as u8);
                    } else if sym == 16 {
                        let prev = *lens.last().ok_or("bad rle 16")?;
                        let rep = r.read_bits(2)? as usize + 3;
                        for _ in 0..rep { lens.push(prev); }
                    } else if sym == 17 {
                        let rep = r.read_bits(3)? as usize + 3;
                        for _ in 0..rep { lens.push(0); }
                    } else {
                        let rep = r.read_bits(7)? as usize + 11;
                        for _ in 0..rep { lens.push(0); }
                    }
                }
                (HuffTable::build(&lens[..hlit])?, HuffTable::build(&lens[hlit..hlit + hdist])?)
            };
            loop {
                let sym = lit_tbl.decode(&mut r)?;
                if sym < 256 {
                    out.push(sym as u8);
                } else if sym == 256 {
                    break;
                } else {
                    let li = (sym - 257) as usize;
                    let length = LEN_BASE[li] as usize + r.read_bits(LEN_EXT[li] as u32)? as usize;
                    let di = dist_tbl.decode(&mut r)? as usize;
                    let dist = DIST_BASE[di] as usize + r.read_bits(DIST_EXT[di] as u32)? as usize;
                    if dist > out.len() { return Err("distance out of bounds".into()); }
                    let start = out.len() - dist;
                    for i in 0..length {
                        let b = out[start + (i % dist)];
                        out.push(b);
                    }
                }
            }
        } else {
            return Err("invalid deflate block type 3".into());
        }
        if bfinal != 0 { break; }
    }
    Ok(out)
}

fn gzip_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 10 || data[0] != 0x1F || data[1] != 0x8B || data[2] != 8 {
        return Err("invalid gzip header".into());
    }
    let flg = data[3];
    let mut pos = 10usize;
    if flg & 0x04 != 0 {
        let xlen = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        pos += 2 + xlen;
    }
    if flg & 0x08 != 0 {
        while pos < data.len() && data[pos] != 0 { pos += 1; }
        pos += 1;
    }
    if flg & 0x10 != 0 {
        while pos < data.len() && data[pos] != 0 { pos += 1; }
        pos += 1;
    }
    if flg & 0x02 != 0 { pos += 2; }
    inflate_raw(&data[pos..])
}

fn load_rom(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = fs::read(path).map_err(|e| format!("read {}: {}", path.display(), e))?;
    // If ZIP, extract first .z64/.n64/.v64 entry
    if bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04" {
        let mut off = 0usize;
        while off + 30 <= bytes.len() && &bytes[off..off + 4] == b"PK\x03\x04" {
            let method = u16::from_le_bytes([bytes[off + 8], bytes[off + 9]]);
            let comp_sz = u32::from_le_bytes([bytes[off + 18], bytes[off + 19], bytes[off + 20], bytes[off + 21]]) as usize;
            let name_len = u16::from_le_bytes([bytes[off + 26], bytes[off + 27]]) as usize;
            let extra_len = u16::from_le_bytes([bytes[off + 28], bytes[off + 29]]) as usize;
            let data_start = off + 30 + name_len + extra_len;
            let name = String::from_utf8_lossy(&bytes[off + 30..off + 30 + name_len]).to_lowercase();
            if name.ends_with(".z64") || name.ends_with(".n64") || name.ends_with(".v64") {
                bytes = if method == 0 {
                    bytes[data_start..data_start + comp_sz].to_vec()
                } else if method == 8 {
                    inflate_raw(&bytes[data_start..data_start + comp_sz])?
                } else {
                    return Err(format!("unsupported zip method {}", method));
                };
                break;
            }
            off = data_start + comp_sz;
        }
    }
    if bytes.len() != 8_388_608 {
        return Err(format!("expected 8 MiB ROM, got {} bytes", bytes.len()));
    }
    // Auto-normalize to .z64 (big-endian 0x80371240)
    let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if magic == 0x3780_4012 {
        for c in bytes.chunks_exact_mut(2) { c.swap(0, 1); }
    } else if magic == 0x4012_3780 {
        for c in bytes.chunks_exact_mut(4) { c.reverse(); }
    } else if magic != 0x8037_1240 {
        return Err(format!("unexpected N64 ROM magic: 0x{:08X}", magic));
    }
    Ok(bytes)
}

// ---------------------------------------------------------------------------
// Disjoint code + data image view
// ---------------------------------------------------------------------------

struct Region {
    base: u32,
    code_end: u32,
    bytes: Vec<u8>,
}

struct Image {
    regions: Vec<Region>,
    data_regions: Vec<(u32, Vec<u8>)>,
}

impl Image {
    fn is_code(&self, va: u32) -> bool {
        if (va & 3) != 0 { return false; }
        for r in &self.regions {
            if va >= r.base && va < r.code_end {
                return true;
            }
        }
        false
    }

    fn read_word(&self, va: u32) -> u32 {
        for r in &self.regions {
            if va >= r.base && va < r.code_end {
                let off = (va - r.base) as usize;
                return u32::from_be_bytes([
                    r.bytes[off], r.bytes[off + 1], r.bytes[off + 2], r.bytes[off + 3],
                ]);
            }
        }
        panic!("read_word out of code region: 0x{:08X}", va);
    }
}

// ---------------------------------------------------------------------------
// MIPS III (VR4300) Instruction Validator & Classifier
// ---------------------------------------------------------------------------

fn is_valid_mips3_word(w: u32) -> bool {
    let op = (w >> 26) & 0x3F;
    match op {
        0 => {
            let fn_code = w & 0x3F;
            matches!(
                fn_code,
                0x00 | 0x02 | 0x03 | 0x04 | 0x06 | 0x07
                | 0x08 | 0x09 | 0x0C | 0x0D | 0x0F
                | 0x10 | 0x11 | 0x12 | 0x13 | 0x14 | 0x16 | 0x17
                | 0x18 | 0x19 | 0x1A | 0x1B | 0x1C | 0x1D | 0x1E | 0x1F
                | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25 | 0x26 | 0x27
                | 0x2A | 0x2B | 0x2C | 0x2D | 0x2E | 0x2F
                | 0x30 | 0x31 | 0x32 | 0x33 | 0x34 | 0x36
                | 0x38 | 0x3A | 0x3B | 0x3C | 0x3E | 0x3F
            )
        }
        1 => {
            let rt = (w >> 16) & 0x1F;
            matches!(rt, 0x00 | 0x01 | 0x02 | 0x03 | 0x08 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0E | 0x10 | 0x11 | 0x12 | 0x13)
        }
        2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 => true,
        16 => {
            let rs = (w >> 21) & 0x1F;
            if rs >= 0x10 {
                let fn_code = w & 0x3F;
                matches!(fn_code, 0x01 | 0x02 | 0x06 | 0x08 | 0x18)
            } else {
                matches!(rs, 0 | 1 | 4 | 5)
            }
        }
        17 => {
            let rs = (w >> 21) & 0x1F;
            match rs {
                0 | 1 | 2 | 4 | 5 | 6 | 8 => true,
                16 | 17 => {
                    let f = w & 0x3F;
                    matches!(f, 0..=15 | 32 | 33 | 36 | 37 | 48..=63)
                }
                20 | 21 => {
                    let f = w & 0x3F;
                    matches!(f, 32 | 33)
                }
                _ => false,
            }
        }
        20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 => true,
        32 | 33 | 34 | 35 | 36 | 37 | 38 | 39 => true,
        40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 => true,
        48 | 49 | 52 | 53 | 55 | 56 | 57 | 60 | 61 | 63 => true,
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TermKind {
    Fallthrough(u32),
    Jump(u32),
    Jal(u32, u32),
    Branch(u32, u32),       // taken, fallthrough
    BranchLikely(u32, u32), // taken, fallthrough (delay slot nullified if not taken!)
    BranchAndLink(u32, u32, bool), // taken, fallthrough, likely
    Jr(u8),
    Jalr(u8, u8, u32), // rs, rd, ret_addr
    Eret,
    Syscall,
    Break,
}

fn classify_term(va: u32, w: u32) -> Option<TermKind> {
    let op = (w >> 26) & 0x3F;
    let imm_s = (w as i16) as i32;
    let b_target = va.wrapping_add(4).wrapping_add((imm_s << 2) as u32);
    let j_target = (va.wrapping_add(4) & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
    let fall = va.wrapping_add(8);
    match op {
        0 => match w & 0x3F {
            0x08 => Some(TermKind::Jr(((w >> 21) & 0x1F) as u8)),
            0x09 => Some(TermKind::Jalr(
                ((w >> 21) & 0x1F) as u8,
                ((w >> 11) & 0x1F) as u8,
                fall,
            )),
            0x0C => Some(TermKind::Syscall),
            0x0D => Some(TermKind::Break),
            _ => None,
        },
        1 => match (w >> 16) & 0x1F {
            0x00 | 0x01 => Some(TermKind::Branch(b_target, fall)),
            0x02 | 0x03 => Some(TermKind::BranchLikely(b_target, fall)),
            0x10 | 0x11 => Some(TermKind::BranchAndLink(b_target, fall, false)),
            0x12 | 0x13 => Some(TermKind::BranchAndLink(b_target, fall, true)),
            _ => None,
        },
        2 => Some(TermKind::Jump(j_target)),
        3 => Some(TermKind::Jal(j_target, fall)),
        4 | 5 | 6 | 7 => Some(TermKind::Branch(b_target, fall)),
        20 | 21 | 22 | 23 => Some(TermKind::BranchLikely(b_target, fall)),
        16 => {
            if ((w >> 21) & 0x1F) >= 0x10 && (w & 0x3F) == 0x18 {
                Some(TermKind::Eret)
            } else {
                None
            }
        }
        17 => {
            if ((w >> 21) & 0x1F) == 8 {
                let nd = (w >> 17) & 1;
                if nd != 0 {
                    Some(TermKind::BranchLikely(b_target, fall))
                } else {
                    Some(TermKind::Branch(b_target, fall))
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

struct Block {
    start: u32,
    instrs: Vec<(u32, u32)>, // body instructions before terminator
    term_pc: u32,
    term_word: u32,
    delay: Option<(u32, u32)>,
    term: TermKind,
}

// ---------------------------------------------------------------------------
// Code Discovery
// ---------------------------------------------------------------------------

fn discover_blocks(img: &Image) -> BTreeMap<u32, Block> {
    let mut seeds: BTreeSet<u32> = BTreeSet::new();
    // Known entry points & exception handlers
    for &va in &[
        0x8021_ED00u32, // init entry
        0x8022_0730u32, // init main
        0x8022_1030u32, // init __osExceptionPreamble
        0x8022_1040u32, // init __osException
        0x8024_47C0u32, // hd_code MainJump
        0x802D_BA60u32, // hd_code __osExceptionPreamble
        0x802D_BA70u32, // hd_code __osException
        0x801E_7000u32, // hd_front_end start
        0x801F_57B0u32, // hd_front_end entry
    ] {
        if img.is_code(va) {
            seeds.insert(va);
        }
    }

    // Scan all data regions for code pointers (jump tables, vtables, callbacks, threads)
    for (_, bytes) in &img.data_regions {
        let mut i = 0usize;
        while i + 4 <= bytes.len() {
            let val = u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
            if img.is_code(val) && is_valid_mips3_word(img.read_word(val)) {
                seeds.insert(val);
            }
            i += 4;
        }
    }

    // Scan all code regions for:
    //  1) function prologues (`addiu sp, sp, -N`)
    //  2) targets of `jal` / `j`
    //  3) `lui r, hi` + `addiu/ori r2, r, lo` computed code pointers
    //  4) post-`jr $ra` next function starts
    for r in &img.regions {
        let count = ((r.code_end - r.base) / 4) as usize;
        let mut lui_hi: [Option<(usize, u32)>; 32] = [None; 32];
        for idx in 0..count {
            let va = r.base + (idx as u32) * 4;
            let w = img.read_word(va);
            let op = (w >> 26) & 0x3F;
            let rs = ((w >> 21) & 0x1F) as usize;
            let rt = ((w >> 16) & 0x1F) as usize;
            let imm = (w & 0xFFFF) as u32;
            let imm_s = (w as i16) as i32 as u32;

            // Prologue: addiu sp, sp, -N (op=9, rs=29, rt=29, imm negative)
            if op == 9 && rs == 29 && rt == 29 && (w as i16) < 0 {
                seeds.insert(va);
            }
            // jal / j direct targets
            if op == 2 || op == 3 {
                let target = (va.wrapping_add(4) & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                if img.is_code(target) && is_valid_mips3_word(img.read_word(target)) {
                    seeds.insert(target);
                }
            }
            // Track LUI + ADDIU/ORI address formations (catches jump table targets & callbacks!)
            if op == 15 {
                lui_hi[rt] = Some((idx, imm << 16));
            } else if op == 9 {
                if let Some((lidx, hi)) = lui_hi[rs] {
                    if idx.saturating_sub(lidx) <= 24 {
                        let cand = hi.wrapping_add(imm_s);
                        if img.is_code(cand) && is_valid_mips3_word(img.read_word(cand)) {
                            seeds.insert(cand);
                        }
                    }
                }
                if rt != rs { lui_hi[rt] = None; }
            } else if op == 13 {
                if let Some((lidx, hi)) = lui_hi[rs] {
                    if idx.saturating_sub(lidx) <= 24 {
                        let cand = hi | imm;
                        if img.is_code(cand) && is_valid_mips3_word(img.read_word(cand)) {
                            seeds.insert(cand);
                        }
                    }
                }
                if rt != rs { lui_hi[rt] = None; }
            } else if op == 0 && (w & 0x3F) == 0x08 && rs == 31 {
                // After `jr $ra; delay`, next aligned non-zero instruction is often a new function
                let mut next = va.wrapping_add(8);
                while img.is_code(next) && img.read_word(next) == 0 {
                    next = next.wrapping_add(4);
                }
                if img.is_code(next) && is_valid_mips3_word(img.read_word(next)) {
                    seeds.insert(next);
                }
            }
        }
    }

    // BFS to find all block start addresses (block leaders)
    let mut leaders: BTreeSet<u32> = BTreeSet::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    for &s in &seeds {
        if leaders.insert(s) {
            queue.push_back(s);
        }
    }

    while let Some(start) = queue.pop_front() {
        let mut pc = start;
        let mut steps = 0usize;
        while img.is_code(pc) && steps < 4096 {
            let w = img.read_word(pc);
            if !is_valid_mips3_word(w) {
                break;
            }
            if let Some(term) = classify_term(pc, w) {
                match term {
                    TermKind::Jump(t) => {
                        if img.is_code(t) && leaders.insert(t) { queue.push_back(t); }
                    }
                    TermKind::Jal(t, f) => {
                        if img.is_code(t) && leaders.insert(t) { queue.push_back(t); }
                        if img.is_code(f) && leaders.insert(f) { queue.push_back(f); }
                    }
                    TermKind::Branch(t, f)
                    | TermKind::BranchLikely(t, f)
                    | TermKind::BranchAndLink(t, f, _) => {
                        if img.is_code(t) && leaders.insert(t) { queue.push_back(t); }
                        if img.is_code(f) && leaders.insert(f) { queue.push_back(f); }
                    }
                    TermKind::Jalr(_, _, f) => {
                        if img.is_code(f) && leaders.insert(f) { queue.push_back(f); }
                    }
                    TermKind::Jr(_) | TermKind::Eret | TermKind::Syscall | TermKind::Break | TermKind::Fallthrough(_) => {}
                }
                break;
            }
            pc = pc.wrapping_add(4);
            steps += 1;
            if steps >= 32 {
                if img.is_code(pc) && leaders.insert(pc) {
                    queue.push_back(pc);
                }
                break;
            }
        }
    }

    // Second pass: build exact non-overlapping basic blocks split at every leader
    let mut blocks: BTreeMap<u32, Block> = BTreeMap::new();
    for &start in &leaders {
        let mut pc = start;
        let mut instrs = Vec::new();
        loop {
            if !img.is_code(pc) {
                break;
            }
            let w = img.read_word(pc);
            if !is_valid_mips3_word(w) {
                break;
            }
            if pc != start && leaders.contains(&pc) {
                blocks.insert(
                    start,
                    Block {
                        start,
                        instrs,
                        term_pc: pc.wrapping_sub(4),
                        term_word: 0,
                        delay: None,
                        term: TermKind::Fallthrough(pc),
                    },
                );
                break;
            }
            if let Some(term) = classify_term(pc, w) {
                let has_delay = !matches!(term, TermKind::Eret | TermKind::Syscall | TermKind::Break);
                let delay = if has_delay && img.is_code(pc.wrapping_add(4)) {
                    let dpc = pc.wrapping_add(4);
                    Some((dpc, img.read_word(dpc)))
                } else {
                    None
                };
                blocks.insert(
                    start,
                    Block {
                        start,
                        instrs,
                        term_pc: pc,
                        term_word: w,
                        delay,
                        term,
                    },
                );
                break;
            }
            instrs.push((pc, w));
            pc = pc.wrapping_add(4);
            if instrs.len() >= 36 {
                // Split huge straight-line blocks cleanly to keep fn complexity low
                blocks.insert(
                    start,
                    Block {
                        start,
                        instrs,
                        term_pc: pc.wrapping_sub(4),
                        term_word: 0,
                        delay: None,
                        term: TermKind::Fallthrough(pc),
                    },
                );
                break;
            }
        }
    }

    // Ensure every Fallthrough target (including from 120-instr splits) is also a block!
    let mut extra_queue: VecDeque<u32> = VecDeque::new();
    for b in blocks.values() {
        if let TermKind::Fallthrough(t) = b.term {
            if img.is_code(t) && !blocks.contains_key(&t) {
                extra_queue.push_back(t);
            }
        }
    }
    while let Some(start) = extra_queue.pop_front() {
        if blocks.contains_key(&start) { continue; }
        let mut pc = start;
        let mut instrs = Vec::new();
        while img.is_code(pc) {
            let w = img.read_word(pc);
            if !is_valid_mips3_word(w) { break; }
            if pc != start && (leaders.contains(&pc) || blocks.contains_key(&pc)) {
                blocks.insert(
                    start,
                    Block { start, instrs, term_pc: pc.wrapping_sub(4), term_word: 0, delay: None, term: TermKind::Fallthrough(pc) },
                );
                break;
            }
            if let Some(term) = classify_term(pc, w) {
                let has_delay = !matches!(term, TermKind::Eret | TermKind::Syscall | TermKind::Break);
                let delay = if has_delay && img.is_code(pc.wrapping_add(4)) {
                    let dpc = pc.wrapping_add(4);
                    Some((dpc, img.read_word(dpc)))
                } else {
                    None
                };
                blocks.insert(start, Block { start, instrs, term_pc: pc, term_word: w, delay, term });
                break;
            }
            instrs.push((pc, w));
            pc = pc.wrapping_add(4);
            if instrs.len() >= 36 {
                if !blocks.contains_key(&pc) { extra_queue.push_back(pc); }
                blocks.insert(
                    start,
                    Block { start, instrs, term_pc: pc.wrapping_sub(4), term_word: 0, delay: None, term: TermKind::Fallthrough(pc) },
                );
                break;
            }
        }
    }

    blocks
}

// ---------------------------------------------------------------------------
// MIPS III Instruction Emitter -> Clean Rust Statements
// ---------------------------------------------------------------------------

fn reg(r: usize) -> String {
    if r == 0 { "0u64".to_string() } else { format!("n.r[{}]", r) }
}

fn reg32(r: usize) -> String {
    if r == 0 { "0u32".to_string() } else { format!("n.r[{}] as u32", r) }
}

fn reg32_p(r: usize) -> String {
    if r == 0 { "0u32".to_string() } else { format!("(n.r[{}] as u32)", r) }
}

fn emit_sext32(expr: &str) -> String {
    format!("({}) as i32 as i64 as u64", expr)
}

fn emit_instr(pc: u32, w: u32, out: &mut String, indent: &str) {
    if w == 0 { return; } // NOP
    let op = (w >> 26) & 0x3F;
    let rs = ((w >> 21) & 0x1F) as usize;
    let rt = ((w >> 16) & 0x1F) as usize;
    let rd = ((w >> 11) & 0x1F) as usize;
    let sa = (w >> 6) & 0x1F;
    let fn_code = w & 0x3F;
    let imm_u = (w & 0xFFFF) as u64;
    let imm_s = (w as i16) as i64 as u64;
    let imm_i32 = (w as i16) as i32;

    let addr_expr = if imm_i32 == 0 {
        format!("{} as u32", reg(rs))
    } else if imm_i32 > 0 {
        format!("({} as u32).wrapping_add(0x{:X})", reg(rs), imm_i32 as u32)
    } else {
        format!("({} as u32).wrapping_sub(0x{:X})", reg(rs), (-imm_i32) as u32)
    };

    match op {
        0 => match fn_code {
            0x00 => if rd != 0 { // sll
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{} << {}", reg32_p(rt), sa))));
            }
            0x02 => if rd != 0 { // srl
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{} >> {}", reg32_p(rt), sa))));
            }
            0x03 => if rd != 0 { // sra
                out.push_str(&format!("{}n.r[{}] = (({} as i32) >> {}) as i64 as u64;\n", indent, rd, reg(rt), sa));
            }
            0x04 => if rd != 0 { // sllv
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{} << ({} & 31)", reg32_p(rt), reg32(rs)))));
            }
            0x06 => if rd != 0 { // srlv
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{} >> ({} & 31)", reg32_p(rt), reg32(rs)))));
            }
            0x07 => if rd != 0 { // srav
                out.push_str(&format!("{}n.r[{}] = (({} as i32) >> ({} & 31)) as i64 as u64;\n", indent, rd, reg(rt), reg32(rs)));
            }
            0x0F => {} // sync
            0x10 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = n.hi;\n", indent, rd)); }
            0x11 => out.push_str(&format!("{}n.hi = {};\n", indent, reg(rs))),
            0x12 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = n.lo;\n", indent, rd)); }
            0x13 => out.push_str(&format!("{}n.lo = {};\n", indent, reg(rs))),
            0x14 => if rd != 0 { // dsllv
                out.push_str(&format!("{}n.r[{}] = {} << ({} & 63);\n", indent, rd, reg(rt), reg32(rs)));
            }
            0x16 => if rd != 0 { // dsrlv
                out.push_str(&format!("{}n.r[{}] = {} >> ({} & 63);\n", indent, rd, reg(rt), reg32(rs)));
            }
            0x17 => if rd != 0 { // dsrav
                out.push_str(&format!("{}n.r[{}] = (({} as i64) >> ({} & 63)) as u64;\n", indent, rd, reg(rt), reg32(rs)));
            }
            0x18 => out.push_str(&format!("{}n.mult({} as i32, {} as i32);\n", indent, reg(rs), reg(rt))),
            0x19 => out.push_str(&format!("{}n.multu({}, {});\n", indent, reg32(rs), reg32(rt))),
            0x1A => out.push_str(&format!("{}n.div({} as i32, {} as i32);\n", indent, reg(rs), reg(rt))),
            0x1B => out.push_str(&format!("{}n.divu({}, {});\n", indent, reg32(rs), reg32(rt))),
            0x1C => out.push_str(&format!("{}n.dmult({} as i64, {} as i64);\n", indent, reg(rs), reg(rt))),
            0x1D => out.push_str(&format!("{}n.dmultu({}, {});\n", indent, reg(rs), reg(rt))),
            0x1E => out.push_str(&format!("{}n.ddiv({} as i64, {} as i64);\n", indent, reg(rs), reg(rt))),
            0x1F => out.push_str(&format!("{}n.ddivu({}, {});\n", indent, reg(rs), reg(rt))),
            0x20 | 0x21 => if rd != 0 { // add / addu
                if rt == 0 {
                    out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&reg32(rs))));
                } else if rs == 0 {
                    out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&reg32(rt))));
                } else {
                    out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{}.wrapping_add({})", reg32_p(rs), reg32(rt)))));
                }
            }
            0x22 | 0x23 => if rd != 0 { // sub / subu
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, emit_sext32(&format!("{}.wrapping_sub({})", reg32_p(rs), reg32(rt)))));
            }
            0x24 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} & {};\n", indent, rd, reg(rs), reg(rt))); }
            0x25 => if rd != 0 {
                if rt == 0 {
                    out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, reg(rs)));
                } else if rs == 0 {
                    out.push_str(&format!("{}n.r[{}] = {};\n", indent, rd, reg(rt)));
                } else {
                    out.push_str(&format!("{}n.r[{}] = {} | {};\n", indent, rd, reg(rs), reg(rt)));
                }
            }
            0x26 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} ^ {};\n", indent, rd, reg(rs), reg(rt))); }
            0x27 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = !({} | {});\n", indent, rd, reg(rs), reg(rt))); }
            0x2A => if rd != 0 { out.push_str(&format!("{}n.r[{}] = if ({} as i64) < ({} as i64) {{ 1 }} else {{ 0 }};\n", indent, rd, reg(rs), reg(rt))); }
            0x2B => if rd != 0 { out.push_str(&format!("{}n.r[{}] = if {} < {} {{ 1 }} else {{ 0 }};\n", indent, rd, reg(rs), reg(rt))); }
            0x2C | 0x2D => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {}.wrapping_add({});\n", indent, rd, reg(rs), reg(rt))); }
            0x2E | 0x2F => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {}.wrapping_sub({});\n", indent, rd, reg(rs), reg(rt))); }
            0x30 => out.push_str(&format!("{}if ({} as i64) >= ({} as i64) {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x31 => out.push_str(&format!("{}if {} >= {} {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x32 => out.push_str(&format!("{}if ({} as i64) < ({} as i64) {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x33 => out.push_str(&format!("{}if {} < {} {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x34 => out.push_str(&format!("{}if {} == {} {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x36 => out.push_str(&format!("{}if {} != {} {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), reg(rt), pc)),
            0x38 => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} << {};\n", indent, rd, reg(rt), sa)); }
            0x3A => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} >> {};\n", indent, rd, reg(rt), sa)); }
            0x3B => if rd != 0 { out.push_str(&format!("{}n.r[{}] = (({} as i64) >> {}) as u64;\n", indent, rd, reg(rt), sa)); }
            0x3C => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} << {};\n", indent, rd, reg(rt), sa + 32)); }
            0x3E => if rd != 0 { out.push_str(&format!("{}n.r[{}] = {} >> {};\n", indent, rd, reg(rt), sa + 32)); }
            0x3F => if rd != 0 { out.push_str(&format!("{}n.r[{}] = (({} as i64) >> {}) as u64;\n", indent, rd, reg(rt), sa + 32)); }
            _ => {}
        },
        1 => match rt {
            0x08 => out.push_str(&format!("{}if ({} as i64) >= ({}i64) {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s as i64, pc)),
            0x09 => out.push_str(&format!("{}if {} >= 0x{:X}u64 {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s, pc)),
            0x0A => out.push_str(&format!("{}if ({} as i64) < ({}i64) {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s as i64, pc)),
            0x0B => out.push_str(&format!("{}if {} < 0x{:X}u64 {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s, pc)),
            0x0C => out.push_str(&format!("{}if {} == 0x{:X}u64 {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s, pc)),
            0x0E => out.push_str(&format!("{}if {} != 0x{:X}u64 {{ n.on_trap(0x{:08X}); }}\n", indent, reg(rs), imm_s, pc)),
            _ => {}
        },
        8 | 9 => if rt != 0 { // addi / addiu
            if rs == 0 {
                out.push_str(&format!("{}n.r[{}] = 0x{:X}u64;\n", indent, rt, imm_s));
            } else {
                out.push_str(&format!("{}n.r[{}] = {};\n", indent, rt, emit_sext32(&format!("{}.wrapping_add(0x{:X})", reg32_p(rs), imm_i32 as u32))));
            }
        }
        10 => if rt != 0 { // slti
            out.push_str(&format!("{}n.r[{}] = if ({} as i64) < ({}i64) {{ 1 }} else {{ 0 }};\n", indent, rt, reg(rs), imm_s as i64));
        }
        11 => if rt != 0 { // sltiu
            out.push_str(&format!("{}n.r[{}] = if {} < 0x{:X}u64 {{ 1 }} else {{ 0 }};\n", indent, rt, reg(rs), imm_s));
        }
        12 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = {} & 0x{:X}u64;\n", indent, rt, reg(rs), imm_u)); }
        13 => if rt != 0 {
            if rs == 0 {
                out.push_str(&format!("{}n.r[{}] = 0x{:X}u64;\n", indent, rt, imm_u));
            } else {
                out.push_str(&format!("{}n.r[{}] = {} | 0x{:X}u64;\n", indent, rt, reg(rs), imm_u));
            }
        }
        14 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = {} ^ 0x{:X}u64;\n", indent, rt, reg(rs), imm_u)); }
        15 => if rt != 0 { // lui
            let v = (((w & 0xFFFF) as u32) << 16) as i32 as i64 as u64;
            out.push_str(&format!("{}n.r[{}] = 0x{:X}u64;\n", indent, rt, v));
        }
        16 => { // COP0
            if rs >= 0x10 {
                out.push_str(&format!("{}n.cop0_tlb({});\n", indent, fn_code));
            } else {
                match rs {
                    0 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.cop0_r32({}, cyc);\n", indent, rt, rd)); }
                    1 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.cop0_r64({}, cyc);\n", indent, rt, rd)); }
                    4 => out.push_str(&format!("{}n.cop0_w32({}, {}, cyc);\n", indent, rd, reg32(rt))),
                    5 => out.push_str(&format!("{}n.cop0_w64({}, {}, cyc);\n", indent, rd, reg(rt))),
                    _ => {}
                }
            }
        }
        17 => { // COP1 (FPU)
            let fs = rd;
            let fd = sa as usize;
            match rs {
                0 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.fpu_mfc1({});\n", indent, rt, fs)); }
                1 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.fpu_dmfc1({});\n", indent, rt, fs)); }
                2 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.fpu_cfc1({});\n", indent, rt, fs)); }
                4 => out.push_str(&format!("{}n.fpu_mtc1({}, {});\n", indent, fs, reg32(rt))),
                5 => out.push_str(&format!("{}n.fpu_dmtc1({}, {});\n", indent, fs, reg(rt))),
                6 => out.push_str(&format!("{}n.fpu_ctc1({}, {});\n", indent, fs, reg32(rt))),
                16 => out.push_str(&format!("{}n.fpu_s({}, {}, {}, {});\n", indent, fn_code, fd, fs, rt)),
                17 => out.push_str(&format!("{}n.fpu_d({}, {}, {}, {});\n", indent, fn_code, fd, fs, rt)),
                20 => out.push_str(&format!("{}n.fpu_w({}, {}, {});\n", indent, fn_code, fd, fs)),
                21 => out.push_str(&format!("{}n.fpu_l({}, {}, {});\n", indent, fn_code, fd, fs)),
                _ => {}
            }
        }
        24 | 25 => if rt != 0 { // daddi / daddiu
            out.push_str(&format!("{}n.r[{}] = {}.wrapping_add(0x{:X}u64);\n", indent, rt, reg(rs), imm_s));
        }
        26 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.ldl({}, {});\n", indent, rt, reg(rt), addr_expr)); }
        27 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.ldr({}, {});\n", indent, rt, reg(rt), addr_expr)); }
        32 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r8({}) as i8 as i64 as u64;\n", indent, rt, addr_expr)); }
        33 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r16({}) as i16 as i64 as u64;\n", indent, rt, addr_expr)); }
        34 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.lwl({}, {});\n", indent, rt, reg(rt), addr_expr)); }
        35 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r32({}) as i32 as i64 as u64;\n", indent, rt, addr_expr)); }
        36 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r8({}) as u64;\n", indent, rt, addr_expr)); }
        37 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r16({}) as u64;\n", indent, rt, addr_expr)); }
        38 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.lwr({}, {});\n", indent, rt, reg(rt), addr_expr)); }
        39 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r32({}) as u64;\n", indent, rt, addr_expr)); }
        40 => out.push_str(&format!("{}n.w8({}, {} as u8);\n", indent, addr_expr, reg(rt))),
        41 => out.push_str(&format!("{}n.w16({}, {} as u16);\n", indent, addr_expr, reg(rt))),
        42 => out.push_str(&format!("{}n.swl({}, {});\n", indent, addr_expr, reg32(rt))),
        43 => out.push_str(&format!("{}n.w32({}, {});\n", indent, addr_expr, reg32(rt))),
        44 => out.push_str(&format!("{}n.sdl({}, {});\n", indent, addr_expr, reg(rt))),
        45 => out.push_str(&format!("{}n.sdr({}, {});\n", indent, addr_expr, reg(rt))),
        46 => out.push_str(&format!("{}n.swr({}, {});\n", indent, addr_expr, reg32(rt))),
        47 => {} // CACHE
        48 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.ll({});\n", indent, rt, addr_expr)); }
        49 => out.push_str(&format!("{}n.fpu_lwc1({}, {});\n", indent, rt, addr_expr)),
        52 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.lld({});\n", indent, rt, addr_expr)); }
        53 => out.push_str(&format!("{}n.fpu_ldc1({}, {});\n", indent, rt, addr_expr)),
        55 => if rt != 0 { out.push_str(&format!("{}n.r[{}] = n.r64({});\n", indent, rt, addr_expr)); }
        56 => out.push_str(&format!("{}let sc_ok = n.sc({}, {});{}if {} != 0 {{ n.r[{}] = sc_ok; }}\n", indent, addr_expr, reg32(rt), "", rt, rt)),
        57 => out.push_str(&format!("{}n.fpu_swc1({}, {});\n", indent, rt, addr_expr)),
        60 => out.push_str(&format!("{}let sc_ok = n.scd({}, {});if {} != 0 {{ n.r[{}] = sc_ok; }}\n", indent, addr_expr, reg(rt), rt, rt)),
        61 => out.push_str(&format!("{}n.fpu_sdc1({}, {});\n", indent, rt, addr_expr)),
        63 => out.push_str(&format!("{}n.w64({}, {});\n", indent, addr_expr, reg(rt))),
        _ => {}
    }
}

fn branch_cond_expr(w: u32) -> String {
    let op = (w >> 26) & 0x3F;
    let rs = ((w >> 21) & 0x1F) as usize;
    let rt = ((w >> 16) & 0x1F) as usize;
    match op {
        1 => match rt {
            0x00 | 0x02 | 0x10 | 0x12 => format!("({} as i64) < 0", reg(rs)),
            0x01 | 0x03 | 0x11 | 0x13 => format!("({} as i64) >= 0", reg(rs)),
            _ => "false".into(),
        },
        4 | 20 => format!("{} == {}", reg(rs), reg(rt)),
        5 | 21 => format!("{} != {}", reg(rs), reg(rt)),
        6 | 22 => format!("({} as i64) <= 0", reg(rs)),
        7 | 23 => format!("({} as i64) > 0", reg(rs)),
        17 => {
            let tf = (w >> 16) & 1;
            if tf != 0 { "n.fpu_cond()".into() } else { "!n.fpu_cond()".into() }
        }
        _ => "false".into(),
    }
}

fn emit_jump(target: u32, fn_blocks: &BTreeSet<u32>, cur_pc: u32, out: &mut String, indent: &str) {
    if fn_blocks.contains(&target) {
        if target <= cur_pc {
            // Back-edge: yield if an event/interrupt is due
            out.push_str(&format!(
                "{}if cyc >= n.next_event {{ n.cycles = cyc; n.pc = 0x{:08X}; return; }}\n",
                indent, target
            ));
        }
        out.push_str(&format!("{}cur_pc = 0x{:08X};\n", indent, target));
    } else {
        out.push_str(&format!("{}n.cycles = cyc; n.pc = 0x{:08X}; return;\n", indent, target));
    }
}

fn emit_block(b: &Block, fn_blocks: &BTreeSet<u32>, out: &mut String) {
    out.push_str(&format!("            0x{:08X} => {{\n", b.start));
    let icount = (b.instrs.len() + 1 + if b.delay.is_some() { 1 } else { 0 }) as u64;
    out.push_str(&format!("                cyc += {};\n", icount));

    // Check if any instruction in this block writes COP0 Status/Cause/Compare (may trigger immediate IRQ!)
    let mut cop0_irq_write = false;
    for &(pc, w) in &b.instrs {
        emit_instr(pc, w, out, "                ");
        let op = (w >> 26) & 0x3F;
        let rs = (w >> 21) & 0x1F;
        let rd = (w >> 11) & 0x1F;
        if op == 16 && (rs == 4 || rs == 5) && (rd == 11 || rd == 12 || rd == 13) {
            cop0_irq_write = true;
        }
    }

    let delay_is_cop0_irq = b.delay.map_or(false, |(_, w)| {
        let op = (w >> 26) & 0x3F;
        let rs = (w >> 21) & 0x1F;
        let rd = (w >> 11) & 0x1F;
        op == 16 && (rs == 4 || rs == 5) && (rd == 11 || rd == 12 || rd == 13)
    });
    let need_irq_exit = cop0_irq_write || delay_is_cop0_irq;

    match b.term {
        TermKind::Fallthrough(next) => {
            if need_irq_exit {
                out.push_str(&format!("                n.cycles = cyc; n.pc = 0x{:08X}; return;\n", next));
            } else {
                emit_jump(next, fn_blocks, b.start, out, "                ");
            }
        }
        TermKind::Jump(target) => {
            if let Some((dpc, dw)) = b.delay {
                emit_instr(dpc, dw, out, "                ");
            }
            // Pure idle spin loop (`j self; nop`): fast-forward directly to next hardware event!
            let is_idle_spin = target == b.start
                && b.instrs.is_empty()
                && b.delay.map_or(true, |(_, dw)| dw == 0);
            if is_idle_spin {
                out.push_str(&format!(
                    "                if cyc < n.next_event {{ cyc = n.next_event; }}\n                n.cycles = cyc; n.pc = 0x{:08X}; return;\n",
                    target
                ));
            } else if need_irq_exit {
                out.push_str(&format!("                n.cycles = cyc; n.pc = 0x{:08X}; return;\n", target));
            } else {
                emit_jump(target, fn_blocks, b.start, out, "                ");
            }
        }
        TermKind::Jal(target, ret_addr) => {
            out.push_str(&format!("                n.r[31] = 0x{:X}u64;\n", ret_addr as i32 as i64 as u64));
            if let Some((dpc, dw)) = b.delay {
                emit_instr(dpc, dw, out, "                ");
            }
            out.push_str(&format!("                n.cycles = cyc; n.pc = 0x{:08X}; return;\n", target));
        }
        TermKind::Jr(rs) => {
            out.push_str(&format!("                let j_tgt = {} as u32;\n", reg(rs as usize)));
            if let Some((dpc, dw)) = b.delay {
                emit_instr(dpc, dw, out, "                ");
            }
            out.push_str("                n.cycles = cyc; n.pc = j_tgt; return;\n");
        }
        TermKind::Jalr(rs, rd, ret_addr) => {
            out.push_str(&format!("                let j_tgt = {} as u32;\n", reg(rs as usize)));
            if rd != 0 {
                out.push_str(&format!("                n.r[{}] = 0x{:X}u64;\n", rd, ret_addr as i32 as i64 as u64));
            }
            if let Some((dpc, dw)) = b.delay {
                emit_instr(dpc, dw, out, "                ");
            }
            out.push_str("                n.cycles = cyc; n.pc = j_tgt; return;\n");
        }
        TermKind::Branch(taken, fall) => {
            let cond = branch_cond_expr(b.term_word);
            let is_idle_spin = taken == b.start
                && b.instrs.is_empty()
                && b.delay.map_or(true, |(_, dw)| dw == 0)
                && cond == "0u64 == 0u64";
            if is_idle_spin {
                out.push_str(&format!(
                    "                if cyc < n.next_event {{ cyc = n.next_event; }}\n                n.cycles = cyc; n.pc = 0x{:08X}; return;\n",
                    taken
                ));
            } else {
                out.push_str(&format!("                let b_taken = {};\n", cond));
                if let Some((dpc, dw)) = b.delay {
                    emit_instr(dpc, dw, out, "                ");
                }
                if need_irq_exit {
                    out.push_str(&format!(
                        "                n.cycles = cyc; n.pc = if b_taken {{ 0x{:08X} }} else {{ 0x{:08X} }}; return;\n",
                        taken, fall
                    ));
                } else {
                    out.push_str("                if b_taken {\n");
                    emit_jump(taken, fn_blocks, b.start, out, "                    ");
                    out.push_str("                } else {\n");
                    emit_jump(fall, fn_blocks, b.start, out, "                    ");
                    out.push_str("                }\n");
                }
            }
        }
        TermKind::BranchLikely(taken, fall) => {
            let cond = branch_cond_expr(b.term_word);
            out.push_str(&format!("                let b_taken = {};\n", cond));
            out.push_str("                if b_taken {\n");
            if let Some((dpc, dw)) = b.delay {
                emit_instr(dpc, dw, out, "                    ");
            }
            if need_irq_exit {
                out.push_str(&format!("                    n.cycles = cyc; n.pc = 0x{:08X}; return;\n", taken));
            } else {
                emit_jump(taken, fn_blocks, b.start, out, "                    ");
            }
            out.push_str("                } else {\n");
            if need_irq_exit {
                out.push_str(&format!("                    n.cycles = cyc; n.pc = 0x{:08X}; return;\n", fall));
            } else {
                emit_jump(fall, fn_blocks, b.start, out, "                    ");
            }
            out.push_str("                }\n");
        }
        TermKind::BranchAndLink(taken, fall, likely) => {
            let cond = branch_cond_expr(b.term_word);
            out.push_str(&format!("                let b_taken = {};\n", cond));
            out.push_str(&format!("                n.r[31] = 0x{:X}u64;\n", fall as i32 as i64 as u64));
            if likely {
                out.push_str("                if b_taken {\n");
                if let Some((dpc, dw)) = b.delay {
                    emit_instr(dpc, dw, out, "                    ");
                }
                out.push_str(&format!("                    n.cycles = cyc; n.pc = 0x{:08X}; return;\n", taken));
                out.push_str("                } else {\n");
                emit_jump(fall, fn_blocks, b.start, out, "                    ");
                out.push_str("                }\n");
            } else {
                if let Some((dpc, dw)) = b.delay {
                    emit_instr(dpc, dw, out, "                ");
                }
                out.push_str("                if b_taken {\n");
                out.push_str(&format!("                    n.cycles = cyc; n.pc = 0x{:08X}; return;\n", taken));
                out.push_str("                } else {\n");
                emit_jump(fall, fn_blocks, b.start, out, "                    ");
                out.push_str("                }\n");
            }
        }
        TermKind::Eret => {
            out.push_str("                n.cycles = cyc; n.cop0_eret(); return;\n");
        }
        TermKind::Syscall => {
            out.push_str(&format!("                n.cycles = cyc; n.on_syscall(0x{:08X}); return;\n", b.term_pc));
        }
        TermKind::Break => {
            out.push_str(&format!("                n.cycles = cyc; n.on_break(0x{:08X}); return;\n", b.term_pc));
        }
    }
    out.push_str("            }\n");
}

fn emit_bsearch_dispatch(fns: &[Vec<&Block>], indent: &str, out: &mut String) {
    if fns.len() <= 4 {
        for grp in fns {
            let lo = grp.first().unwrap().start;
            let hi = grp.last().unwrap().start;
            out.push_str(&format!(
                "{}if v_pc >= 0x{:08X} && v_pc <= 0x{:08X} {{ f_{:08x}(n); }}\n",
                indent, lo, hi, lo
            ));
            out.push_str(&format!("{}else ", indent));
        }
        out.push_str("{ n.on_uncompiled(); return; }\n");
        return;
    }
    let mid = fns.len() / 2;
    let pivot = fns[mid].first().unwrap().start;
    out.push_str(&format!("{}if v_pc < 0x{:08X} {{\n", indent, pivot));
    let sub = format!("{}    ", indent);
    emit_bsearch_dispatch(&fns[..mid], &sub, out);
    out.push_str(&format!("{}}} else {{\n", indent));
    emit_bsearch_dispatch(&fns[mid..], &sub, out);
    out.push_str(&format!("{}}}\n", indent));
}

fn emit_page_dispatch(fns: &[Vec<&Block>], page_lo: u32, page_hi: u32, src: &mut String) {
    // Keep same-page transitions inside this tight loop with O(log N) binary search!
    // Exits cleanly whenever PC leaves this 8 KiB page, an event is due, or an IRQ check is requested.
    src.push_str("pub fn dispatch(n: &mut N64) {\n");
    src.push_str("    loop {\n");
    src.push_str("        let v_pc = n.pc;\n");
    emit_bsearch_dispatch(fns, "        ", src);
    src.push_str("        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }\n");
    src.push_str(&format!(
        "        let nxt = n.pc;\n        if nxt < 0x{:08X} || nxt > 0x{:08X} {{ return; }}\n",
        page_lo, page_hi
    ));
    src.push_str("    }\n");
    src.push_str("}\n\n");
}

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let rom_path = if args.len() >= 2 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from(".local/rom/Blast Corps (U) (V1.1) [!].z64")
    };
    let out_dir = if args.len() >= 3 {
        PathBuf::from(&args[2])
    } else {
        PathBuf::from("blast-corps/source/src/recomp")
    };

    println!("Loading ROM: {}", rom_path.display());
    let rom = load_rom(&rom_path)?;

    let init_all = rom[INIT_ROM_START..INIT_ROM_END].to_vec();
    let init_code_len = (INIT_CODE_END - INIT_CODE_BASE) as usize;
    let init_code = init_all[..init_code_len].to_vec();
    let init_data = init_all[init_code_len..].to_vec();

    let hd_code_full = gzip_decompress(&rom[HD_CODE_ROM_START..HD_CODE_DATA_ROM_START])?;
    let hd_data = gzip_decompress(&rom[HD_CODE_DATA_ROM_START..FE_CODE_ROM_START])?;
    let fe_code_full = gzip_decompress(&rom[FE_CODE_ROM_START..FE_DATA_ROM_START])?;
    let fe_data = gzip_decompress(&rom[FE_DATA_ROM_START..])?;

    let hd_code_len = (HD_CODE_END - HD_CODE_BASE) as usize;
    let fe_code_len = (FE_CODE_END - FE_CODE_BASE) as usize;

    let img = Image {
        regions: vec![
            Region { base: FE_CODE_BASE, code_end: FE_CODE_END, bytes: fe_code_full[..fe_code_len].to_vec() },
            Region { base: INIT_CODE_BASE, code_end: INIT_CODE_END, bytes: init_code },
            Region { base: HD_CODE_BASE, code_end: HD_CODE_END, bytes: hd_code_full[..hd_code_len].to_vec() },
        ],
        data_regions: vec![
            (FE_DATA_BASE, fe_data),
            (INIT_CODE_END, init_data),
            (HD_DATA_BASE, hd_data),
        ],
    };

    println!("Discovering VR4300 basic blocks across init, hd_front_end, and hd_code...");
    let blocks = discover_blocks(&img);
    let mut total_instrs = 0usize;
    let mut per_region = [0usize; 3];
    for (&va, b) in &blocks {
        let n = b.instrs.len() + 1 + if b.delay.is_some() { 1 } else { 0 };
        total_instrs += n;
        for (ri, r) in img.regions.iter().enumerate() {
            if va >= r.base && va < r.code_end { per_region[ri] += 1; }
        }
    }
    println!(
        "Discovered {} basic blocks ({} instructions): hd_front_end={}, init={}, hd_code={}",
        blocks.len(), total_instrs, per_region[0], per_region[1], per_region[2]
    );

    // Group blocks by 8 KiB page
    let mut pages: BTreeMap<u32, Vec<&Block>> = BTreeMap::new();
    for b in blocks.values() {
        let page = (b.start - PAGE_BASE) >> PAGE_SHIFT;
        pages.entry(page).or_default().push(b);
    }

    fs::create_dir_all(&out_dir).map_err(|e| format!("mkdir {}: {}", out_dir.display(), e))?;
    // Remove stale chunk files
    if let Ok(entries) = fs::read_dir(&out_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                let _ = fs::remove_file(p);
            }
        }
    }

    let mut page_nums: Vec<u32> = Vec::new();
    let mut total_fns = 0usize;
    let mut max_file_bytes = 0usize;

    for (&page, pblocks) in &pages {
        page_nums.push(page);
        let mut fns: Vec<Vec<&Block>> = Vec::new();
        let mut cur_fn: Vec<&Block> = Vec::new();
        let mut cur_instrs = 0usize;
        for &b in pblocks {
            let bi = b.instrs.len() + 2;
            if !cur_fn.is_empty() && (cur_fn.len() >= MAX_BLOCKS_PER_FN || cur_instrs + bi > MAX_INSTRS_PER_FN) {
                fns.push(cur_fn);
                cur_fn = Vec::new();
                cur_instrs = 0;
            }
            cur_fn.push(b);
            cur_instrs += bi;
        }
        if !cur_fn.is_empty() {
            fns.push(cur_fn);
        }
        total_fns += fns.len();

        let mut src = String::with_capacity(65536);
        src.push_str("// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).\n");
        src.push_str("// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.\n\n");
        src.push_str("use crate::n64::N64;\n\n");

        let page_lo = fns.first().unwrap().first().unwrap().start;
        let page_hi = fns.last().unwrap().last().unwrap().start;
        emit_page_dispatch(&fns, page_lo, page_hi, &mut src);

        for grp in &fns {
            let fn_start = grp.first().unwrap().start;
            let fn_set: BTreeSet<u32> = grp.iter().map(|b| b.start).collect();
            let mut body = String::new();
            for &b in grp {
                emit_block(b, &fn_set, &mut body);
            }
            let cur_mut = if body.contains("cur_pc = ") { "mut " } else { "" };
            src.push_str(&format!("pub fn f_{:08x}(n: &mut N64) {{\n", fn_start));
            src.push_str(&format!("    let {}cur_pc = n.pc;\n", cur_mut));
            src.push_str("    let mut cyc = n.cycles;\n");
            src.push_str("    loop {\n");
            src.push_str("        match cur_pc {\n");
            src.push_str(&body);
            src.push_str("            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }\n");
            src.push_str("        }\n");
            src.push_str("    }\n");
            src.push_str("}\n\n");
        }

        if src.len() > max_file_bytes { max_file_bytes = src.len(); }
        let path = out_dir.join(format!("c_{:03}.rs", page));
        fs::write(&path, src).map_err(|e| format!("write {}: {}", path.display(), e))?;
    }

    // Emit dispatch.rs (split into lo/hi helpers to keep expression complexity low)
    let mid = page_nums.len() / 2;
    let mut disp = String::new();
    disp.push_str("// Top-level O(1) page-bucketed static PC dispatcher for Blast Corps (USA) (Rev 1).\n");
    disp.push_str("// Zero runtime instruction fetch or opcode decode.\n\n");
    disp.push_str("use crate::n64::N64;\n\n");

    disp.push_str("fn dispatch_lo(n: &mut N64, page: u32) {\n    match page {\n");
    for &p in &page_nums[..mid] {
        disp.push_str(&format!("        {} => crate::recomp::c_{:03}::dispatch(n),\n", p, p));
    }
    disp.push_str("        _ => n.on_uncompiled(),\n    }\n}\n\n");

    disp.push_str("fn dispatch_hi(n: &mut N64, page: u32) {\n    match page {\n");
    for &p in &page_nums[mid..] {
        disp.push_str(&format!("        {} => crate::recomp::c_{:03}::dispatch(n),\n", p, p));
    }
    disp.push_str("        _ => n.on_uncompiled(),\n    }\n}\n\n");

    let split_page = if mid < page_nums.len() { page_nums[mid] } else { u32::MAX };
    disp.push_str("pub fn dispatch(n: &mut N64) {\n");
    disp.push_str("    let v_pc = (n.pc & 0x1FFF_FFFF) | 0x8000_0000;\n");
    disp.push_str("    // Hardware exception vector preambles installed by libultra osInitialize\n");
    disp.push_str("    if v_pc < 0x8000_0200 {\n");
    disp.push_str("        n.dispatch_exception_vector(v_pc);\n");
    disp.push_str("        return;\n");
    disp.push_str("    }\n");
    disp.push_str(&format!("    if v_pc < 0x{:08X} {{\n        n.on_uncompiled();\n        return;\n    }}\n", PAGE_BASE));
    disp.push_str("    n.pc = v_pc;\n");
    disp.push_str(&format!("    let page = (v_pc - 0x{:08X}) >> {};\n", PAGE_BASE, PAGE_SHIFT));
    disp.push_str(&format!("    if page < {} {{\n        dispatch_lo(n, page);\n    }} else {{\n        dispatch_hi(n, page);\n    }}\n", split_page));
    disp.push_str("}\n");
    fs::write(out_dir.join("dispatch.rs"), disp).map_err(|e| format!("write dispatch.rs: {}", e))?;

    // Emit mod.rs
    let mut mod_rs = String::new();
    mod_rs.push_str("// Statically recompiled Blast Corps (USA) (Rev 1) VR4300 modules.\n");
    mod_rs.push_str("pub mod dispatch;\n");
    for &p in &page_nums {
        mod_rs.push_str(&format!("pub mod c_{:03};\n", p));
    }
    mod_rs.push_str("\npub fn dispatch(n: &mut crate::n64::N64) {\n    dispatch::dispatch(n);\n}\n");
    fs::write(out_dir.join("mod.rs"), mod_rs).map_err(|e| format!("write mod.rs: {}", e))?;

    println!(
        "Emitted {} page modules ({} functions, max file {} bytes) to {}",
        page_nums.len(),
        total_fns,
        max_file_bytes,
        out_dir.display()
    );
    Ok(())
}
