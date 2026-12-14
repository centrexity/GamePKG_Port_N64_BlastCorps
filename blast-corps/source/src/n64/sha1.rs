//! SHA-1 (FIPS 180-1), pure Rust, no dependencies.
//!
//! The port needs hashes to prove decompression is byte-exact: the
//! ROM SHA-1, the init segment SHA-1, and the four decompressed
//! overlay members are all checked against values measured from the
//! user's ROM and the decomp's own `.sha1` files. This module is the
//! only hash in the port; it runs on the dev machine (tests and the
//! `--boot` run mode), never in the packaged guest tick path.

/// SHA-1 digest of `data`.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut block = [0u8; 64];
    let mut offset = 0usize;
    // Full 64-byte blocks straight from the input.
    while offset + 64 <= data.len() {
        block.copy_from_slice(&data[offset..offset + 64]);
        compress(&mut h, &block);
        offset += 64;
    }
    // Tail: remaining bytes, 0x80, zero pad, 64-bit big-endian length.
    let mut tail_len = 0usize;
    while offset < data.len() {
        block[tail_len] = data[offset];
        tail_len += 1;
        offset += 1;
    }
    block[tail_len] = 0x80;
    tail_len += 1;
    if tail_len > 56 {
        while tail_len < 64 {
            block[tail_len] = 0;
            tail_len += 1;
        }
        compress(&mut h, &block);
        tail_len = 0;
    }
    while tail_len < 56 {
        block[tail_len] = 0;
        tail_len += 1;
    }
    block[56..64].copy_from_slice(&bit_len.to_be_bytes());
    compress(&mut h, &block);
    let mut out = [0u8; 20];
    let mut i = 0usize;
    while i < 5 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
        i += 1;
    }
    out
}

fn compress(h: &mut [u32; 5], block: &[u8; 64]) {
    let mut w = [0u32; 80];
    let mut i = 0usize;
    while i < 16 {
        w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
        i += 1;
    }
    while i < 80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        i += 1;
    }
    let mut a = h[0];
    let mut b = h[1];
    let mut c = h[2];
    let mut d = h[3];
    let mut e = h[4];
    let mut t = 0usize;
    while t < 80 {
        let (f, k) = if t < 20 {
            ((b & c) | ((!b) & d), 0x5A827999u32)
        } else if t < 40 {
            (b ^ c ^ d, 0x6ED9EBA1u32)
        } else if t < 60 {
            ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32)
        } else {
            (b ^ c ^ d, 0xCA62C1D6u32)
        };
        let tmp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(w[t]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = tmp;
        t += 1;
    }
    h[0] = h[0].wrapping_add(a);
    h[1] = h[1].wrapping_add(b);
    h[2] = h[2].wrapping_add(c);
    h[3] = h[3].wrapping_add(d);
    h[4] = h[4].wrapping_add(e);
}

/// Lowercase hex of a digest, for printing and test comparisons.
pub fn hex_digest(digest: &[u8; 20]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < digest.len() {
        let byte = digest[i];
        let hi = byte >> 4;
        let lo = byte & 0x0F;
        out.push(char::from_digit(hi as u32, 16).unwrap_or('0'));
        out.push(char::from_digit(lo as u32, 16).unwrap_or('0'));
        i += 1;
    }
    out
}

