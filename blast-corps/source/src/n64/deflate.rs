//! DEFLATE inflate + gzip wrapper, pure Rust, no dependencies.
//!
//! Grounded in the decomp's `init/src/init/inflate.c` (the classic
//! `huft_build` / `inflate_block` / `inflate` code) and
//! `init/src/init/rarezip.c` (`func_init_80220360` / `get_method`).
//! What Rare calls "RZIP" here is a gzip member: magic `1F 8B`,
//! method 8 (DEFLATE), an optional filename (`hd_code`,
//! `hd_front_end`), the raw DEFLATE stream, then a CRC-32 + ISIZE
//! trailer. `inflate.c`'s tables are RFC 1951 standard: the
//! `border` order, `cplens` / `cplext`, `cpdist` / `cpdext` and
//! `mask_bits` values below are the same numbers, in the same order.
//!
//! This module decompresses only. It never reads files and never
//! touches the ROM directly; callers hand it byte slices.

/// CRC-32 (IEEE, reflected), as used by the gzip trailer.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    let mut i = 0usize;
    while i < data.len() {
        let byte = data[i];
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = CRC_TABLE[index] ^ (crc >> 8);
        i += 1;
    }
    crc ^ 0xFFFF_FFFF
}

const fn make_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0usize;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0usize;
        while k < 8 {
            if c & 1 != 0 {
                c = 0xEDB8_8320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = make_crc_table();

/// Length base values (`cplens` in inflate.c), symbols 257-285.
const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
/// Length extra bits (`cplext` in inflate.c), symbols 257-285.
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
/// Distance base values (`cpdist` in inflate.c), symbols 0-29.
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
/// Distance extra bits (`cpdext` in inflate.c), symbols 0-29.
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
/// Code-length code order (`border` in inflate.c).
const BORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// LSB-first bit reader over a byte slice.
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bitbuf: u32,
    bitcnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> BitReader<'a> {
        BitReader {
            data,
            pos: 0,
            bitbuf: 0,
            bitcnt: 0,
        }
    }

    fn need(&mut self, count: u32) -> Result<(), &'static str> {
        while self.bitcnt < count {
            if self.pos >= self.data.len() {
                return Err("deflate stream truncated");
            }
            self.bitbuf |= (self.data[self.pos] as u32) << self.bitcnt;
            self.pos += 1;
            self.bitcnt += 8;
        }
        Ok(())
    }

    fn bits(&mut self, count: u32) -> Result<u32, &'static str> {
        if count == 0 {
            return Ok(0);
        }
        self.need(count)?;
        let value = self.bitbuf & ((1u32 << count) - 1);
        self.bitbuf >>= count;
        self.bitcnt -= count;
        Ok(value)
    }

    /// Whole bytes consumed from the input, rounded up to the next
    /// byte boundary (the DEFLATE stream ends mid-byte; the gzip
    /// trailer starts at the next whole byte).
    fn bytes_consumed(&self) -> usize {
        self.pos - (self.bitcnt / 8) as usize
    }
}

/// A canonical Huffman code, built from code lengths.
struct Huffman {
    counts: [u16; 16],
    symbols: [u16; 288],
}

impl Huffman {
    fn build(lengths: &[u8]) -> Result<Huffman, &'static str> {
        let mut counts = [0u16; 16];
        let mut i = 0usize;
        while i < lengths.len() {
            let len = lengths[i] as usize;
            if len > 15 {
                return Err("bad code length");
            }
            counts[len] += 1;
            i += 1;
        }
        if counts[0] as usize == lengths.len() {
            return Err("no codes in huffman table");
        }
        // Offsets into the symbol list, by code length: symbols of
        // length L start at offsets[L], the count of all symbols
        // with a shorter length. (offsets[1] is 0: length-1 codes
        // come first.)
        let mut offsets = [0u16; 17];
        let mut len = 1usize;
        while len < 16 {
            offsets[len + 1] = offsets[len] + counts[len];
            len += 1;
        }
        let mut symbols = [0u16; 288];
        let mut next = offsets;
        let mut sym = 0usize;
        while sym < lengths.len() {
            let len = lengths[sym] as usize;
            if len != 0 {
                symbols[next[len] as usize] = sym as u16;
                next[len] += 1;
            }
            sym += 1;
        }
        Ok(Huffman { counts, symbols })
    }

    fn decode(&self, reader: &mut BitReader) -> Result<u16, &'static str> {
        // Canonical decode: walk code lengths one bit at a time.
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        let mut len = 1usize;
        while len < 16 {
            let bit = reader.bits(1)? as i32;
            code |= bit;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
            len += 1;
        }
        Err("invalid huffman code")
    }
}

