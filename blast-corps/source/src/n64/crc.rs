//! Controller Pak CRC, byte-exact port of `io/crc.c`.
//!
//! `__osContDataCrc` is the CRC-8 (poly 133 / 0x85) the N64
//! controller library computes over each 32-byte chunk of a pak
//! note. The pak checksum (`pak.c` `801F75A4` / `801F76E4`) sums
//! one CRC byte per 32-byte chunk into the last four bytes of the
//! region; see `n64::pak`.

/// CRC-8, polynomial 133 (0x85), over exactly 32 bytes.
///
/// Port of `__osContDataCrc` (`io/crc.c`):
/// ```c
/// temp = 0;
/// for (i = 0; i < 32; i++, data++) {
///     for (j = 7; j >= 0; j--) {
///         temp2 = (temp & 0x80) ? 133 : 0;
///         temp <<= 1;
///         temp |= (i == 32) ? 0 : ((*data >> j) & 1);
///         temp ^= temp2;
///     }
/// }
/// return temp;
/// ```
/// Note the loop runs `i` from 0 to 31, so the `(i == 32)` branch
/// never fires; the byte read is always `(*data >> j) & 1`. The
/// port keeps the same arithmetic: `temp` is a `u8` that wraps on
/// the shift, exactly like the C `u8`.
pub fn cont_data_crc(data: &[u8; 32]) -> u8 {
    let mut temp: u8 = 0;
    let mut i = 0usize;
    while i < 32 {
        let mut j = 7i32;
        while j >= 0 {
            let temp2: u8 = if temp & 0x80 != 0 { 133 } else { 0 };
            temp <<= 1;
            temp |= (data[i] >> j) & 1;
            temp ^= temp2;
            j -= 1;
        }
        i += 1;
    }
    temp
}

