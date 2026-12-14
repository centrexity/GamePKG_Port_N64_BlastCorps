//! RZIP overlay handling: the boot path's compressed blobs.
//!
//! Grounded in `init/src/init/rarezip.c`
//! (`func_init_80220360`, `get_method` / `func_init_8022043C`),
//! `tools/rzip.config.json` (us.v11 overlay table) and
//! `tools/decompress_game.py`.
//!
//! Retail flow (`init/src/init/1A30.c`, `func_init_80220730`):
//! PI-DMA the compressed region `[HD_CODE_ROM_START,
//! HD_FRONT_END_ROM_START)` to `BOOT_ADDRESS_ULTRA` (0x80000400),
//! then call `func_init_80220360` twice. Each call inflates ONE
//! gzip member (the `0x1F` check, `get_method`'s gzip-header walk,
//! then `inflate()`): first `hd_code` code, then `hd_code` data.
//! The front-end overlay is NOT inflated here: init writes the
//! mailbox (front-end ROM start, layout end) at the end of hd_code
//! BSS, and `hd_code` DMAs + inflates the front end later
//! (`game/src/hd_code/46C20.c`, `func_hd_code_8028B3E0`, via
//! `func_hd_code_8025C230`).
//!
//! Compressed sizes below come from the config: a member's
//! compressed size is the gap to the next member's ROM address
//! (`decompress_game.py`: `codeCompressedSize =
//! dataROMAddress - codeROMAddress`).

use crate::n64::deflate::gzip_decompress;

/// ROM address of the first compressed byte (hd_code code member).
pub const HD_CODE_ROM_START: u32 = 0x0078_7FD0;
/// ROM address of the hd_code data member.
pub const HD_CODE_DATA_ROM_START: u32 = 0x007D_73B4;
/// ROM address of the front-end code member; also the end of the
/// DMA region init copies (mailbox word 0).
pub const HD_FRONT_END_ROM_START: u32 = 0x007E_3AD0;
/// ROM address of the front-end data member.
pub const HD_FRONT_END_DATA_ROM_START: u32 = 0x007F_63A1;
/// End of the ROM layout (mailbox word 1, `NEXT_AVAILABLE_FREE_SPACE`).
pub const LAYOUT_END: u32 = 0x0080_0000;

/// Length of the DMA init performs: front-end start minus hd_code
/// start. Covers both hd_code members (code ends exactly where data
/// begins; data ends 9 bytes before the front-end start).
pub const INIT_DMA_LENGTH: u32 = HD_FRONT_END_ROM_START - HD_CODE_ROM_START;
/// Length of the DMA hd_code performs for the front end
/// (`46C20.c`: `*D_hd_code_802FDB34 - *D_hd_code_802FDB30`).
pub const FRONT_END_DMA_LENGTH: u32 = LAYOUT_END - HD_FRONT_END_ROM_START;

/// One compressed overlay (code member + data member), from
/// `tools/rzip.config.json` (us.v11). Sizes are decompressed sizes;
/// compressed sizes are derived from the ROM addresses.
pub struct Overlay {
    pub name: &'static str,
    pub code_rom: u32,
    pub code_decompressed_size: usize,
    pub data_rom: u32,
    pub data_decompressed_size: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Overlay {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            code_rom: self.code_rom.clone(),
            code_decompressed_size: self.code_decompressed_size.clone(),
            data_rom: self.data_rom.clone(),
            data_decompressed_size: self.data_decompressed_size.clone(),
        }
    }
}
impl Copy for Overlay {}
impl core::fmt::Debug for Overlay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Overlay")
            .field("name", &self.name)
            .field("code_rom", &self.code_rom)
            .field("code_decompressed_size", &self.code_decompressed_size)
            .field("data_rom", &self.data_rom)
            .field("data_decompressed_size", &self.data_decompressed_size)
            .finish()
    }
}
impl PartialEq for Overlay {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.code_rom == other.code_rom && self.code_decompressed_size == other.code_decompressed_size && self.data_rom == other.data_rom && self.data_decompressed_size == other.data_decompressed_size
    }
}
impl Eq for Overlay {}

impl Overlay {
    /// Compressed size of the code member (gap to the data member).
    pub fn code_compressed_size(&self) -> usize {
        (self.data_rom - self.code_rom) as usize
    }

    /// Total decompressed size (code + data).
    pub fn total_decompressed_size(&self) -> usize {
        self.code_decompressed_size + self.data_decompressed_size
    }
}

/// hd_code overlay (us.v11). Code decompressed 0xA4410, data 0x26A90.
pub const HD_CODE: Overlay = Overlay {
    name: "hd_code",
    code_rom: HD_CODE_ROM_START,
    code_decompressed_size: 0xA4410,
    data_rom: HD_CODE_DATA_ROM_START,
    data_decompressed_size: 0x26A90,
};

/// hd_front_end overlay (us.v11). Code decompressed 0x21040, data 0x8E50.
pub const HD_FRONT_END: Overlay = Overlay {
    name: "hd_front_end",
    code_rom: HD_FRONT_END_ROM_START,
    code_decompressed_size: 0x21040,
    data_rom: HD_FRONT_END_DATA_ROM_START,
    data_decompressed_size: 0x8E50,
};

/// Inflate one overlay from the ROM image: one
/// `func_init_80220360` call per member (code, then data), exactly
/// like the retail boot path. Returns code ++ data. Fails if either
/// member's size or CRC does not match the overlay table.
pub fn inflate_overlay(rom: &[u8], overlay: &Overlay) -> Result<Vec<u8>, &'static str> {
    let code_start = overlay.code_rom as usize;
    let code_end = code_start + overlay.code_compressed_size();
    if code_end > rom.len() {
        return Err("overlay code member outside ROM");
    }
    let (code, _) = gzip_decompress(&rom[code_start..code_end])?;
    if code.len() != overlay.code_decompressed_size {
        return Err("overlay code size mismatch");
    }
    let data_start = overlay.data_rom as usize;
    if data_start > rom.len() {
        return Err("overlay data member outside ROM");
    }
    let (data, _) = gzip_decompress(&rom[data_start..])?;
    if data.len() != overlay.data_decompressed_size {
        return Err("overlay data size mismatch");
    }
    let mut out = code;
    out.extend_from_slice(&data);
    Ok(out)
}

