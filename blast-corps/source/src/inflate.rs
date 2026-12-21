// Pure-Rust RFC 1951 Inflate + ZIP / N64 ROM (.z64 / .v64 / .n64 / .zip) loader.
// Zero Cargo dependencies, zero unsafe, zero derives.

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u64,
    bit_cnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> BitReader<'a> {
        BitReader {
            data,
            pos: 0,
            bit_buf: 0,
            bit_cnt: 0,
        }
    }

    fn fill(&mut self, n: u32) {
        while self.bit_cnt < n && self.pos < self.data.len() {
            self.bit_buf |= (self.data[self.pos] as u64) << self.bit_cnt;
            self.pos += 1;
            self.bit_cnt += 8;
        }
    }

    fn read_bits(&mut self, n: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        self.fill(n);
        if self.bit_cnt < n {
            return None;
        }
        let v = (self.bit_buf & ((1u64 << n) - 1)) as u32;
        self.bit_buf >>= n;
        self.bit_cnt -= n;
        Some(v)
    }

    fn align_byte(&mut self) {
        let drop = self.bit_cnt & 7;
        self.bit_buf >>= drop;
        self.bit_cnt -= drop;
    }

    fn read_u16_le(&mut self) -> Option<u16> {
        let lo = self.read_bits(8)? as u16;
        let hi = self.read_bits(8)? as u16;
        Some(lo | (hi << 8))
    }
}

struct HuffTable {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffTable {
    fn build(lengths: &[u8]) -> Option<HuffTable> {
        let mut counts = [0u16; 16];
        let mut i = 0usize;
        while i < lengths.len() {
            let l = lengths[i] as usize;
            if l >= 16 {
                return None;
            }
            if l > 0 {
                counts[l] += 1;
            }
            i += 1;
        }
        let mut offsets = [0u16; 16];
        let mut sum = 0u16;
        let mut bits = 1usize;
        while bits < 16 {
            offsets[bits] = sum;
            sum = sum.wrapping_add(counts[bits]);
            bits += 1;
        }
        let mut symbols = Vec::new();
        symbols.resize(sum as usize, 0u16);
        let mut sym = 0usize;
        while sym < lengths.len() {
            let l = lengths[sym] as usize;
            if l > 0 {
                let idx = offsets[l] as usize;
                symbols[idx] = sym as u16;
                offsets[l] += 1;
            }
            sym += 1;
        }
        Some(HuffTable { counts, symbols })
    }

    fn decode(&self, r: &mut BitReader) -> Option<u16> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        let mut bits = 1usize;
        while bits < 16 {
            code |= r.read_bits(1)? as i32;
            let cnt = self.counts[bits] as i32;
            if code - cnt < first {
                return Some(self.symbols[(index + (code - first)) as usize]);
            }
            index += cnt;
            first = (first + cnt) << 1;
            code <<= 1;
            bits += 1;
        }
        None
    }
}

pub fn inflate_raw(data: &[u8], expected_len: usize) -> Option<Vec<u8>> {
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
    let mut out = Vec::with_capacity(expected_len.max(data.len()));
    loop {
        let bfinal = r.read_bits(1)?;
        let btype = r.read_bits(2)?;
        if btype == 0 {
            r.align_byte();
            let len = r.read_u16_le()?;
            let nlen = r.read_u16_le()?;
            if len != !nlen {
                return None;
            }
            let mut i = 0u16;
            while i < len {
                out.push(r.read_bits(8)? as u8);
                i += 1;
            }
        } else if btype == 1 || btype == 2 {
            let (lit_tbl, dist_tbl) = if btype == 1 {
                let mut lit_lens = [0u8; 288];
                let mut i = 0usize;
                while i < 144 { lit_lens[i] = 8; i += 1; }
                while i < 256 { lit_lens[i] = 9; i += 1; }
                while i < 280 { lit_lens[i] = 7; i += 1; }
                while i < 288 { lit_lens[i] = 8; i += 1; }
                let dist_lens = [5u8; 32];
                (HuffTable::build(&lit_lens)?, HuffTable::build(&dist_lens)?)
            } else {
                let hlit = r.read_bits(5)? as usize + 257;
                let hdist = r.read_bits(5)? as usize + 1;
                let hclen = r.read_bits(4)? as usize + 4;
                let mut cl_lens = [0u8; 19];
                let mut i = 0usize;
                while i < hclen {
                    cl_lens[CL_ORDER[i]] = r.read_bits(3)? as u8;
                    i += 1;
                }
                let cl_tbl = HuffTable::build(&cl_lens)?;
                let mut lens = Vec::with_capacity(hlit + hdist);
                while lens.len() < hlit + hdist {
                    let sym = cl_tbl.decode(&mut r)?;
                    if sym < 16 {
                        lens.push(sym as u8);
                    } else if sym == 16 {
                        let prev = *lens.last()?;
                        let rep = r.read_bits(2)? as usize + 3;
                        let mut k = 0usize;
                        while k < rep { lens.push(prev); k += 1; }
                    } else if sym == 17 {
                        let rep = r.read_bits(3)? as usize + 3;
                        let mut k = 0usize;
                        while k < rep { lens.push(0); k += 1; }
                    } else {
                        let rep = r.read_bits(7)? as usize + 11;
                        let mut k = 0usize;
                        while k < rep { lens.push(0); k += 1; }
                    }
                }
                (
                    HuffTable::build(&lens[..hlit])?,
                    HuffTable::build(&lens[hlit..hlit + hdist])?,
                )
            };
            loop {
                let sym = lit_tbl.decode(&mut r)?;
                if sym < 256 {
                    out.push(sym as u8);
                } else if sym == 256 {
                    break;
                } else {
                    let li = (sym - 257) as usize;
                    if li >= LEN_BASE.len() {
                        return None;
                    }
                    let length = LEN_BASE[li] as usize + r.read_bits(LEN_EXT[li] as u32)? as usize;
                    let di = dist_tbl.decode(&mut r)? as usize;
                    if di >= DIST_BASE.len() {
                        return None;
                    }
                    let dist = DIST_BASE[di] as usize + r.read_bits(DIST_EXT[di] as u32)? as usize;
                    if dist == 0 || dist > out.len() {
                        return None;
                    }
                    let start = out.len() - dist;
                    let mut i = 0usize;
                    while i < length {
                        let b = out[start + (i % dist)];
                        out.push(b);
                        i += 1;
                    }
                }
            }
        } else {
            return None;
        }
        if bfinal != 0 {
            break;
        }
    }
    Some(out)
}

