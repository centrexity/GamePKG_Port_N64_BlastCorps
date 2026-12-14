//! Rare "blast" decompression — CRACKED Phase 3.
//!
//! There are TWO blast systems in the game, and Phase 2 failed
//! because it applied the wrong one to the backdrop/bank segments.
//!
//! System A — the bitstream LZSS decoder (`func_hd_code_802C4070`,
//! `hd_code/7F8B0.c`, GLOBAL_ASM in the checkout). This is what
//! `InitiateDma` case 2 calls (`46C20.c`): the 4th argument of
//! `InitiateDma` (`arg3`, 0xD or 0xA) is passed through to it as
//! `a3`. The function was recovered by disassembling the
//! decompressed `hd_code` blob (verified SHA-1
//! `923eb2e280eb5fb25e27120ae15d7862d68a732a`) with a minimal MIPS
//! disassembler written for this run (`/tmp/mipsdis.py`, scratch):
//! `802C4070` is a thin wrapper that calls `802C41C0` with
//! (`*src`, `*dst`) and writes the returned pointers back; `a2`
//! (0x8004B400, the heap) is the sliding-window base and `a3` is
//! the window-size exponent. `802C42CC` is the shared MSB-first
//! bit reader. The stream is a PURE BITSTREAM: flag bits, literal
//! bytes, match offsets and match lengths all come from one
//! MSB-first bit source; there is no per-token byte alignment.
//! Layout, transcribed from `802C41C0`/`802C42CC`:
//!   window size `1 << a3`, mask `(1 << a3) - 1`, write position
//!   `t1` starts at 1; every output byte is written to the
//!   destination AND to `window[t1]`.
//!   flag bit 1: literal — read 8 bits (`read_bits(128)`), emit.
//!   flag bit 0: backref — read `a3-1` bits = offset `t0` (0 =
//!   end of stream); read `15-a3` bits, length = value + 3;
//!   copy `length` bytes from `window[(t0 + k) & mask]`.
//!   end: the source pointer is aligned up to even.
//!   `a3 = 0xD` (window 8192, 12 offset bits, 2 length bits):
//!   attract backdrops, sound banks. `a3 = 0xA` (window 1024,
//!   9 offset bits, 5 length bits): the `D_787F40` static data
//!   (`hd.c` `hdPrepareStateTransition`, 192-byte ROM span).
//! Verified (Python, then these Rust tests): attract2/3/4 decode
//! to exactly 153600 bytes (320x240 RGBA16) with all alpha bits 1
//! and photographic colour structure; snd_bank0 -> 19208 bytes
//! (`AL_BANK_VERSION` 0x4231, bankCount 1); snd_bank1 -> 19384;
//! D_787F40 -> 192 bytes; gap bytes after each stream are zero.
//!
//! System B — the offsets-table texture decoders
//! (`func_hd_code_802A57DC` dispatcher + `802A5E10`/`802A5AE0`/
//! `802A5B90`/`802A5A2C`/`802A5C5C`/`802A5D34`/`802A5958`, one per
//! blast type 0-6). These decode the 4096-entry offsets table's
//! chunks (ROM 0x4CE0 + start, `compressed_size` bytes) and are
//! the decoders in the decomp's `tools/src/blast.c`. The ROM
//! disassembly of the dispatcher and of `802A5958` (blast6) was
//! checked word-for-word against that C and matches; the decoders
//! were verified by decoded size against the resolutions in
//! `blastcorps.us.v11.assets.yaml`: 3492 of 3504 segments decode
//! to exactly `w * h * depth / 8` bytes (the other 12 are yaml
//! resolution guesses rounded down from odd heights, e.g. a
//! 1376-byte texture guessed as 32x21). Types 4/5 take a LUT:
//! the dispatcher reads it from struct offset 12 (`802A57DC`:
//! `lw $t4, 12($a0)`), supplied by the caller in `$fp`
//! (`802A0B34`/`802A08E4`); the tools' documented LUTs are ROM
//! 0x047480 (128 bytes, type 4) and ROM 0x152970 (256 bytes,
//! type 5) — sizes do not depend on the LUT, pixel values do.
//! The dispatcher struct (`802A57DC`, at BSS 0x803C4B58) is
//! `{src u32, compressed_size u16, blast_type u16, lut u32}`;
//! the game DMA's `next_start - start` bytes (the whole span to
//! the next table entry, padding included) and decodes only
//! `compressed_size` bytes of it (`802A0B34`).

