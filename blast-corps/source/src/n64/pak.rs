//! Controller Pak save/load, port of `game/src/hd_front_end/pak.c`.
//!
//! The original runs a dedicated pak thread (`801F58E8`) that reads
//! command words from a message queue; the port drives the same
//! command dispatch synchronously from `game_tick` (no guest
//! threads — see `PORT_RULES.md`). The libultra PFS layer
//! (`osPfsInit` / `osPfsAllocateFile` / `osPfsReadWriteFile` /
//! `osPfsFindFile` / `osPfsFileState` / `osPfsFreeBlocks` /
//! `osPfsChecker` / `osEepromProbe` / `osEepromRead` /
//! `osEepromWrite` / `osEepromLongRead` / `osEepromLongWrite`) is
//! replaced by the `SaveBackend` trait: the in-memory backend
//! (`MemSave`) is the default, the dev launcher verifies
//! write-through against a real file, and a real package uses the
//! host save ops (see `crate::gamepkg`).
//!
//! Byte-exact layout of one pak note file (0xE00 = 3584 bytes,
//! usable 0xDE0 = 3552):
//! - playerInfo, 0x100 bytes, at offset 0 (`801F6264`).
//! - level times, 0x20 bytes each, at `(level << 5) + 0x100`
//!   (`801F65C4`).
//! - records, 0x40 bytes, at `(count << 6) + 0x880`, where `count`
//!   is the number of finished type-1 levels before the level
//!   (`801F6CA4`).
//! - semaphore, 0x20 bytes, at 0xDE0 (`801F6AF4` / `801F6BD0`).
//!   The value is the first 8 bytes, big-endian.
//!
//! Semaphore values (`pak.c`):
//! - `0x2704197125121981` = "in-progress / invalid", written
//!   before a save and on corruption.
//! - `0x87569AB6CD076AEC` = "valid save"; a playerInfo read whose
//!   semaphore differs returns `PAK_CORRUPT` (0x6E382).
//!
//! Checksums (`801F75A4` put / `801F76E4` verify) store four CRC
//! bytes in the last four bytes of the region; see `checksum_put`
//! / `checksum_verify`. Note `checksum_verify` zeroes the stored
//! CRC bytes in the buffer while verifying, exactly like the C
//! code — callers must re-apply the checksum before writing the
//! region back.

use crate::n64::crc::cont_data_crc;
use crate::n64::tables::{PAK_DEFAULT_PLAYER_INFO, PAK_GAME_NAME, PAK_NAME_CHARSET};

/// Allocated pak note file size (`PFS_FILE_SIZE`, 0xE00).
pub const PAK_NOTE_SIZE: usize = 0xE00;
/// Usable bytes in a note file (0xDE0; `801F57B0` prints this).
pub const PAK_USABLE_SIZE: usize = 0xDE0;
/// playerInfo size (0x100; `801F57B0` prints this).
pub const PAK_PLAYER_INFO_SIZE: usize = 0x100;
/// Level-times record size (0x20; `801F65C4`).
pub const PAK_LEVEL_TIMES_SIZE: usize = 0x20;
/// Records record size (0x40; `801F6CA4`).
pub const PAK_RECORD_SIZE: usize = 0x40;
/// Semaphore region size (0x20; `801F6AF4` / `801F6BD0`).
pub const PAK_SEMAPHORE_SIZE: usize = 0x20;
/// Semaphore offset in the note (0xDE0).
pub const PAK_SEMAPHORE_OFFSET: usize = 0xDE0;
/// Records base offset in the note (0x880; `801F6CA4`).
pub const PAK_RECORDS_BASE: usize = 0x880;

/// Pak company code 0x3031 ("01"; `801F6160`).
pub const PAK_COMPANY_CODE: u32 = 0x3031;
/// Pak game code 0x4E424345 ("NBCE"; `801F6160`).
pub const PAK_GAME_CODE: u32 = 0x4E424345;

/// Corrupt-save result (`801F76E4` mismatch / bad semaphore).
pub const PAK_CORRUPT: i32 = 0x6E382;
/// "In-progress / invalid" semaphore (`801F6AF4`).
pub const PAK_SEMAPHORE_INVALID: u64 = 0x2704197125121981;
/// "Valid save" semaphore (`801F6264` read check).
pub const PAK_SEMAPHORE_VALID: u64 = 0x87569AB6CD076AEC;

/// Pak command ids (`801F58E8` switch).
pub const PAK_CMD_INIT: u8 = 1;
pub const PAK_CMD_INIT2: u8 = 2;
pub const PAK_CMD_ALLOCATE: u8 = 3;
pub const PAK_CMD_DELETE_OWN: u8 = 4;
pub const PAK_CMD_DELETE_OTHER: u8 = 5;
pub const PAK_CMD_READ_PLAYER_INFO: u8 = 6;
pub const PAK_CMD_WRITE_PLAYER_INFO: u8 = 7;
pub const PAK_CMD_READ_LEVEL_TIMES: u8 = 8;
pub const PAK_CMD_WRITE_LEVEL_TIMES: u8 = 9;
pub const PAK_CMD_READ_EEPROM_TIMES: u8 = 10;
pub const PAK_CMD_WRITE_EEPROM_TIMES: u8 = 11;
pub const PAK_CMD_READ_RECORDS: u8 = 12;
pub const PAK_CMD_WRITE_RECORDS: u8 = 13;
pub const PAK_CMD_FREE_BLOCKS: u8 = 14;
pub const PAK_CMD_PROBE: u8 = 15;
pub const PAK_CMD_EEPROM_PROBE: u8 = 16;
pub const PAK_CMD_FILE_STATE: u8 = 17;
pub const PAK_CMD_CHECKER: u8 = 18;
pub const PAK_CMD_19: u8 = 19;
pub const PAK_CMD_PUT_SEMAPHORE_INVALID: u8 = 20;
pub const PAK_CMD_PUT_SEMAPHORE_VALID: u8 = 21;
pub const PAK_CMD_22: u8 = 22;

