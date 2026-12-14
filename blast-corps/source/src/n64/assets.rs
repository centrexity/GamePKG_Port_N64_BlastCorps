//! Front-end assets extracted from the user's ROM.
//!
//! The title/intro images are gzip (RZIP) members in the ROM,
//! decompressed with the port's own `deflate::gzip_decompress`
//! (the same path Phase 1 used for the overlays). Their ROM file
//! offsets and decompressed sizes were verified against the ROM
//! in Phase 1 and are re-asserted by the tests here:
//! - titlelogo_usa 0x487050 → 35840 bytes = 280x64 RGBA16
//! - titlepicture_usa 0x489E70 → 48672 bytes = 156x156 RGBA16
//! - nink 0x48F5A0 → 8192 bytes = 256x32 IA8
//! - 64k 0x48F970 → 960 bytes = 40x24 IA8
//! - copyrightLogo 0x48FA70 → 4096 bytes = 256x16 IA8
//!
//! The logo models (usa_star, ninlogo, reflectlogo) are NOT
//! plain images — their decompressed sizes are not rectangular
//! pixel counts — they are model/display-list data driven by the
//! E5FA0 helpers, which are still GLOBAL_ASM. They are not
//! extracted here; the intro draws a modelled placeholder (see
//! `n64::intro`).
//!
//! Backdrops (attract2/3/4) are blast-compressed (DMA type 2,
//! `802C4070`), whose format is still open — the port renders a
//! modelled backdrop instead (see `render::draw_backdrop_modelled`).

use crate::n64::deflate::gzip_decompress;

/// ROM file offset of the title logo gzip member.
pub const TITLE_LOGO_ROM_OFFSET: usize = 0x487050;
/// Title logo dimensions (280x64 RGBA16 = 35840 bytes).
pub const TITLE_LOGO_W: usize = 280;
pub const TITLE_LOGO_H: usize = 64;
pub const TITLE_LOGO_SIZE: usize = TITLE_LOGO_W * TITLE_LOGO_H * 2;

/// ROM file offset of the title picture gzip member.
pub const TITLE_PICTURE_ROM_OFFSET: usize = 0x489E70;
/// Title picture dimensions (156x156 RGBA16 = 48672 bytes).
pub const TITLE_PICTURE_W: usize = 156;
pub const TITLE_PICTURE_H: usize = 156;
pub const TITLE_PICTURE_SIZE: usize = TITLE_PICTURE_W * TITLE_PICTURE_H * 2;

/// ROM file offset of the nink gzip member.
pub const NINK_ROM_OFFSET: usize = 0x48F5A0;
/// nink dimensions (256x32 IA8 = 8192 bytes).
pub const NINK_W: usize = 256;
pub const NINK_H: usize = 32;
pub const NINK_SIZE: usize = NINK_W * NINK_H;

/// ROM file offset of the 64k gzip member.
pub const SIXTYFOURK_ROM_OFFSET: usize = 0x48F970;
/// 64k dimensions (40x24 IA8 = 960 bytes).
pub const SIXTYFOURK_W: usize = 40;
pub const SIXTYFOURK_H: usize = 24;
pub const SIXTYFOURK_SIZE: usize = SIXTYFOURK_W * SIXTYFOURK_H;

/// ROM file offset of the copyright logo gzip member.
pub const COPYRIGHT_LOGO_ROM_OFFSET: usize = 0x48FA70;
/// copyrightLogo dimensions (256x16 IA8 = 4096 bytes).
pub const COPYRIGHT_LOGO_W: usize = 256;
pub const COPYRIGHT_LOGO_H: usize = 16;
pub const COPYRIGHT_LOGO_SIZE: usize = COPYRIGHT_LOGO_W * COPYRIGHT_LOGO_H;