use crate::n64::rom::{OFFSETS_TABLE_ENTRIES, OFFSETS_TABLE_ROM};

/// ROM file offset of the offsets-table data region: compressed
/// chunk `i` lives at `GAME_OFFSET + entry.offset`, i.e. ROM
/// `0x4CE0 + offset` (`802A0B34`: `a3 = 0x4CE0 + start`).
pub const BLAST_DATA_BASE: usize = 0x4CE0;

/// `InitiateDma` arg3 for attract backdrops and sound banks.
pub const BLAST_A3_BACKDROP_BANK: u8 = 0xD;
/// `InitiateDma` arg3 for the `D_787F40` static data.
pub const BLAST_A3_STATIC: u8 = 0xA;

/// Attract backdrop ROM spans (game-blob offset + 0x4CE0) and
/// their decompressed size (320x240 RGBA16).
pub const ATTRACT2_ROM: usize = 0x6AD3F0;
pub const ATTRACT3_ROM: usize = 0x6BF2F0;
pub const ATTRACT4_ROM: usize = 0x6D3D30;
pub const ATTRACT2_LEN: usize = 0x6BF2F0 - 0x6AD3F0;
pub const ATTRACT3_LEN: usize = 0x6D3D30 - 0x6BF2F0;
pub const ATTRACT4_LEN: usize = 0x6E8980 - 0x6D3D30;
pub const BACKDROP_DECODED_LEN: usize = 320 * 240 * 2;

/// Sound bank ROM spans (game-blob offset + 0x4CE0).
pub const SND_BANK0_ROM: usize = 0x350950;
pub const SND_BANK0_LEN: usize = 0x34ECC0 - 0x34BC70;
pub const SND_BANK1_ROM: usize = 0x3A1920;
pub const SND_BANK1_LEN: usize = 0x39FBE0 - 0x39CC40;
/// The `D_787F40` static segment (`hdPrepareStateTransition`).
pub const STATIC_SEG_ROM: usize = 0x787F40;
pub const STATIC_SEG_LEN: usize = 0xC0;

/// Documented LUTs for blast types 4/5 (`tools/src/unblast_rom.c`).
pub const BLAST4_LUT_ROM: usize = 0x047480;
pub const BLAST4_LUT_LEN: usize = 128;
pub const BLAST5_LUT_ROM: usize = 0x152970;
pub const BLAST5_LUT_LEN: usize = 256;

/// One offsets-table entry: `{start u32 BE, compressed_size u16
/// BE, blast_type u16 BE}`; data at ROM `0x4CE0 + start`.
pub struct BlastTableEntry {
    pub start: u32,
    pub compressed_size: u16,
    pub blast_type: u16,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BlastTableEntry {
    fn clone(&self) -> Self {
        Self {
            start: self.start.clone(),
            compressed_size: self.compressed_size.clone(),
            blast_type: self.blast_type.clone(),
        }
    }
}
impl Copy for BlastTableEntry {}
impl core::fmt::Debug for BlastTableEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BlastTableEntry")
            .field("start", &self.start)
            .field("compressed_size", &self.compressed_size)
            .field("blast_type", &self.blast_type)
            .finish()
    }
}
impl PartialEq for BlastTableEntry {
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start && self.compressed_size == other.compressed_size && self.blast_type == other.blast_type
    }
}
impl Eq for BlastTableEntry {}

impl BlastTableEntry {
    /// ROM file offset of this entry's compressed data.
    pub fn rom_offset(&self) -> usize {
        BLAST_DATA_BASE + self.start as usize
    }
}

/// Read offsets-table entry `index` out of a ROM image.
pub fn table_entry(rom: &[u8], index: usize) -> Result<BlastTableEntry, &'static str> {
    if index >= OFFSETS_TABLE_ENTRIES {
        return Err("blast table index out of range");
    }
    let base = OFFSETS_TABLE_ROM + index * 8;
    if base + 8 > rom.len() {
        return Err("ROM too short for blast table entry");
    }
    let start = u32::from_be_bytes([rom[base], rom[base + 1], rom[base + 2], rom[base + 3]]);
    let compressed_size = u16::from_be_bytes([rom[base + 4], rom[base + 5]]);
    let blast_type = u16::from_be_bytes([rom[base + 6], rom[base + 7]]);
    Ok(BlastTableEntry { start, compressed_size, blast_type })
}