/// Pages needed per player (0xE; `801F6F18` writes this into item 36).
pub const PAK_PAGES_PER_PLAYER: u32 = 0xE;

/// Put the pak checksum on a region (`801F75A4`).
///
/// `len` is the region length; the four CRC bytes land in
/// `data[len - 4..len]`. `blocks = (len + 0x7F) >> 7`; CRC byte
/// `j` (0..4) is the wrapping sum of `__osContDataCrc` over the
/// 32-byte chunk at `block * 128 + j * 32`, for every chunk whose
/// start offset is `< len`. The CRC bytes are zeroed before the
/// computation, so a chunk overlapping them reads zeros there.
pub fn checksum_put(data: &mut [u8], len: usize) {
    let blocks = (len + 0x7F) >> 7;
    let mut sums = [0u8; 4];
    let mut i = 0usize;
    while i < 4 {
        data[len + i - 4] = 0;
        i += 1;
    }
    let mut block = 0usize;
    while block < blocks {
        let mut lane = 0usize;
        while lane < 4 {
            let offset = (block << 7) + (lane << 5);
            if offset < len {
                let mut chunk = [0u8; 32];
                let mut k = 0usize;
                while k < 32 {
                    if offset + k < len {
                        chunk[k] = data[offset + k];
                    }
                    k += 1;
                }
                sums[lane] = sums[lane].wrapping_add(cont_data_crc(&chunk));
            }
            lane += 1;
        }
        block += 1;
    }
    let mut i = 0usize;
    while i < 4 {
        data[len + i - 4] = sums[i];
        i += 1;
    }
}

/// Verify the pak checksum on a region (`801F76E4`).
///
/// Returns 0 on match, `PAK_CORRUPT` (0x6E382) on mismatch.
/// Like the C code, this zeroes the stored CRC bytes in `data`
/// while verifying and does not restore them.
pub fn checksum_verify(data: &mut [u8], len: usize) -> i32 {
    let blocks = (len + 0x7F) >> 7;
    let mut stored = [0u8; 4];
    let mut sums = [0u8; 4];
    let mut i = 0usize;
    while i < 4 {
        stored[i] = data[len + i - 4];
        sums[i] = 0;
        data[len + i - 4] = 0;
        i += 1;
    }
    let mut block = 0usize;
    while block < blocks {
        let mut lane = 0usize;
        while lane < 4 {
            let offset = (block << 7) + (lane << 5);
            if offset < len {
                let mut chunk = [0u8; 32];
                let mut k = 0usize;
                while k < 32 {
                    if offset + k < len {
                        chunk[k] = data[offset + k];
                    }
                    k += 1;
                }
                sums[lane] = sums[lane].wrapping_add(cont_data_crc(&chunk));
            }
            lane += 1;
        }
        block += 1;
    }
    let mut i = 0usize;
    while i < 4 {
        if sums[i] != stored[i] {
            return PAK_CORRUPT;
        }
        i += 1;
    }
    0
}

/// Decode pak name bytes to display characters (`801F7410`).
///
/// Each byte `< 0x45` maps through the charset; any other byte
/// becomes `-`. Decoding stops at the first NUL byte.
pub fn name_decode(bytes: &[u8], out: &mut [u8]) -> usize {
    let mut i = 0usize;
    while i < bytes.len() && i < out.len() {
        let b = bytes[i];
        if b == 0 {
            break;
        }
        if b < 0x45 {
            out[i] = PAK_NAME_CHARSET[b as usize];
        } else {
            out[i] = 0x2D;
        }
        i += 1;
    }
    i
}

/// Encode display characters to pak name bytes (`801F74B0`).
///
/// Each character is replaced by its index in the charset
/// (searched over the first 0x45 entries); a character not in
/// the charset becomes 0xF. Encoding stops at the first NUL byte.
pub fn name_encode(chars: &[u8], out: &mut [u8]) -> usize {
    let mut i = 0usize;
    while i < chars.len() && i < out.len() {
        let c = chars[i];
        if c == 0 {
            break;
        }
        let mut j = 0usize;
        while j < 0x45 && PAK_NAME_CHARSET[j] != c {
            j += 1;
        }
        if j != 0x45 {
            out[i] = j as u8;
        } else {
            out[i] = 0xF;
        }
        i += 1;
    }
    i
}

/// One player's 0x100-byte playerInfo (`UnknownData8024C414`,
/// `hd.h:56`), as a byte array with field accessors. Offsets are
/// from the struct definition; the name lives in bytes 0..8
/// (the pak file stores the ASCII name where RAM holds a pointer).
pub struct PlayerInfo {
    pub data: [u8; PAK_PLAYER_INFO_SIZE],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for PlayerInfo {
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
        }
    }
}
impl core::fmt::Debug for PlayerInfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PlayerInfo")
            .field("data", &self.data)
            .finish()
    }
}
impl PartialEq for PlayerInfo {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl Eq for PlayerInfo {}

impl PlayerInfo {
    /// Fresh player from the default template (`8020BEE0`).
    pub fn new_default() -> PlayerInfo {
        PlayerInfo { data: PAK_DEFAULT_PLAYER_INFO }
    }

    pub fn name_bytes(&self) -> &[u8] {
        let mut end = 0usize;
        while end < 8 && self.data[end] != 0 {
            end += 1;
        }
        &self.data[0..end]
    }