/// The front-end images, decompressed from the ROM once at
/// startup. Held outside `PortState` (which stays small) and
/// passed to `tick()` by reference.
pub struct FrontEndAssets {
    /// Title logo, 280x64 RGBA16 big-endian u16 pixels.
    pub title_logo: Vec<u16>,
    /// Title picture, 156x156 RGBA16 big-endian u16 pixels.
    pub title_picture: Vec<u16>,
    /// nink, 256x32 IA8 bytes.
    pub nink: Vec<u8>,
    /// 64k, 40x24 IA8 bytes.
    pub sixtyfourk: Vec<u8>,
    /// copyrightLogo, 256x16 IA8 bytes.
    pub copyright_logo: Vec<u8>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for FrontEndAssets {
    fn clone(&self) -> Self {
        Self {
            title_logo: self.title_logo.clone(),
            title_picture: self.title_picture.clone(),
            nink: self.nink.clone(),
            sixtyfourk: self.sixtyfourk.clone(),
            copyright_logo: self.copyright_logo.clone(),
        }
    }
}
impl core::fmt::Debug for FrontEndAssets {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FrontEndAssets")
            .field("title_logo", &self.title_logo)
            .field("title_picture", &self.title_picture)
            .field("nink", &self.nink)
            .field("sixtyfourk", &self.sixtyfourk)
            .field("copyright_logo", &self.copyright_logo)
            .finish()
    }
}

/// ROM file offset of the model table: 512 x u32 big-endian
/// offsets from the table's own start (ASSETS.md).
/// `func_802A2BB0` DMAs it; `func_802A2A98` loads model `i`
/// from entry `i` to `i+1`. The 278 models live at 0x6ECCC0
/// as gzip pairs (model + display list); the first gzip member
/// is the model. The table's first entry is 0x800 (the table
/// itself is 512*4 = 2048 bytes), so model 0 starts exactly
/// at 0x6ECCC0.
pub const MODEL_TABLE_ROM_OFFSET: usize = 0x6EC4C0;
/// Entries in the model table (512; only the first 278 hold
/// models — later entries repeat the last offset, giving an
/// empty span).
pub const MODEL_TABLE_ENTRIES: usize = 512;
/// Byte offset of the dollar value inside a decompressed model
/// (the `Model.unk8` field: the money a demolished building of
/// that model is worth).
pub const MODEL_VALUE_OFFSET: usize = 8;

/// Dollar value of one demolished building of model `kind`
/// (`Model.unk8`, read from the ROM's model table). A building's
/// `kind` is its model index. Returns `None` when the kind is
/// out of the table, the span is empty, or the model does not
/// decompress to at least `MODEL_VALUE_OFFSET + 4` bytes — the
/// caller falls back to the flat modelled value then.
///
/// Verified against the ROM: level 6 (Salvage Wharf) kinds
/// 106-110 and 150-155 read $40,000 and kind 156 reads
/// $250,000, totalling $1,250,000 for its 26 buildings against
/// the $1,000,000 target — the modelled flat $10,000 gave only
/// $240,000 for the 24 the driver destroyed, which is why the
/// level could not complete.
pub fn model_dollar_value(rom: &[u8], kind: u16) -> Option<u32> {
    let kind = kind as usize;
    if kind + 1 >= MODEL_TABLE_ENTRIES {
        return None;
    }
    let table = MODEL_TABLE_ROM_OFFSET;
    if table + (kind + 2) * 4 > rom.len() {
        return None;
    }
    let off = |i: usize| -> u32 {
        u32::from_be_bytes([
            rom[table + i * 4],
            rom[table + i * 4 + 1],
            rom[table + i * 4 + 2],
            rom[table + i * 4 + 3],
        ])
    };
    let start = table + off(kind) as usize;
    let end = table + off(kind + 1) as usize;
    if end <= start || end > rom.len() {
        return None;
    }
    let (model, _) = gzip_decompress(&rom[start..end]).ok()?;
    if model.len() < MODEL_VALUE_OFFSET + 4 {
        return None;
    }
    Some(u32::from_be_bytes([
        model[MODEL_VALUE_OFFSET],
        model[MODEL_VALUE_OFFSET + 1],
        model[MODEL_VALUE_OFFSET + 2],
        model[MODEL_VALUE_OFFSET + 3],
    ]))
}