/// Compressed span to the next table entry, the size the game
/// DMA's (`802A0B34`: `next_start - start`, padding included).
pub fn table_entry_span(rom: &[u8], index: usize) -> Result<usize, &'static str> {
    let entry = table_entry(rom, index)?;
    if index + 1 >= OFFSETS_TABLE_ENTRIES {
        return Err("no next blast table entry");
    }
    let next = table_entry(rom, index + 1)?;
    if next.start < entry.start {
        return Err("blast table not sorted");
    }
    Ok((next.start - entry.start) as usize)
}

/// MSB-first bit reader over one byte slice, sharing state
/// exactly like `802C42CC` (flag byte `t3`, mask `t4` starting at
/// 128, refilled when the mask wraps to 0).
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    cur: u8,
    mask: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> BitReader<'a> {
        BitReader { data, pos: 0, cur: 0, mask: 0x80 }
    }

    fn bit(&mut self) -> Result<bool, &'static str> {
        if self.mask == 0x80 {
            if self.pos >= self.data.len() {
                return Err("blast bitstream exhausted");
            }
            self.cur = self.data[self.pos];
            self.pos += 1;
        }
        let set = self.cur & self.mask != 0;
        self.mask >>= 1;
        if self.mask == 0 {
            self.mask = 0x80;
        }
        Ok(set)
    }

    /// `802C42CC`: read bits MSB-first, `place` is a power of two
    /// (128 = 8 bits, `1 << (a3-1)` = offset, `1 << (15-a3)` =
    /// length); the value accumulates by OR-ing `place` per set
    /// bit as `place` shifts right.
    fn read_bits(&mut self, mut place: u32) -> Result<u32, &'static str> {
        let mut value: u32 = 0;
        while place != 0 {
            if self.bit()? {
                value |= place;
            }
            place >>= 1;
        }
        Ok(value)
    }
}

/// System A: decode a bitstream-LZSS (`802C41C0`) segment.
/// `a3` is the `InitiateDma` arg3 (0xD or 0xA). Returns
/// (decoded bytes, compressed bytes consumed). The consumed
/// count is the raw bit-reader position (matching the Python
/// reference); the asm's even-alignment of the returned
/// source pointer is not modelled — no caller uses it.
pub fn blast_decode_stream(data: &[u8], a3: u8) -> Result<(Vec<u8>, usize), &'static str> {
    if a3 < 2 || a3 > 15 {
        return Err("blast window exponent out of range");
    }
    let window_size: usize = 1usize << a3;
    let mask: usize = window_size - 1;
    let mut window: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < window_size {
        window.push(0);
        i += 1;
    }
    let mut out: Vec<u8> = Vec::new();
    let mut reader = BitReader::new(data);
    // Write position `t1` starts at 1 (`802C41C0`).
    let mut t1: usize = 1;
    let off_place: u32 = 1u32 << (a3 - 1);
    let len_place: u32 = 1u32 << (15 - a3);
    loop {
        // Input exhaustion is end-of-stream (the Python
        // reference behaves the same way: a stream whose
        // last token has no explicit end marker still
        // decodes; real ROM segments carry the marker).
        let is_literal = match reader.bit() {
            Ok(bit) => bit,
            Err(_) => break,
        };
        if is_literal {
            let literal = match reader.read_bits(128) {
                Ok(value) => value as u8,
                Err(_) => break,
            };
            out.push(literal);
            window[t1] = literal;
            t1 = (t1 + 1) & mask;
        } else {
            let offset = match reader.read_bits(off_place) {
                Ok(value) => value as usize,
                Err(_) => break,
            };
            if offset == 0 {
                break;
            }
            let length = match reader.read_bits(len_place) {
                Ok(value) => value as usize + 3,
                Err(_) => break,
            };
            let mut k = 0usize;
            while k < length {
                let byte = window[(offset + k) & mask];
                out.push(byte);
                window[t1] = byte;
                t1 = (t1 + 1) & mask;
                k += 1;
            }
        }
    }
    // Raw bit-reader position (see the doc comment above).
    let consumed = reader.pos;
    Ok((out, consumed))
}