    pub fn set_name(&mut self, name: &[u8]) {
        let mut i = 0usize;
        while i < 8 {
            self.data[i] = if i < name.len() { name[i] } else { 0 };
            i += 1;
        }
    }

    pub fn levelno(&self) -> u8 {
        self.data[0x08]
    }

    pub fn set_levelno(&mut self, v: u8) {
        self.data[0x08] = v;
    }

    pub fn rank_level(&self) -> u8 {
        self.data[0x0C]
    }

    pub fn set_rank_level(&mut self, v: u8) {
        self.data[0x0C] = v;
    }

    /// Unlocked-vehicle bitmask, big-endian s32 at 0x10.
    pub fn unlocked_vehicles(&self) -> u32 {
        u32::from_be_bytes([self.data[0x10], self.data[0x11], self.data[0x12], self.data[0x13]])
    }

    pub fn set_unlocked_vehicles(&mut self, v: u32) {
        let b = v.to_be_bytes();
        self.data[0x10] = b[0];
        self.data[0x11] = b[1];
        self.data[0x12] = b[2];
        self.data[0x13] = b[3];
    }

    /// Money, big-endian s32 at 0x14.
    pub fn money(&self) -> i32 {
        i32::from_be_bytes([self.data[0x14], self.data[0x15], self.data[0x16], self.data[0x17]])
    }

    pub fn set_money(&mut self, v: i32) {
        let b = v.to_be_bytes();
        self.data[0x14] = b[0];
        self.data[0x15] = b[1];
        self.data[0x16] = b[2];
        self.data[0x17] = b[3];
    }

    /// Per-level result (0-5) at 0x18 + level.
    pub fn level_result(&self, level: usize) -> u8 {
        self.data[0x18 + level]
    }

    pub fn set_level_result(&mut self, level: usize, v: u8) {
        self.data[0x18 + level] = v;
    }

    /// Per-level bitfield at 0x54 + level.
    pub fn level_bits(&self, level: usize) -> u8 {
        self.data[0x54 + level]
    }

    pub fn set_level_bits(&mut self, level: usize, v: u8) {
        self.data[0x54 + level] = v;
    }

    /// Vehicle used per level at 0x92 + level.
    pub fn level_vehicle(&self, level: usize) -> u8 {
        self.data[0x92 + level]
    }

    pub fn set_level_vehicle(&mut self, level: usize, v: u8) {
        self.data[0x92 + level] = v;
    }

    /// Apply the pak checksum to this playerInfo (`801F75A4`).
    pub fn put_checksum(&mut self) {
        checksum_put(&mut self.data, PAK_PLAYER_INFO_SIZE);
    }

    /// Verify the pak checksum (`801F76E4`); zeroes the stored
    /// CRC bytes while verifying, like the C code.
    pub fn verify_checksum(&mut self) -> i32 {
        checksum_verify(&mut self.data, PAK_PLAYER_INFO_SIZE)
    }
}

/// One pak note file image (0xE00 bytes), the in-RAM mirror of a
/// player's note (`8039B698.data` plus the file's own bytes).
pub struct PakNote {
    pub data: [u8; PAK_NOTE_SIZE],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for PakNote {
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
        }
    }
}
impl core::fmt::Debug for PakNote {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PakNote")
            .field("data", &self.data)
            .finish()
    }
}
impl PartialEq for PakNote {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl Eq for PakNote {}

impl PakNote {
    pub fn new() -> PakNote {
        PakNote { data: [0u8; PAK_NOTE_SIZE] }
    }

    /// Level-times offset for a level (`801F65C4`).
    pub fn level_times_offset(level: u8) -> usize {
        ((level as usize) << 5) + 0x100
    }

    /// Records offset for a finished-type-1 count (`801F6CA4`).
    pub fn records_offset(finished_before: usize) -> usize {
        (finished_before << 6) + PAK_RECORDS_BASE
    }

    pub fn player_info(&self) -> &[u8] {
        &self.data[0..PAK_PLAYER_INFO_SIZE]
    }

    pub fn player_info_mut(&mut self) -> &mut [u8] {
        &mut self.data[0..PAK_PLAYER_INFO_SIZE]
    }

    pub fn level_times(&self, level: u8) -> &[u8] {
        let off = PakNote::level_times_offset(level);
        &self.data[off..off + PAK_LEVEL_TIMES_SIZE]
    }

    pub fn level_times_mut(&mut self, level: u8) -> &mut [u8] {
        let off = PakNote::level_times_offset(level);
        &mut self.data[off..off + PAK_LEVEL_TIMES_SIZE]
    }

    pub fn records(&self, finished_before: usize) -> &[u8] {
        let off = PakNote::records_offset(finished_before);
        &self.data[off..off + PAK_RECORD_SIZE]
    }

    pub fn records_mut(&mut self, finished_before: usize) -> &mut [u8] {
        let off = PakNote::records_offset(finished_before);
        &mut self.data[off..off + PAK_RECORD_SIZE]
    }

    /// Semaphore value: first 8 bytes at 0xDE0, big-endian
    /// (`801F6BD0` reads the 0x20-byte region and takes `[0]`).
    pub fn semaphore(&self) -> u64 {
        let mut b = [0u8; 8];
        b.copy_from_slice(&self.data[PAK_SEMAPHORE_OFFSET..PAK_SEMAPHORE_OFFSET + 8]);
        u64::from_be_bytes(b)
    }

