//! ROM access: header parsing and segment layout.
//!
//! Source: `blastcorps.us.v11.yaml` (splat) and the verified ROM
//! `roms/baserom.us.v11.z64` (SHA1
//! `483f7161aea39de8b45c9fbc70a2c3883c4dea8c`, US Rev 1).
//! Game data is read through the host ROM grant (`file_rom_view`,
//! op 19) at build/dev time — never embedded in git. In the dev
//! launcher the ROM file is read directly (dev launcher only);
//! in a package the same bytes arrive through the host grant (see
//! the `rom_from_host_grant` seam in `crate::gamepkg` usage in
//! `lib.rs`). Unit tests read the ROM file directly: tests run on
//! the dev machine, not in the package.

/// Expected SHA1 of the user's US Rev 1 ROM, as hex text.
pub const EXPECTED_ROM_SHA1_HEX: &str = "483f7161aea39de8b45c9fbc70a2c3883c4dea8c";

/// ROM size in bytes (8 MiB).
pub const ROM_SIZE: usize = 8_388_608;

/// Splat segment offsets in the ROM file.
pub const HEADER_OFFSET: u32 = 0x0000_0000;
pub const BOOT_OFFSET: u32 = 0x0000_0040;
pub const INIT_OFFSET: u32 = 0x0000_1000;
pub const GAME_OFFSET: u32 = 0x0000_4CE0;

/// File offset of the offsets table at the start of the `game`
/// segment (the decompressed blob's `blast_offsets` segment).
pub const OFFSETS_TABLE_ROM: usize = 0x4CE0;
/// Size of the offsets table in bytes (4096 entries of 8 bytes).
pub const OFFSETS_TABLE_SIZE: usize = 0x8000;
/// Number of entries in the offsets table.
pub const OFFSETS_TABLE_ENTRIES: usize = 4096;

/// N64 ROM magic for a big-endian `.z64` image.
pub const ROM_MAGIC: u32 = 0x8037_1240;

/// Parsed ROM header (first 0x40 bytes).
pub struct RomHeader {
    pub magic: u32,
    pub clock_rate: u32,
    pub boot_address: u32,
    pub name: [u8; 20],
    pub cartridge_code: [u8; 4],
    pub version: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for RomHeader {
    fn clone(&self) -> Self {
        Self {
            magic: self.magic.clone(),
            clock_rate: self.clock_rate.clone(),
            boot_address: self.boot_address.clone(),
            name: self.name.clone(),
            cartridge_code: self.cartridge_code.clone(),
            version: self.version.clone(),
        }
    }
}
impl Copy for RomHeader {}
impl core::fmt::Debug for RomHeader {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RomHeader")
            .field("magic", &self.magic)
            .field("clock_rate", &self.clock_rate)
            .field("boot_address", &self.boot_address)
            .field("name", &self.name)
            .field("cartridge_code", &self.cartridge_code)
            .field("version", &self.version)
            .finish()
    }
}
impl PartialEq for RomHeader {
    fn eq(&self, other: &Self) -> bool {
        self.magic == other.magic && self.clock_rate == other.clock_rate && self.boot_address == other.boot_address && self.name == other.name && self.cartridge_code == other.cartridge_code && self.version == other.version
    }
}
impl Eq for RomHeader {}

impl RomHeader {
    /// Parse the 64-byte header. Fails on a short slice or a bad
    /// magic — a byte-swapped (`.v64`/`.n64`) image is rejected
    /// here rather than mis-parsed downstream.
    pub fn parse(bytes: &[u8]) -> Result<RomHeader, &'static str> {
        if bytes.len() < 64 {
            return Err("ROM header needs 64 bytes");
        }
        let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if magic != ROM_MAGIC {
            return Err("bad ROM magic: not a big-endian .z64 image");
        }
        let clock_rate = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        let boot_address = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        let mut name = [0u8; 20];
        name.copy_from_slice(&bytes[0x20..0x34]);
        // Cartridge code is at 0x3B..0x3F ("NBCE"); version is the
        // single byte at 0x3F (verified against the ROM hex dump).
        let mut cartridge_code = [0u8; 4];
        cartridge_code.copy_from_slice(&bytes[0x3B..0x3F]);
        Ok(RomHeader {
            magic,
            clock_rate,
            boot_address,
            name,
            cartridge_code,
            version: bytes[0x3F],
        })
    }

    /// True when this is the Blast Corps US Rev 1 image the port
    /// targets (title `Blast Corps`, code `NBCE`, version 1).
    pub fn is_blast_corps_us_v11(&self) -> bool {
        self.name[0] == b'B'
            && self.cartridge_code == [b'N', b'B', b'C', b'E']
            && self.version == 1
    }
}

/// A named segment of the ROM (top-level splat table) or of the
/// decompressed game blob (`segments::GAME_SEGMENTS`). `start` is a
/// ROM file offset for the top-level table and a decompressed-blob
/// offset for the game-blob table. `compressed` is true for `rzip`
/// (gzip) entries in the game-blob table.
pub struct Segment {
    pub name: &'static str,
    pub start: u32,
    pub compressed: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Segment {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            start: self.start.clone(),
            compressed: self.compressed.clone(),
        }
    }
}
impl Copy for Segment {}
impl core::fmt::Debug for Segment {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Segment")
            .field("name", &self.name)
            .field("start", &self.start)
            .field("compressed", &self.compressed)
            .finish()
    }
}
impl PartialEq for Segment {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.start == other.start && self.compressed == other.compressed
    }
}
impl Eq for Segment {}

