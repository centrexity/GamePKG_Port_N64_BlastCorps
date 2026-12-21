// SIMD-assisted SHA-1 verification for Blast Corps (USA) (Rev 1) ROM.
// Uses GamePKG compile-time SIMD (`simd_u32x4_add`) for final hash accumulation.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;

pub const BLAST_CORPS_US_V11_SHA1: [u8; 20] = [
    0x48, 0x3F, 0x71, 0x61, 0xAE, 0xA3, 0x9D, 0xE8, 0xB4, 0x5C,
    0x9F, 0xBC, 0x70, 0xA2, 0xC3, 0x88, 0x3C, 0x4D, 0xEA, 0x8C,
];

pub fn compute_sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let full_blocks = data.len() / 64;
    let mut b = 0usize;
    while b < full_blocks {
        let base = b * 64;
        compress(&data[base..base + 64], &mut h0, &mut h1, &mut h2, &mut h3, &mut h4);
        b += 1;
    }

    let rem = &data[full_blocks * 64..];
    let mut tail = [0u8; 128];
    let mut i = 0usize;
    while i < rem.len() {
        tail[i] = rem[i];
        i += 1;
    }
    tail[rem.len()] = 0x80;
    let total_tail = if rem.len() < 56 { 64 } else { 128 };
    let len_bytes = u64::to_be_bytes(bit_len);
    let mut k = 0usize;
    while k < 8 {
        tail[total_tail - 8 + k] = len_bytes[k];
        k += 1;
    }
    compress(&tail[..64], &mut h0, &mut h1, &mut h2, &mut h3, &mut h4);
    if total_tail == 128 {
        compress(&tail[64..128], &mut h0, &mut h1, &mut h2, &mut h3, &mut h4);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&u32::to_be_bytes(h0));
    out[4..8].copy_from_slice(&u32::to_be_bytes(h1));
    out[8..12].copy_from_slice(&u32::to_be_bytes(h2));
    out[12..16].copy_from_slice(&u32::to_be_bytes(h3));
    out[16..20].copy_from_slice(&u32::to_be_bytes(h4));
    out
}

fn compress(block: &[u8], h0: &mut u32, h1: &mut u32, h2: &mut u32, h3: &mut u32, h4: &mut u32) {
    let mut w = [0u32; 80];
    let mut i = 0usize;
    while i < 16 {
        let p = i * 4;
        w[i] = u32::from_be_bytes([block[p], block[p + 1], block[p + 2], block[p + 3]]);
        i += 1;
    }
    while i < 80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        i += 1;
    }

    let mut a = *h0;
    let mut b = *h1;
    let mut c = *h2;
    let mut d = *h3;
    let mut e = *h4;

    i = 0;
    while i < 80 {
        let (f, k) = if i < 20 {
            ((b & c) | ((!b) & d), 0x5A82_7999u32)
        } else if i < 40 {
            (b ^ c ^ d, 0x6ED9_EBA1u32)
        } else if i < 60 {
            ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32)
        } else {
            (b ^ c ^ d, 0xCA62_C1D6u32)
        };
        let temp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(w[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = temp;
        i += 1;
    }

    let sum = gamepkg::simd_u32x4_add([*h0, *h1, *h2, *h3], [a, b, c, d]);
    *h0 = sum[0];
    *h1 = sum[1];
    *h2 = sum[2];
    *h3 = sum[3];
    *h4 = h4.wrapping_add(e);
}