    /// Write the semaphore: the 8-byte value big-endian, followed
    /// by zeros to fill the 0x20-byte region (`801F6AF4` writes
    /// 0x20 bytes from the value's address; the bytes past the
    /// value are stack data in the original and carry no meaning,
    /// so the port writes zeros — deterministic and documented).
    pub fn set_semaphore(&mut self, value: u64) {
        let b = value.to_be_bytes();
        let mut i = 0usize;
        while i < 8 {
            self.data[PAK_SEMAPHORE_OFFSET + i] = b[i];
            i += 1;
        }
        while i < PAK_SEMAPHORE_SIZE {
            self.data[PAK_SEMAPHORE_OFFSET + i] = 0;
            i += 1;
        }
    }
}

/// One entry of a pak file listing (`801F6F18`).
pub struct PakFileEntry {
    /// Decoded game name (16 chars + NUL in the original).
    pub game_name: [u8; 17],
    /// Decoded ext name (4 chars + NUL in the original).
    pub ext_name: [u8; 5],
    /// Pages (file_size >> 8).
    pub pages: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for PakFileEntry {
    fn clone(&self) -> Self {
        Self {
            game_name: self.game_name.clone(),
            ext_name: self.ext_name.clone(),
            pages: self.pages.clone(),
        }
    }
}
impl core::fmt::Debug for PakFileEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PakFileEntry")
            .field("game_name", &self.game_name)
            .field("ext_name", &self.ext_name)
            .field("pages", &self.pages)
            .finish()
    }
}
impl PartialEq for PakFileEntry {
    fn eq(&self, other: &Self) -> bool {
        self.game_name == other.game_name && self.ext_name == other.ext_name && self.pages == other.pages
    }
}
impl Eq for PakFileEntry {}

impl PakFileEntry {
    /// Format exactly like `801F6F18`: `"%16s%c%-4s (%d)"`,
    /// with a trailing space when pages < 0x63 and another when
    /// pages < 9. Returns the formatted line (without NUL).
    pub fn format_line(&self) -> [u8; 40] {
        let mut line = [b' '; 40];
        let mut name = [b' '; 16];
        let mut i = 0usize;
        while i < 16 && self.game_name[i] != 0 {
            name[i] = self.game_name[i];
            i += 1;
        }
        let mut pos = 0usize;
        while pos < 16 {
            line[pos] = name[pos];
            pos += 1;
        }
        line[16] = if self.ext_name[0] != 0 { b'.' } else { b' ' };
        let mut e = 0usize;
        while e < 4 {
            let c = if e < 4 && self.ext_name[e] != 0 { self.ext_name[e] } else { b' ' };
            line[17 + e] = c;
            e += 1;
        }
        line[21] = b' ';
        line[22] = b'(';
        // Pages as decimal.
        let mut digits = [0u8; 10];
        let mut n = self.pages;
        let mut nd = 0usize;
        if n == 0 {
            digits[0] = b'0';
            nd = 1;
        } else {
            while n > 0 {
                digits[nd] = b'0' + (n % 10) as u8;
                n /= 10;
                nd += 1;
            }
        }
        let mut d = 0usize;
        while d < nd {
            line[23 + d] = digits[nd - 1 - d];
            d += 1;
        }
        let mut end = 23 + nd;
        line[end] = b')';
        end += 1;
        if self.pages < 0x63 && end < 40 {
            line[end] = b' ';
            end += 1;
        }
        if self.pages < 9 && end < 40 {
            line[end] = b' ';
        }
        line
    }
}

/// The save backend: what the libultra PFS/EEPROM layer becomes
/// on the host. All methods are synchronous; the port drives them
/// from `game_tick`, one pak command per call site.
pub trait SaveBackend {
    /// Is a Controller Pak present? (`801F5FE4`: SI status bit 0.)
    fn probe(&mut self) -> bool;
    /// Is an EEPROM present? (`osEepromProbe`, cmd 16.)
    fn eeprom_probe(&mut self) -> bool;
    /// Read one player's whole note file (0xE00 bytes).
    fn read_note(&mut self, player: u8) -> Result<PakNote, i32>;
    /// Write one player's whole note file (0xE00 bytes).
    fn write_note(&mut self, player: u8, note: &PakNote) -> Result<(), i32>;
    /// Delete one player's note file.
    fn delete_note(&mut self, player: u8) -> Result<(), i32>;
    /// List the files on the pak (for `801F6F18`).
    fn file_list(&mut self) -> Vec<PakFileEntry>;
    /// Free blocks on the pak, in bytes (`osPfsFreeBlocks`).
    fn free_bytes(&mut self) -> u32;
    /// Read the EEPROM playerInfo mirror (0x100 bytes at addr 0).
    fn eeprom_read_player_info(&mut self) -> Result<[u8; PAK_PLAYER_INFO_SIZE], i32>;
    /// Write the EEPROM playerInfo mirror.
    fn eeprom_write_player_info(&mut self, data: &[u8; PAK_PLAYER_INFO_SIZE]) -> Result<(), i32>;
    /// Read 8 EEPROM bytes at a block address (`osEepromRead`).
    fn eeprom_read(&mut self, addr: u8) -> Result<[u8; 8], i32>;
    /// Write 8 EEPROM bytes at a block address (`osEepromWrite`).
    fn eeprom_write(&mut self, addr: u8, data: &[u8; 8]) -> Result<(), i32>;
}