pub const SEGMENTS: [Segment; 4] = [
    Segment {
        name: "header",
        start: HEADER_OFFSET,
        compressed: false,
    },
    Segment {
        name: "boot",
        start: BOOT_OFFSET,
        compressed: false,
    },
    Segment {
        name: "init",
        start: INIT_OFFSET,
        compressed: false,
    },
    Segment {
        name: "game",
        start: GAME_OFFSET,
        compressed: false,
    },
];

/// Find a top-level ROM segment by name.
pub fn find_segment(name: &str) -> Option<Segment> {
    let mut i = 0usize;
    while i < SEGMENTS.len() {
        if SEGMENTS[i].name == name {
            return Some(SEGMENTS[i]);
        }
        i += 1;
    }
    None
}

/// Byte slice of a top-level ROM segment: from its start to the
/// next segment's start (or the end of the ROM for `game`).
pub fn extract_segment<'a>(rom: &'a [u8], name: &str) -> Result<&'a [u8], &'static str> {
    let segment = find_segment(name).ok_or("unknown ROM segment")?;
    let mut end = rom.len() as u32;
    let mut i = 0usize;
    while i < SEGMENTS.len() {
        if SEGMENTS[i].start > segment.start && SEGMENTS[i].start < end {
            end = SEGMENTS[i].start;
        }
        i += 1;
    }
    let start = segment.start as usize;
    if start > rom.len() || (end as usize) > rom.len() || start > end as usize {
        return Err("ROM segment outside image");
    }
    Ok(&rom[start..end as usize])
}

/// Find a segment of the decompressed game blob by name
/// (`game/game.us.v11.yaml` layout).
pub fn find_game_segment(name: &str) -> Option<Segment> {
    let table = crate::n64::segments::GAME_SEGMENTS;
    let mut i = 0usize;
    while i < table.len() {
        if table[i].name == name {
            return Some(table[i]);
        }
        i += 1;
    }
    None
}

/// Byte slice of a decompressed game-blob segment: from its start
/// to the next segment's start (or the end of the blob).
pub fn game_blob_segment<'a>(blob: &'a [u8], name: &str) -> Result<&'a [u8], &'static str> {
    let table = crate::n64::segments::GAME_SEGMENTS;
    let mut index = 0usize;
    let mut found = false;
    while index < table.len() {
        if table[index].name == name {
            found = true;
            break;
        }
        index += 1;
    }
    if !found {
        return Err("unknown game-blob segment");
    }
    let start = table[index].start as usize;
    let mut end = blob.len();
    if index + 1 < table.len() && (table[index + 1].start as usize) < end {
        end = table[index + 1].start as usize;
    }
    if start > blob.len() || start > end {
        return Err("game-blob segment outside blob");
    }
    Ok(&blob[start..end])
}

/// One entry of the offsets table at ROM 0x4CE0 (4096 entries
/// of 8 bytes: `{start u32 BE, compressed_size u16 BE,
/// blast_type u16 BE}`).
///
/// Resolved in Phase 3 (`n64::blast`): the compressed data is
/// at ROM `0x4CE0 + start` (the game-blob yaml offsets are ROM
/// offsets minus 0x4CE0); `size` is the compressed size in
/// bytes; `tag` is the blast decoder type — 0 memcpy, 1 RGBA16,
/// 2 RGBA32, 3 IA8, 4 IA16 (LUT), 5 RGBA32 (LUT), 6 IA8 variant.
/// The table covers ROM 0xCCE0..0x350948 only (3665 nonzero-size
/// entries); attract images and sound banks are plain ROM
/// segments loaded by address, not table entries. The first
/// entry (start 0x8000, size 256, type 0) is the 256-byte LUT
/// at ROM 0xCCE0.
pub struct OffsetsEntry {
    pub offset: u32,
    pub size: u32,
    pub tag: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for OffsetsEntry {
    fn clone(&self) -> Self {
        Self {
            offset: self.offset.clone(),
            size: self.size.clone(),
            tag: self.tag.clone(),
        }
    }
}
impl Copy for OffsetsEntry {}
impl core::fmt::Debug for OffsetsEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OffsetsEntry")
            .field("offset", &self.offset)
            .field("size", &self.size)
            .field("tag", &self.tag)
            .finish()
    }
}
impl PartialEq for OffsetsEntry {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset && self.size == other.size && self.tag == other.tag
    }
}
impl Eq for OffsetsEntry {}

/// Parse the offsets table out of a ROM image.
pub fn offsets_table(rom: &[u8]) -> Result<Vec<OffsetsEntry>, &'static str> {
    if rom.len() < OFFSETS_TABLE_ROM + OFFSETS_TABLE_SIZE {
        return Err("ROM too short for offsets table");
    }
    let mut out: Vec<OffsetsEntry> = Vec::new();
    let mut i = 0usize;
    while i < OFFSETS_TABLE_ENTRIES {
        let base = OFFSETS_TABLE_ROM + i * 8;
        let offset = u32::from_be_bytes([rom[base], rom[base + 1], rom[base + 2], rom[base + 3]]);
        let word = u32::from_be_bytes([rom[base + 4], rom[base + 5], rom[base + 6], rom[base + 7]]);
        out.push(OffsetsEntry {
            offset,
            size: word >> 16,
            tag: word & 0xFFFF,
        });
        i += 1;
    }
    Ok(out)
}