/// System A convenience: decode the bytes at a ROM offset with
/// the given `a3`.
pub fn blast_decode_rom(rom: &[u8], rom_offset: usize, len: usize, a3: u8) -> Result<(Vec<u8>, usize), &'static str> {
    if rom_offset + len > rom.len() {
        return Err("blast ROM slice outside image");
    }
    blast_decode_stream(&rom[rom_offset..rom_offset + len], a3)
}

fn read_u16_be(data: &[u8], i: usize) -> u16 {
    ((data[i] as u16) << 8) | data[i + 1] as u16
}

/// System B, type 0 (`802A5E10`): plain copy.
fn decode_blast0(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    Ok(data.to_vec())
}

/// System B, type 1 (`802A5AE0`): RGBA16, u16 tokens.
fn decode_blast1(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast1 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            let hi = ((t0 & 0xFFC0) << 1) & 0xFFFF;
            let value = (t0 & 0x3F) | hi;
            out.push((value >> 8) as u8);
            out.push((value & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FFF) >> 5) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast1 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 2 > out.len() {
                    return Err("blast1 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                src += 2;
                out.push(b0);
                out.push(b1);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B, type 2 (`802A5B90`): RGBA32, u16 tokens.
fn decode_blast2(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast2 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            let value: u32 = (((t0 & 0x7800) as u32) << 17)
                | (((t0 & 0x0780) as u32) << 13)
                | (((t0 & 0x78) as u32) << 9)
                | (((t0 & 7) as u32) << 5);
            out.push((value >> 24) as u8);
            out.push((value >> 16) as u8);
            out.push((value >> 8) as u8);
            out.push((value & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FE0) >> 4) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast2 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 4 > out.len() {
                    return Err("blast2 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                let b2 = out[src + 2];
                let b3 = out[src + 3];
                src += 4;
                out.push(b0);
                out.push(b1);
                out.push(b2);
                out.push(b3);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B, type 3 (`802A5A2C`): IA8, u16 tokens.
fn decode_blast3(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast3 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            out.push((((t0 >> 8) << 1) & 0xFF) as u8);
            out.push((((t0 & 0xFF) << 1) & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FFF) >> 5) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast3 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 2 > out.len() {
                    return Err("blast3 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                src += 2;
                out.push(b0);
                out.push(b1);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B, type 6 (`802A5958`): IA8, u16 tokens, bit-twiddled
/// literals (checked word-for-word against the ROM asm).
fn decode_blast6(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast6 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            let a = (t0 >> 8) & 0xFF;
            let b = t0 & 0xFF;
            out.push(((((a & 0x38) << 2) | ((a & 0x07) << 1)) & 0xFF) as u8);
            out.push(((((b & 0x38) << 2) | ((b & 0x07) << 1)) & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FFF) >> 5) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast6 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 2 > out.len() {
                    return Err("blast6 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                src += 2;
                out.push(b0);
                out.push(b1);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B, type 4 (`802A5C5C`): IA16 via a 128-byte LUT.
fn decode_blast4(data: &[u8], lut: &[u8]) -> Result<Vec<u8>, &'static str> {
    if lut.len() < BLAST4_LUT_LEN {
        return Err("blast4 LUT too short");
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast4 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            let hi = (t0 >> 8) & 0xFF;
            let lo = t0 & 0xFF;
            let e0 = read_u16_be(lut, (hi & 0xFE) as usize);
            let v0 = (e0.wrapping_shl(1) | (hi & 1)) as u16;
            out.push((v0 >> 8) as u8);
            out.push((v0 & 0xFF) as u8);
            let e1 = read_u16_be(lut, (lo & 0xFE) as usize);
            let v1 = (e1.wrapping_shl(1) | (t0 & 1)) as u16;
            out.push((v1 >> 8) as u8);
            out.push((v1 & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FE0) >> 4) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast4 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 4 > out.len() {
                    return Err("blast4 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                let b2 = out[src + 2];
                let b3 = out[src + 3];
                src += 4;
                out.push(b0);
                out.push(b1);
                out.push(b2);
                out.push(b3);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B, type 5 (`802A5D34`): RGBA32 via a 256-byte LUT.
fn decode_blast5(data: &[u8], lut: &[u8]) -> Result<Vec<u8>, &'static str> {
    if lut.len() < BLAST5_LUT_LEN {
        return Err("blast5 LUT too short");
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if i + 2 > data.len() {
            return Err("blast5 truncated token");
        }
        let t0 = read_u16_be(data, i);
        i += 2;
        if t0 & 0x8000 == 0 {
            let index = (((t0 >> 4) << 1) & 0xFFFF) as usize;
            let entry = read_u16_be(lut, index);
            let low = ((t0 & 0xF) << 4) as u32;
            let value: u32 = (((entry & 0x7C00) as u32) << 17)
                | (((entry & 0x03E0) as u32) << 14)
                | (((entry & 0x1F) as u32) << 11)
                | low;
            out.push((value >> 24) as u8);
            out.push((value >> 16) as u8);
            out.push((value >> 8) as u8);
            out.push((value & 0xFF) as u8);
        } else {
            let count = (t0 & 0x1F) as usize;
            let offset = ((t0 & 0x7FE0) >> 4) as usize;
            if offset == 0 || offset > out.len() {
                return Err("blast5 bad lookback offset");
            }
            let mut src = out.len() - offset;
            let mut n = 0usize;
            while n < count {
                if src + 4 > out.len() {
                    return Err("blast5 lookback overrun");
                }
                let b0 = out[src];
                let b1 = out[src + 1];
                let b2 = out[src + 2];
                let b3 = out[src + 3];
                src += 4;
                out.push(b0);
                out.push(b1);
                out.push(b2);
                out.push(b3);
                n += 1;
            }
        }
    }
    Ok(out)
}

/// System B dispatcher (`802A57DC`): decode one offsets-table
/// chunk by its blast type. `lut` is the LUT for types 4/5
/// (from the caller's struct offset 12); ignored otherwise.
pub fn decode_blast_type(data: &[u8], blast_type: u16, lut: Option<&[u8]>) -> Result<Vec<u8>, &'static str> {
    if blast_type == 0 {
        decode_blast0(data)
    } else if blast_type == 1 {
        decode_blast1(data)
    } else if blast_type == 2 {
        decode_blast2(data)
    } else if blast_type == 3 {
        decode_blast3(data)
    } else if blast_type == 4 {
        let table = lut.ok_or("blast4 needs a LUT")?;
        decode_blast4(data, table)
    } else if blast_type == 5 {
        let table = lut.ok_or("blast5 needs a LUT")?;
        decode_blast5(data, table)
    } else if blast_type == 6 {
        decode_blast6(data)
    } else {
        Err("unknown blast type")
    }
}

/// Decode offsets-table entry `index` from a ROM image
/// (System B). The LUTs are taken from the ROM at the
/// documented addresses when needed.
pub fn table_decode(rom: &[u8], index: usize) -> Result<Vec<u8>, &'static str> {
    let entry = table_entry(rom, index)?;
    let offset = entry.rom_offset();
    let size = entry.compressed_size as usize;
    if offset + size > rom.len() {
        return Err("blast table chunk outside ROM");
    }
    let lut4: Option<&[u8]> = if rom.len() >= BLAST4_LUT_ROM + BLAST4_LUT_LEN {
        Some(&rom[BLAST4_LUT_ROM..BLAST4_LUT_ROM + BLAST4_LUT_LEN])
    } else {
        None
    };
    let lut5: Option<&[u8]> = if rom.len() >= BLAST5_LUT_ROM + BLAST5_LUT_LEN {
        Some(&rom[BLAST5_LUT_ROM..BLAST5_LUT_ROM + BLAST5_LUT_LEN])
    } else {
        None
    };
    let lut: Option<&[u8]> = if entry.blast_type == 4 {
        lut4
    } else if entry.blast_type == 5 {
        lut5
    } else {
        None
    };
    decode_blast_type(&rom[offset..offset + size], entry.blast_type, lut)
}

/// Depth in bits per pixel for a blast type (tools' table).
pub fn blast_type_depth(blast_type: u16) -> u32 {
    if blast_type == 3 || blast_type == 6 {
        8
    } else if blast_type == 1 || blast_type == 4 {
        16
    } else if blast_type == 2 || blast_type == 5 {
        32
    } else {
        0
    }
}