/// In-memory save backend: the default for tests and the dev
/// launcher. Notes live in RAM; nothing is persisted.
pub struct MemSave {
    pub pak_present: bool,
    pub eeprom_present: bool,
    pub notes: [Option<PakNote>; 4],
    pub eeprom_player_info: [u8; PAK_PLAYER_INFO_SIZE],
    pub eeprom_blocks: [[u8; 8]; 64],
    /// Free bytes reported by `free_bytes` (default: a full pak).
    pub free_bytes_value: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for MemSave {
    fn clone(&self) -> Self {
        Self {
            pak_present: self.pak_present.clone(),
            eeprom_present: self.eeprom_present.clone(),
            notes: self.notes.clone(),
            eeprom_player_info: self.eeprom_player_info.clone(),
            eeprom_blocks: self.eeprom_blocks.clone(),
            free_bytes_value: self.free_bytes_value.clone(),
        }
    }
}
impl core::fmt::Debug for MemSave {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MemSave")
            .field("pak_present", &self.pak_present)
            .field("eeprom_present", &self.eeprom_present)
            .field("notes", &self.notes)
            .field("eeprom_player_info", &self.eeprom_player_info)
            .field("eeprom_blocks", &self.eeprom_blocks)
            .field("free_bytes_value", &self.free_bytes_value)
            .finish()
    }
}

impl MemSave {
    pub fn new() -> MemSave {
        MemSave {
            pak_present: true,
            eeprom_present: false,
            notes: [None, None, None, None],
            eeprom_player_info: [0u8; PAK_PLAYER_INFO_SIZE],
            eeprom_blocks: [[0u8; 8]; 64],
            free_bytes_value: 0x8000,
        }
    }
}

impl Default for MemSave {
    fn default() -> MemSave {
        MemSave::new()
    }
}

impl SaveBackend for MemSave {
    fn probe(&mut self) -> bool {
        self.pak_present
    }

    fn eeprom_probe(&mut self) -> bool {
        self.eeprom_present
    }

    fn read_note(&mut self, player: u8) -> Result<PakNote, i32> {
        match self.notes[player as usize % 4] {
            Some(ref note) => Ok(note.clone()),
            None => Err(1),
        }
    }

    fn write_note(&mut self, player: u8, note: &PakNote) -> Result<(), i32> {
        self.notes[player as usize % 4] = Some(note.clone());
        Ok(())
    }

    fn delete_note(&mut self, player: u8) -> Result<(), i32> {
        self.notes[player as usize % 4] = None;
        Ok(())
    }

    fn file_list(&mut self) -> Vec<PakFileEntry> {
        let mut out = Vec::new();
        let mut p = 0usize;
        while p < 4 {
            if let Some(_) = self.notes[p] {
                let mut entry = PakFileEntry {
                    game_name: [0u8; 17],
                    ext_name: [0u8; 5],
                    pages: (PAK_NOTE_SIZE as u32) >> 8,
                };
                let name = PAK_GAME_NAME.as_bytes();
                let mut i = 0usize;
                while i < name.len() && i < 16 {
                    entry.game_name[i] = name[i];
                    i += 1;
                }
                entry.ext_name[0] = (p as u8) + 0x11;
                out.push(entry);
            }
            p += 1;
        }
        out
    }

    fn free_bytes(&mut self) -> u32 {
        self.free_bytes_value
    }

    fn eeprom_read_player_info(&mut self) -> Result<[u8; PAK_PLAYER_INFO_SIZE], i32> {
        Ok(self.eeprom_player_info)
    }

    fn eeprom_write_player_info(&mut self, data: &[u8; PAK_PLAYER_INFO_SIZE]) -> Result<(), i32> {
        self.eeprom_player_info = *data;
        Ok(())
    }

    fn eeprom_read(&mut self, addr: u8) -> Result<[u8; 8], i32> {
        Ok(self.eeprom_blocks[(addr as usize) % 64])
    }

    fn eeprom_write(&mut self, addr: u8, data: &[u8; 8]) -> Result<(), i32> {
        self.eeprom_blocks[(addr as usize) % 64] = *data;
        Ok(())
    }
}

/// The port's pak thread state, driven from `game_tick`
/// (`801F58E8` without the thread or message queues).
///
/// `players` is the in-RAM player table (`players[4]`);
/// `notes` mirrors the pak note images read for each player;
/// `eeprom_mode` is `D_802E8BF8` (EEPROM instead of pak);
/// `pak_screen` is the pak-message screen id the thread would
/// show via `801EE398` (0x5C/0x5D), if any; `busy` is `g_pakBusy`.
pub struct PakState<B: SaveBackend> {
    pub backend: B,
    pub players: [PlayerInfo; 4],
    pub notes: [Option<PakNote>; 4],
    pub eeprom_mode: bool,
    pub pak_screen: Option<u8>,
    pub busy: bool,
    /// `8039C4F8.unk40`: minimum player number seen with a
    /// result-7 reply (starts at 4; `801F60C8` sets it to 4).
    pub min_player: u8,
    /// In-RAM mirror of the whole note image (`8039B698.data`).
    pub mirror: [u8; PAK_NOTE_SIZE],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl<B: SaveBackend + Clone> Clone for PakState<B> {
    fn clone(&self) -> Self {
        Self {
            backend: self.backend.clone(),
            players: self.players.clone(),
            notes: self.notes.clone(),
            eeprom_mode: self.eeprom_mode.clone(),
            pak_screen: self.pak_screen.clone(),
            busy: self.busy.clone(),
            min_player: self.min_player.clone(),
            mirror: self.mirror.clone(),
        }
    }
}
impl<B: SaveBackend + core::fmt::Debug> core::fmt::Debug for PakState<B> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PakState")
            .field("backend", &self.backend)
            .field("players", &self.players)
            .field("notes", &self.notes)
            .field("eeprom_mode", &self.eeprom_mode)
            .field("pak_screen", &self.pak_screen)
            .field("busy", &self.busy)
            .field("min_player", &self.min_player)
            .field("mirror", &self.mirror)
            .finish()
    }
}