/// Inflate one raw DEFLATE stream. Returns the output and the number
/// of input bytes consumed (up to the next byte boundary after the
/// final block), mirroring `inflate()` in inflate.c, which rewinds
/// the input pointer past the trailer bytes it skipped.
pub fn inflate(data: &[u8]) -> Result<(Vec<u8>, usize), &'static str> {
    let mut reader = BitReader::new(data);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let final_block = reader.bits(1)?;
        let block_type = reader.bits(2)?;
        if block_type == 0 {
            inflate_stored(&mut reader, &mut out)?;
        } else if block_type == 1 {
            let (lit, dist) = fixed_tables()?;
            inflate_block(&mut reader, &mut out, &lit, &dist)?;
        } else if block_type == 2 {
            let (lit, dist) = dynamic_tables(&mut reader)?;
            inflate_block(&mut reader, &mut out, &lit, &dist)?;
        } else {
            return Err("bad deflate block type");
        }
        if final_block == 1 {
            break;
        }
    }
    Ok((out, reader.bytes_consumed()))
}

fn inflate_stored(reader: &mut BitReader, out: &mut Vec<u8>) -> Result<(), &'static str> {
    // Stored blocks start on a byte boundary: drop the partial byte.
    let drop = reader.bitcnt & 7;
    if drop != 0 {
        reader.bitbuf >>= drop;
        reader.bitcnt -= drop;
    }
    let len_lo = reader.bits(8)? as usize;
    let len_hi = reader.bits(8)? as usize;
    let len = len_lo | (len_hi << 8);
    let nlen_lo = reader.bits(8)? as usize;
    let nlen_hi = reader.bits(8)? as usize;
    let nlen = nlen_lo | (nlen_hi << 8);
    if len != (!nlen & 0xFFFF) {
        return Err("stored block length check failed");
    }
    // Any bits buffered past the header belong to the stored bytes
    // only if bitcnt is a multiple of 8; after the byte-aligned
    // header reads above, bitbuf holds whole buffered bytes.
    let mut remaining = len;
    while reader.bitcnt >= 8 && remaining > 0 {
        out.push((reader.bitbuf & 0xFF) as u8);
        reader.bitbuf >>= 8;
        reader.bitcnt -= 8;
        remaining -= 1;
    }
    if reader.bitcnt != 0 {
        return Err("stored block misaligned");
    }
    if reader.pos + remaining > reader.data.len() {
        return Err("stored block overruns input");
    }
    out.extend_from_slice(&reader.data[reader.pos..reader.pos + remaining]);
    reader.pos += remaining;
    Ok(())
}

fn fixed_tables() -> Result<(Huffman, Huffman), &'static str> {
    let mut lit_lengths = [0u8; 288];
    let mut i = 0usize;
    while i < 144 {
        lit_lengths[i] = 8;
        i += 1;
    }
    while i < 256 {
        lit_lengths[i] = 9;
        i += 1;
    }
    while i < 280 {
        lit_lengths[i] = 7;
        i += 1;
    }
    while i < 288 {
        lit_lengths[i] = 8;
        i += 1;
    }
    let dist_lengths = [5u8; 32];
    Ok((Huffman::build(&lit_lengths)?, Huffman::build(&dist_lengths)?))
}

fn dynamic_tables(reader: &mut BitReader) -> Result<(Huffman, Huffman), &'static str> {
    let hlit = reader.bits(5)? as usize + 257;
    let hdist = reader.bits(5)? as usize + 1;
    let hclen = reader.bits(4)? as usize + 4;
    let mut code_lengths = [0u8; 19];
    let mut i = 0usize;
    while i < hclen {
        code_lengths[BORDER[i]] = reader.bits(3)? as u8;
        i += 1;
    }
    let code_huffman = Huffman::build(&code_lengths)?;
    let total = hlit + hdist;
    let mut lengths = [0u8; 288 + 32];
    let mut n = 0usize;
    while n < total {
        let symbol = code_huffman.decode(reader)?;
        if symbol < 16 {
            lengths[n] = symbol as u8;
            n += 1;
        } else if symbol == 16 {
            if n == 0 {
                return Err("repeat with no previous length");
            }
            let previous = lengths[n - 1];
            let repeat = reader.bits(2)? as usize + 3;
            let mut r = 0usize;
            while r < repeat {
                if n >= total {
                    return Err("length repeat overruns table");
                }
                lengths[n] = previous;
                n += 1;
                r += 1;
            }
        } else if symbol == 17 {
            let repeat = reader.bits(3)? as usize + 3;
            let mut r = 0usize;
            while r < repeat {
                if n >= total {
                    return Err("length repeat overruns table");
                }
                lengths[n] = 0;
                n += 1;
                r += 1;
            }
        } else if symbol == 18 {
            let repeat = reader.bits(7)? as usize + 11;
            let mut r = 0usize;
            while r < repeat {
                if n >= total {
                    return Err("length repeat overruns table");
                }
                lengths[n] = 0;
                n += 1;
                r += 1;
            }
        } else {
            return Err("bad code-length symbol");
        }
    }
    let lit = Huffman::build(&lengths[..hlit])?;
    let dist = Huffman::build(&lengths[hlit..hlit + hdist])?;
    Ok((lit, dist))
}