fn decompress_rgba16(rom: &[u8], offset: usize, expected: usize) -> Result<Vec<u16>, &'static str> {
    if offset >= rom.len() {
        return Err("asset offset past end of ROM");
    }
    let (bytes, _used) = gzip_decompress(&rom[offset..])?;
    if bytes.len() != expected {
        return Err("asset decompressed size mismatch");
    }
    let mut out = Vec::with_capacity(expected / 2);
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        out.push(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        i += 2;
    }
    Ok(out)
}

fn decompress_ia8(rom: &[u8], offset: usize, expected: usize) -> Result<Vec<u8>, &'static str> {
    if offset >= rom.len() {
        return Err("asset offset past end of ROM");
    }
    let (bytes, _used) = gzip_decompress(&rom[offset..])?;
    if bytes.len() != expected {
        return Err("asset decompressed size mismatch");
    }
    Ok(bytes)
}

impl FrontEndAssets {
    /// Extract the front-end images from the ROM (`8025D0B0`
    /// loads titlepicture/titlelogo the same way, via gzip
    /// inflate with arg3 = 0xC).
    pub fn from_rom(rom: &[u8]) -> Result<FrontEndAssets, &'static str> {
        Ok(FrontEndAssets {
            title_logo: decompress_rgba16(rom, TITLE_LOGO_ROM_OFFSET, TITLE_LOGO_SIZE)?,
            title_picture: decompress_rgba16(rom, TITLE_PICTURE_ROM_OFFSET, TITLE_PICTURE_SIZE)?,
            nink: decompress_ia8(rom, NINK_ROM_OFFSET, NINK_SIZE)?,
            sixtyfourk: decompress_ia8(rom, SIXTYFOURK_ROM_OFFSET, SIXTYFOURK_SIZE)?,
            copyright_logo: decompress_ia8(rom, COPYRIGHT_LOGO_ROM_OFFSET, COPYRIGHT_LOGO_SIZE)?,
        })
    }
}

/// Decode one RGBA16 pixel (5/5/5/1) to RGBA8.
pub fn rgba16_to_rgba8(px: u16) -> u32 {
    let r = ((px >> 11) & 0x1F) as u32;
    let g = ((px >> 6) & 0x1F) as u32;
    let b = ((px >> 1) & 0x1F) as u32;
    let a = (px & 1) as u32;
    // Expand 5 bits to 8: (v << 3) | (v >> 2).
    let r8 = (r << 3) | (r >> 2);
    let g8 = (g << 3) | (g >> 2);
    let b8 = (b << 3) | (b >> 2);
    let a8 = if a != 0 { 0xFF } else { 0 };
    (r8 << 24) | (g8 << 16) | (b8 << 8) | a8
}

/// Decode one IA8 texel to RGBA8. N64 IA 8-bit packs 4 bits of
/// intensity (high nibble) and 4 bits of alpha (low nibble) per
/// byte (`intro.c` loads nink/64k as `G_IM_FMT_IA`,
/// `G_IM_SIZ_8b`; the 1-byte-per-pixel sizes confirm it:
/// 256x32 = 8192, 40x24 = 960). Nibbles expand to 8 bits by
/// replication (`v * 0x11`).
pub fn ia8_to_rgba8(px: u8) -> u32 {
    let i = ((px >> 4) as u32) * 0x11;
    let a = ((px & 0x0F) as u32) * 0x11;
    (i << 24) | (i << 16) | (i << 8) | a
}

/// `G_CC_MODULATEIA_PRIM`: the texel's intensity modulates the
/// prim colour and the texel's alpha modulates the prim alpha
/// (`intro.c` draws nink/64k this way). Returns RGBA8.
pub fn ia8_modulate(px: u8, prim_r: u8, prim_g: u8, prim_b: u8, prim_a: u8) -> u32 {
    let i = (px >> 4) as u32;
    let a = (px & 0x0F) as u32;
    let r = (prim_r as u32 * i) / 15;
    let g = (prim_g as u32 * i) / 15;
    let b = (prim_b as u32 * i) / 15;
    let alpha = (prim_a as u32 * a) / 15;
    (r << 24) | (g << 16) | (b << 8) | alpha
}