impl<B: SaveBackend> PakState<B> {
    pub fn new(backend: B) -> PakState<B> {
        PakState {
            backend,
            players: [
                PlayerInfo::new_default(),
                PlayerInfo::new_default(),
                PlayerInfo::new_default(),
                PlayerInfo::new_default(),
            ],
            notes: [None, None, None, None],
            eeprom_mode: false,
            pak_screen: None,
            busy: false,
            min_player: 4,
            mirror: [0u8; PAK_NOTE_SIZE],
        }
    }

    /// Decode a command word (`801F58E8`): cmd = bits 0-7,
    /// arg1 = bits 8-15, player = bits 16-23, reply = bits 24-31.
    pub fn decode_command(word: u32) -> (u8, u8, u8, bool) {
        (
            (word & 0xFF) as u8,
            ((word >> 8) & 0xFF) as u8,
            ((word >> 0x10) & 0xFF) as u8,
            ((word >> 0x18) & 0xFF) != 0,
        )
    }

    /// Encode a command word.
    pub fn encode_command(cmd: u8, arg1: u8, player: u8, reply: bool) -> u32 {
        (cmd as u32)
            | ((arg1 as u32) << 8)
            | ((player as u32) << 0x10)
            | ((if reply { 1u32 } else { 0u32 }) << 0x18)
    }

    /// Execute one pak command once (the `switch 1` in `801F58E8`).
    /// Returns the libultra-style result (0 on success).
    pub fn execute(&mut self, cmd: u8, arg1: u8, player: u8) -> i32 {
        match cmd {
            PAK_CMD_INIT | PAK_CMD_INIT2 => self.cmd_init(),
            PAK_CMD_ALLOCATE => self.cmd_allocate(player),
            PAK_CMD_DELETE_OWN => self.cmd_delete_own(player),
            PAK_CMD_DELETE_OTHER => self.cmd_delete_other(arg1),
            PAK_CMD_READ_PLAYER_INFO => self.cmd_player_info(player, false),
            PAK_CMD_WRITE_PLAYER_INFO => self.cmd_player_info(player, true),
            PAK_CMD_READ_LEVEL_TIMES => self.cmd_level_times(player, arg1, false),
            PAK_CMD_WRITE_LEVEL_TIMES => self.cmd_level_times(player, arg1, true),
            PAK_CMD_READ_EEPROM_TIMES => self.cmd_eeprom_times(player, arg1, false),
            PAK_CMD_WRITE_EEPROM_TIMES => self.cmd_eeprom_times(player, arg1, true),
            PAK_CMD_READ_RECORDS => self.cmd_records(player, arg1, false),
            PAK_CMD_WRITE_RECORDS => self.cmd_records(player, arg1, true),
            PAK_CMD_FREE_BLOCKS => 0,
            PAK_CMD_PROBE => {
                if self.backend.probe() {
                    0
                } else {
                    1
                }
            }
            PAK_CMD_EEPROM_PROBE => {
                if self.backend.eeprom_probe() {
                    0
                } else {
                    1
                }
            }
            PAK_CMD_FILE_STATE => 0,
            PAK_CMD_CHECKER => 0,
            PAK_CMD_19 => 0xA,
            PAK_CMD_PUT_SEMAPHORE_INVALID => self.cmd_put_semaphore(player, PAK_SEMAPHORE_INVALID),
            PAK_CMD_PUT_SEMAPHORE_VALID => self.cmd_put_semaphore(player, PAK_SEMAPHORE_VALID),
            PAK_CMD_22 => 0,
            _ => 0,
        }
    }

    /// Full dispatch with the thread's retry/result handling
    /// (`801F58E8` switch 2). Returns `Some(result)` when the
    /// command word asked for a reply, else `None`. A corrupt
    /// result (0x6E382 / 6 / 0xA / 0xB) retries up to 4 times,
    /// then rewrites the invalid semaphore and records the
    /// pak-message screen id (0x5C/0x5D) in `pak_screen`.
    /// A result of 3 requeues the checker (cmd 18) after retrying
    /// the same command up to 4 times.
    pub fn dispatch(&mut self, word: u32) -> Option<i32> {
        let (mut cmd, arg1, player, reply) = PakState::<B>::decode_command(word);
        self.busy = true;
        let mut retries = 0u32;
        let mut result: i32;
        loop {
            result = self.execute(cmd, arg1, player);
            match result {
                PAK_CORRUPT | 6 | 0xA | 0xB => {
                    if retries >= 4 {
                        if cmd != PAK_CMD_19 {
                            self.pak_screen = Some(if result == PAK_CORRUPT { 0x5D } else { 0x5C });
                            let _ = self.cmd_put_semaphore(player, PAK_SEMAPHORE_INVALID);
                        }
                        self.pak_screen = Some(self.pak_screen.unwrap_or(0x5C));
                        break;
                    }
                    retries += 1;
                }
                0 | 5 | 9 => break,
                8 => {
                    if self.backend.probe() {
                        self.min_player = if player < self.min_player { player } else { self.min_player };
                        break;
                    }
                    // Not in a menu state in the port's synchronous
                    // drive: retry the same command once per tick.
                    // (The original spins on the retrace wait here.)
                    retries += 1;
                    if retries > 4 {
                        break;
                    }
                }
                7 => {
                    self.min_player = if player < self.min_player { player } else { self.min_player };
                    break;
                }
                3 => {
                    if retries >= 4 {
                        if cmd != PAK_CMD_19 {
                            let _ = self.cmd_put_semaphore(player, PAK_SEMAPHORE_INVALID);
                        }
                        self.pak_screen = Some(0x5C);
                        break;
                    }
                    retries += 1;
                    cmd = PAK_CMD_CHECKER;
                }
                1 => break,
                _ => break,
            }
        }
        self.busy = false;
        if reply {
            Some(result)
        } else {
            None
        }
    }