fn inflate_block(
    reader: &mut BitReader,
    out: &mut Vec<u8>,
    lit: &Huffman,
    dist: &Huffman,
) -> Result<(), &'static str> {
    loop {
        let symbol = lit.decode(reader)?;
        if symbol < 256 {
            out.push(symbol as u8);
        } else if symbol == 256 {
            return Ok(());
        } else if symbol < 286 {
            let index = (symbol - 257) as usize;
            let length = LENGTH_BASE[index] as usize + reader.bits(LENGTH_EXTRA[index] as u32)? as usize;
            let dist_symbol = dist.decode(reader)?;
            if dist_symbol > 29 {
                return Err("bad distance symbol");
            }
            let dindex = dist_symbol as usize;
            let distance = DIST_BASE[dindex] as usize + reader.bits(DIST_EXTRA[dindex] as u32)? as usize;
            if distance == 0 || distance > out.len() {
                return Err("bad match distance");
            }
            let mut copied = 0usize;
            while copied < length {
                let byte = out[out.len() - distance];
                out.push(byte);
                copied += 1;
            }
        } else {
            return Err("bad literal/length symbol");
        }
    }
}

/// Decompress one gzip member starting at `data[0]`. Returns the
/// output and the total bytes consumed (header + DEFLATE + 8-byte
/// CRC-32/ISIZE trailer). Verifies the trailer, like the retail
/// `inflate()` + `get_method` pair implies: the CRC in
/// `rarezip.c`'s flow is the gzip trailer's, checked here.
pub fn gzip_decompress(data: &[u8]) -> Result<(Vec<u8>, usize), &'static str> {
    if data.len() < 18 {
        return Err("gzip member too short");
    }
    if data[0] != 0x1F || data[1] != 0x8B {
        return Err("not a gzip member (bad magic)");
    }
    if data[2] != 8 {
        return Err("gzip method is not DEFLATE");
    }
    let flags = data[3];
    let mut pos = 10usize;
    if flags & 0x04 != 0 {
        // FEXTRA: 2-byte little-endian length, then that many bytes.
        if pos + 2 > data.len() {
            return Err("gzip extra field truncated");
        }
        let xlen = (data[pos] as usize) | ((data[pos + 1] as usize) << 8);
        pos += 2 + xlen;
    }
    if flags & 0x08 != 0 {
        // FNAME: NUL-terminated original filename.
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flags & 0x10 != 0 {
        // FCOMMENT: NUL-terminated comment.
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
        }
        pos += 1;
    }
    if flags & 0x02 != 0 {
        // FHCRC: 2-byte header CRC.
        pos += 2;
    }
    if pos > data.len() {
        return Err("gzip header truncated");
    }
    let (out, deflate_used) = inflate(&data[pos..])?;
    let trailer = pos + deflate_used;
    if trailer + 8 > data.len() {
        return Err("gzip trailer truncated");
    }
    let crc = u32::from_le_bytes([data[trailer], data[trailer + 1], data[trailer + 2], data[trailer + 3]]);
    let isize = u32::from_le_bytes([
        data[trailer + 4],
        data[trailer + 5],
        data[trailer + 6],
        data[trailer + 7],
    ]);
    if crc32(&out) != crc {
        return Err("gzip CRC-32 mismatch");
    }
    if out.len() as u32 != isize {
        return Err("gzip ISIZE mismatch");
    }
    Ok((out, trailer + 8))
}

/// Decompress concatenated gzip members (the retail boot path calls
/// `func_init_80220360` once per member) until `expected_total`
/// bytes have been produced, then stop. Trailing bytes after the
/// last member (ROM padding) are ignored.
pub fn gzip_decompress_concatenated(data: &[u8], expected_total: usize) -> Result<Vec<u8>, &'static str> {
    let mut out: Vec<u8> = Vec::new();
    let mut pos = 0usize;
    while out.len() < expected_total {
        if pos >= data.len() {
            return Err("ran out of gzip members");
        }
        let (member, used) = gzip_decompress(&data[pos..])?;
        out.extend_from_slice(&member);
        pos += used;
    }
    if out.len() != expected_total {
        return Err("concatenated gzip size mismatch");
    }
    Ok(out)
}