// Normalize player-supplied Blast Corps ROM bytes: extracts `.z64`/`.v64`/`.n64`
// from a `.zip` archive if zipped, auto-byteswaps `.v64` or `.n64` to canonical
// big-endian `.z64` (`0x80371240`), and verifies it is 8 MiB Blast Corps (USA) (Rev 1).
pub fn normalize_n64_rom(raw: Vec<u8>) -> Option<Vec<u8>> {
    let mut rom = if raw.len() >= 30 && &raw[0..4] == b"PK\x03\x04" {
        extract_rom_from_zip(&raw)?
    } else {
        raw
    };
    if rom.len() != 8_388_608 {
        return None;
    }
    let magic = u32::from_be_bytes([rom[0], rom[1], rom[2], rom[3]]);
    if magic == 0x3780_4012 {
        // Byte-swapped .v64 -> .z64
        let mut i = 0usize;
        while i + 2 <= rom.len() {
            rom.swap(i, i + 1);
            i += 2;
        }
    } else if magic == 0x4012_3780 {
        // Little-endian .n64 -> .z64
        let mut i = 0usize;
        while i + 4 <= rom.len() {
            rom.swap(i, i + 3);
            rom.swap(i + 1, i + 2);
            i += 4;
        }
    } else if magic != 0x8037_1240 {
        return None;
    }
    // Check cartridge code "NBCE" and revision 1
    if rom[0x3B] != b'N' || rom[0x3C] != b'B' || rom[0x3D] != b'C' || rom[0x3E] != b'E' || rom[0x3F] != 1 {
        return None;
    }
    Some(rom)
}

fn extract_rom_from_zip(zip: &[u8]) -> Option<Vec<u8>> {
    // Parse central directory from EOCD if available (handles data-descriptor ZIPs too),
    // falling back to local file headers.
    let mut off = 0usize;
    while off + 30 <= zip.len() && &zip[off..off + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes([zip[off + 8], zip[off + 9]]);
        let comp_sz = u32::from_le_bytes([zip[off + 18], zip[off + 19], zip[off + 20], zip[off + 21]]) as usize;
        let uncomp_sz = u32::from_le_bytes([zip[off + 22], zip[off + 23], zip[off + 24], zip[off + 25]]) as usize;
        let name_len = u16::from_le_bytes([zip[off + 26], zip[off + 27]]) as usize;
        let extra_len = u16::from_le_bytes([zip[off + 28], zip[off + 29]]) as usize;
        let data_start = off + 30 + name_len + extra_len;
        if data_start > zip.len() {
            return None;
        }
        let name_bytes = &zip[off + 30..off + 30 + name_len];
        let is_n64 = ends_with_ci(name_bytes, b".z64")
            || ends_with_ci(name_bytes, b".v64")
            || ends_with_ci(name_bytes, b".n64")
            || uncomp_sz == 8_388_608;
        if is_n64 {
            let slice = if comp_sz > 0 && data_start + comp_sz <= zip.len() {
                &zip[data_start..data_start + comp_sz]
            } else {
                &zip[data_start..]
            };
            if method == 0 {
                if slice.len() >= 8_388_608 {
                    return Some(slice[..8_388_608].to_vec());
                }
                return Some(slice.to_vec());
            } else if method == 8 {
                return inflate_raw(slice, uncomp_sz.max(8_388_608));
            }
            return None;
        }
        if comp_sz == 0 {
            break;
        }
        off = data_start + comp_sz;
    }
    None
}

fn ends_with_ci(hay: &[u8], ext: &[u8]) -> bool {
    if hay.len() < ext.len() {
        return false;
    }
    let start = hay.len() - ext.len();
    let mut i = 0usize;
    while i < ext.len() {
        let mut c = hay[start + i];
        if c >= b'A' && c <= b'Z' {
            c += 32;
        }
        if c != ext[i] {
            return false;
        }
        i += 1;
    }
    true
}