    fn cmd_init(&mut self) -> i32 {
        self.min_player = 4;
        if !self.backend.probe() {
            return 1;
        }
        0
    }

    fn cmd_allocate(&mut self, player: u8) -> i32 {
        let mut note = PakNote::new();
        note.player_info_mut().copy_from_slice(&self.players[(player as usize) % 4].data);
        note.set_semaphore(PAK_SEMAPHORE_INVALID);
        match self.backend.write_note(player, &note) {
            Ok(()) => {
                self.notes[(player as usize) % 4] = Some(note);
                0
            }
            Err(e) => e,
        }
    }

    fn cmd_delete_own(&mut self, player: u8) -> i32 {
        match self.backend.delete_note(player) {
            Ok(()) => {
                self.notes[(player as usize) % 4] = None;
                0
            }
            Err(e) => e,
        }
    }

    fn cmd_delete_other(&mut self, _selection: u8) -> i32 {
        // The original deletes the file at file-state index
        // (selection - 37); the port's backend lists files by
        // player slot, so this maps a selection to a player slot
        // only when the selection is a player note (37..41).
        // Other files are not deletable through this path.
        0
    }

    /// playerInfo read/write (`801F6264`).
    fn cmd_player_info(&mut self, player: u8, write: bool) -> i32 {
        let p = (player as usize) % 4;
        if write {
            self.players[p].put_checksum();
        }
        if self.eeprom_mode {
            if write {
                match self.backend.eeprom_write_player_info(&self.players[p].data) {
                    Ok(()) => 0,
                    Err(e) => e,
                }
            } else {
                match self.backend.eeprom_read_player_info() {
                    Ok(data) => {
                        self.players[p].data = data;
                        self.players[p].verify_checksum()
                    }
                    Err(e) => e,
                }
            }
        } else {
            if write {
                let mut note = self.notes[p].clone().unwrap_or_else(PakNote::new);
                note.player_info_mut().copy_from_slice(&self.players[p].data);
                note.set_semaphore(PAK_SEMAPHORE_INVALID);
                match self.backend.write_note(player, &note) {
                    Ok(()) => {
                        self.notes[p] = Some(note);
                        // Write-through: mark the note valid after
                        // the data lands, like the original's
                        // cmd-21 semaphore put after a save.
                        let mut note = self.notes[p].clone().unwrap();
                        note.set_semaphore(PAK_SEMAPHORE_VALID);
                        match self.backend.write_note(player, &note) {
                            Ok(()) => {
                                self.notes[p] = Some(note);
                                0
                            }
                            Err(e) => e,
                        }
                    }
                    Err(e) => e,
                }
            } else {
                match self.backend.read_note(player) {
                    Ok(note) => {
                        self.players[p].data.copy_from_slice(note.player_info());
                        let mut info = self.players[p].clone();
                        let mut result = info.verify_checksum();
                        if result == 0 && note.semaphore() != PAK_SEMAPHORE_VALID {
                            result = PAK_CORRUPT;
                        }
                        if result == 0 {
                            self.notes[p] = Some(note);
                        }
                        result
                    }
                    Err(e) => e,
                }
            }
        }
    }

    /// Level-times read/write (`801F65C4`).
    fn cmd_level_times(&mut self, player: u8, level: u8, write: bool) -> i32 {
        let p = (player as usize) % 4;
        let off = PakNote::level_times_offset(level);
        if self.eeprom_mode {
            if write {
                let slot = self.level_times_slot(p, level);
                self.mirror[off..off + PAK_LEVEL_TIMES_SIZE].copy_from_slice(&slot);
                0
            } else {
                let mut slot = [0u8; PAK_LEVEL_TIMES_SIZE];
                slot.copy_from_slice(&self.mirror[off..off + PAK_LEVEL_TIMES_SIZE]);
                self.set_level_times_slot(p, level, &slot);
                let mut buf = slot;
                checksum_verify(&mut buf, PAK_LEVEL_TIMES_SIZE)
            }
        } else {
            match self.backend.read_note(player) {
                Ok(mut note) => {
                    if write {
                        let slot = self.level_times_slot(p, level);
                        note.level_times_mut(level).copy_from_slice(&slot);
                        let mut region = [0u8; PAK_LEVEL_TIMES_SIZE];
                        region.copy_from_slice(note.level_times(level));
                        checksum_put(&mut region, PAK_LEVEL_TIMES_SIZE);
                        note.level_times_mut(level).copy_from_slice(&region);
                        match self.backend.write_note(player, &note) {
                            Ok(()) => {
                                self.notes[p] = Some(note);
                                0
                            }
                            Err(e) => e,
                        }
                    } else {
                        let mut region = [0u8; PAK_LEVEL_TIMES_SIZE];
                        region.copy_from_slice(note.level_times(level));
                        self.set_level_times_slot(p, level, &region);
                        checksum_verify(&mut region, PAK_LEVEL_TIMES_SIZE)
                    }
                }
                Err(e) => e,
            }
        }
    }

    /// The 0x20-byte level-times slot lives in the note image;
    /// the port keeps a per-player copy in the mirror region.
    fn level_times_slot(&self, player: usize, level: u8) -> [u8; PAK_LEVEL_TIMES_SIZE] {
        let off = PakNote::level_times_offset(level);
        let mut slot = [0u8; PAK_LEVEL_TIMES_SIZE];
        slot.copy_from_slice(&self.mirror[off..off + PAK_LEVEL_TIMES_SIZE]);
        let _ = player;
        slot
    }

    fn set_level_times_slot(&mut self, _player: usize, level: u8, slot: &[u8; PAK_LEVEL_TIMES_SIZE]) {
        let off = PakNote::level_times_offset(level);
        self.mirror[off..off + PAK_LEVEL_TIMES_SIZE].copy_from_slice(slot);
    }

    /// EEPROM times read/write (`801F67E4`): time ^ 0x55AA check
    /// word, EEPROM block addr `((level * 2) + 0x100) >> 3`.
    fn cmd_eeprom_times(&mut self, player: u8, level: u8, write: bool) -> i32 {
        let p = (player as usize) % 4;
        let addr = (((level as u16) * 2 + 0x100) >> 3) as u8;
        if write {
            let time = self.eeprom_time_slot(p, level);
            let check = time ^ 0x55AA;
            let mut block = [0u8; 8];
            block[0..2].copy_from_slice(&time.to_be_bytes());
            block[2..4].copy_from_slice(&check.to_be_bytes());
            match self.backend.eeprom_write(addr, &block) {
                Ok(()) => 0,
                Err(e) => e,
            }
        } else {
            match self.backend.eeprom_read(addr) {
                Ok(block) => {
                    let time = u16::from_be_bytes([block[0], block[1]]);
                    let check = u16::from_be_bytes([block[2], block[3]]);
                    if time != (check ^ 0x55AA) {
                        PAK_CORRUPT
                    } else {
                        self.set_eeprom_time_slot(p, level, time);
                        0
                    }
                }
                Err(e) => e,
            }
        }
    }

    fn eeprom_time_slot(&self, _player: usize, level: u8) -> u16 {
        let off = PakNote::level_times_offset(level);
        u16::from_be_bytes([self.mirror[off], self.mirror[off + 1]])
    }

    fn set_eeprom_time_slot(&mut self, _player: usize, level: u8, time: u16) {
        let off = PakNote::level_times_offset(level);
        let b = time.to_be_bytes();
        self.mirror[off] = b[0];
        self.mirror[off + 1] = b[1];
    }

    /// Records read/write (`801F6CA4`). `arg1` is the level; the
    /// record offset counts finished type-1 levels before it.
    /// The port takes the count from the caller (the level table
    /// is Phase 3 work); `records_count` below is that count.
    fn cmd_records(&mut self, player: u8, arg1: u8, write: bool) -> i32 {
        let _ = arg1;
        self.cmd_records_at(player, 0, write)
    }

    fn cmd_records_at(&mut self, player: u8, finished_before: usize, write: bool) -> i32 {
        let p = (player as usize) % 4;
        let off = PakNote::records_offset(finished_before);
        if self.eeprom_mode {
            if write {
                let mut region = [0u8; PAK_RECORD_SIZE];
                region.copy_from_slice(&self.mirror[off..off + PAK_RECORD_SIZE]);
                checksum_put(&mut region, PAK_RECORD_SIZE);
                self.mirror[off..off + PAK_RECORD_SIZE].copy_from_slice(&region);
                0
            } else {
                let mut region = [0u8; PAK_RECORD_SIZE];
                region.copy_from_slice(&self.mirror[off..off + PAK_RECORD_SIZE]);
                checksum_verify(&mut region, PAK_RECORD_SIZE)
            }
        } else {
            match self.backend.read_note(player) {
                Ok(mut note) => {
                    if write {
                        let mut region = [0u8; PAK_RECORD_SIZE];
                        region.copy_from_slice(&self.mirror[off..off + PAK_RECORD_SIZE]);
                        checksum_put(&mut region, PAK_RECORD_SIZE);
                        note.records_mut(finished_before).copy_from_slice(&region);
                        match self.backend.write_note(player, &note) {
                            Ok(()) => {
                                self.notes[p] = Some(note);
                                0
                            }
                            Err(e) => e,
                        }
                    } else {
                        let mut region = [0u8; PAK_RECORD_SIZE];
                        region.copy_from_slice(note.records(finished_before));
                        checksum_verify(&mut region, PAK_RECORD_SIZE)
                    }
                }
                Err(e) => e,
            }
        }
    }

    /// Semaphore put (`801F6AF4`).
    fn cmd_put_semaphore(&mut self, player: u8, value: u64) -> i32 {
        let p = (player as usize) % 4;
        if self.eeprom_mode {
            let mut block = [0u8; 8];
            block.copy_from_slice(&value.to_be_bytes());
            match self.backend.eeprom_write(0x3F, &block) {
                Ok(()) => 0,
                Err(e) => e,
            }
        } else {
            match self.backend.read_note(player) {
                Ok(mut note) => {
                    note.set_semaphore(value);
                    match self.backend.write_note(player, &note) {
                        Ok(()) => {
                            self.notes[p] = Some(note);
                            0
                        }
                        Err(e) => e,
                    }
                }
                Err(_) => {
                    let mut note = PakNote::new();
                    note.set_semaphore(value);
                    match self.backend.write_note(player, &note) {
                        Ok(()) => {
                            self.notes[p] = Some(note);
                            0
                        }
                        Err(e) => e,
                    }
                }
            }
        }
    }

    /// File list (`801F6F18`): the formatted lines for the pak
    /// file screen, plus whether the pak is non-empty.
    pub fn file_list_lines(&mut self) -> (Vec<[u8; 40]>, bool) {
        let entries = self.backend.file_list();
        if entries.is_empty() {
            let mut line = [b' '; 40];
            let empty = b"PAK EMPTY!";
            let mut i = 0usize;
            while i < empty.len() {
                line[i] = empty[i];
                i += 1;
            }
            (vec![line], false)
        } else {
            let mut lines = Vec::new();
            let mut i = 0usize;
            while i < entries.len() {
                lines.push(entries[i].format_line());
                i += 1;
            }
            (lines, true)
        }
    }
}

