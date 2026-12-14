//! Audio: N64 sample/sequence playback at 22,050 Hz.
//!
//! Source: `game/src/hd_code/audi.c` (audio thread,
//! `OUTPUT_RATE 0x5622` = 22,050 Hz, 60 fps NTSC / 50 fps PAL),
//! `music.c` (AL compressed-sequence player over libaudio:
//! `ALCSPlayer`, `ALSeqFile`, `ALBank`, `ALHeap`, the push/pop
//! tune stack, the per-sequence volume table `802E8D00`, the
//! per-level tune tables `802E8D8C` / `802E8DC8` / `802E8E04` /
//! `802E8E40`, the sfx effect map `802E8E7C` and the random
//! tune tables `802E8EB4`), and `game/src/hd_code/audio/`
//! (libaudio: `cseq.c` compact-sequence parsing, `csplayer.c`
//! sequence-player event handling, `seqplayer.c` voice
//! mapping / volume / pan, `env.c` envelope mixer,
//! `resample.c` pitch resampling, `reverb.c` custom FX,
//! `load.c` ADPCM decode + loop, `1A630.c` the snd SFX player).
//! Audio data comes from the ROM `snd_bank0` / `snd_bank1` /
//! `snd_seqfile` segments. The port synthesizes the same PCM
//! and hands it to the host audio stream
//! (`audio_stream_create_with_rate` / `audio_stream_submit`,
//! ops 130/131 in GamePKG `client.rs`, 22,050 Hz stereo).

use crate::n64::vehicles::engine_pitch;

/// N64 audio output rate in Hz (`audi.c`).
pub const OUTPUT_RATE_HZ: u32 = 22_050;
/// Audio channels: stereo.
pub const CHANNELS: u32 = 2;
/// Bytes per sample frame (stereo PCM16).
pub const BYTES_PER_FRAME: u32 = 4;

/// Samples per VI field at 60 Hz NTSC: 22050 / 60 = 367.5, so
/// fields alternate 368 / 367 samples to stay in sync.
pub const SAMPLES_PER_FIELD_NTSC: u32 = 367;
/// Samples per VI field at 50 Hz PAL: 22050 / 50 = 441 exactly.
pub const SAMPLES_PER_FIELD_PAL: u32 = 441;

/// Samples due for one field at the given field rate, with the
/// NTSC half-sample carried in `remainder` (0 or 1). Returns
/// (samples, new_remainder).
pub fn samples_for_field(ntsc: bool, remainder: u32) -> (u32, u32) {
    if ntsc {
        if remainder == 0 {
            (368, 1)
        } else {
            (367, 0)
        }
    } else {
        (SAMPLES_PER_FIELD_PAL, 0)
    }
}

/// Microseconds per audio field at 60 Hz (one retrace).
pub const USEC_PER_FIELD: i64 = 1_000_000 / 60;
/// Default microseconds per tick (`alCSPNew`: `uspt` 488, the
/// initial value before any sequence is set; `__setUsptFromTempo`
/// with no target returns 488).
pub const DEFAULT_USPT: i32 = 488;
/// Note-kill time in us (`seqp.h`: `KILL_TIME` 50000 = 50 ms).
pub const KILL_TIME_US: i64 = 50_000;
/// Maximum music voices (`music.c`: `maxVoices` 0x18).
pub const MAX_MUSIC_VOICES: usize = 24;
/// Maximum physical synth voices (`music.c`: `maxPVoices` 0x18).
pub const MAX_PHYSICAL_VOICES: usize = 24;
/// Maximum simultaneous SFX sounds (`music.c`: `maybeMaxSounds` 8).
pub const MAX_SFX_SOUNDS: usize = 8;
/// SFX sound-state slots (`music.c`: `maybeSndStateCount` 0x20).
pub const SFX_STATE_COUNT: usize = 32;
/// SFX volume slots (`music.c`: `slotCount` 8).
pub const SFX_SLOT_COUNT: usize = 8;
/// Music tune stack depth (`music.c`: `D_hd_code_80366C30[4]`).
pub const MUSIC_STACK_DEPTH: usize = 4;
/// Pan centre (`libaudio.h`: `AL_PAN_CENTER` 64).
pub const PAN_CENTER: i32 = 64;
/// Pan hard left (`libaudio.h`: `AL_PAN_LEFT` 0).
pub const PAN_LEFT: i32 = 0;
/// Pan hard right (`libaudio.h`: `AL_PAN_RIGHT` 127).
pub const PAN_RIGHT: i32 = 127;
/// Full volume (`libaudio.h`: `AL_VOL_FULL` 127).
pub const VOL_FULL: i32 = 127;
/// Default FX mix (`libaudio.h`: `AL_DEFAULT_FXMIX` 0).
pub const DEFAULT_FXMIX: i32 = 0;
/// Sustain pedal threshold (`libaudio.h`: `AL_SUSTAIN` 63).
pub const SUSTAIN_THRESHOLD: i32 = 63;
/// Default pitch-bend range in cents (`seqplayer.c`:
/// `__resetPerfChanState` sets 200).
pub const DEFAULT_BEND_RANGE: i16 = 200;
/// Default channel priority (`seqplayer.c`: `AL_DEFAULT_PRIORITY` 5).
pub const DEFAULT_PRIORITY: u8 = 5;
/// Gain-change time in us (`libaudio.h`: `AL_GAIN_CHANGE_TIME` 1000).
pub const GAIN_CHANGE_TIME_US: i32 = 1000;
/// SFX event step (`snd.h`: `DELTA_33_MS` 33333 us).
pub const SFX_DELTA_US: i64 = 33_333;
/// SFX event step (`1A630.c`: `DELTA_1_MS`, 1000 us).
pub const SFX_DELTA_1MS_US: i64 = 1000;
/// SFX setup pitch shift in cents (`snd.h`:
/// `DEFAULT_SETUP_PITCH_SHIFT` -0x1770 = -6000).
pub const SFX_SETUP_PITCH_SHIFT_CENTS: i32 = -6000;
/// Shuttle Island level id (`levels.h`: `LEVEL_SHUTTLE_ISLAND` 38).
pub const LEVEL_SHUTTLE_ISLAND: u8 = 38;
/// End Sequence level id (used by the SFX guards in `1A630.c`).
pub const LEVEL_END_SEQUENCE: u8 = 59;

/// Per-sequence volume (`music.c`: `D_hd_code_802E8D00[66]`,
/// s16). Extracted mechanically from the decomp.
pub const SEQ_VOLUME: [u16; 66] = [
    0x6590, 0x6FB8, 0x6FB8, 0x6FB8, 0x6590, 0x6FB8, 0x6590, 0x6590, 0x6FB8, 0x55F0,
    0x6590, 0x6FB8, 0x6590, 0x6590, 0x6590, 0x7FFF, 0x7530, 0x6590, 0x6FB8, 0x6590,
    0x6FB8, 0x6590, 0x6FB8, 0x6FB8, 0x6590, 0x6FB8, 0x6590, 0x6590, 0x7FFF, 0x6590,
    0x6590, 0x6590, 0x6FB8, 0x6590, 0x7FFF, 0x7530, 0x6590, 0x6590, 0x5B68, 0x6590,
    0x6590, 0x6FB8, 0x7FFF, 0x6FB8, 0x6FB8, 0x7530, 0x7FFF, 0x6590, 0x6FB8, 0x6FB8,
    0x6590, 0x6590, 0x7530, 0x7530, 0x6590, 0x6590, 0x6590, 0x7530, 0x6FB8, 0x6FB8,
    0x6590, 0x6590, 0x6FB8, 0x6590, 0x7FFF, 0x6FB8,
];
pub const LEVEL_TUNE: [u8; 60] = [
    0x08, 0x01, 0x05, 0x0B, 0x11, 0x02, 0x29, 0x10, 0x12, 0x08, 0x0B, 0x1F,
    0x08, 0x06, 0x06, 0x06, 0x2A, 0x05, 0x08, 0x2A, 0x1F, 0x1F, 0x10, 0x10,
    0x10, 0x07, 0x0B, 0x1F, 0x29, 0x22, 0x12, 0x07, 0x02, 0x01, 0x23, 0x05,
    0x22, 0x12, 0x26, 0x05, 0x15, 0x07, 0x1F, 0x15, 0x04, 0x15, 0x04, 0x15,
    0x02, 0x0D, 0x12, 0x07, 0x15, 0x04, 0x2A, 0x0B, 0x10, 0x0B, 0x04, 0x22,
];
pub const LEVEL_PUSH_TUNE: [u8; 60] = [
    0x14, 0x20, 0x17, 0x16, 0x1B, 0x19, 0x00, 0x00, 0x00, 0x14, 0x16, 0x00,
    0x14, 0x1E, 0x1E, 0x1E, 0x1C, 0x17, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x16, 0x00, 0x00, 0x1C, 0x00, 0x00, 0x00, 0x20, 0x00, 0x17,
    0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x1A, 0x00, 0x1A, 0x24,
    0x19, 0x0D, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x16, 0x1A, 0x00,
];
pub const LEVEL_TEMPO_TUNE_A: [u8; 60] = [
    0x2B, 0x35, 0x31, 0x2C, 0x38, 0x30, 0x32, 0x34, 0x35, 0x2B, 0x2C, 0x2F,
    0x2B, 0x32, 0x32, 0x32, 0x2E, 0x31, 0x2B, 0x2E, 0x2F, 0x2F, 0x34, 0x34,
    0x34, 0x36, 0x2C, 0x2F, 0x32, 0x2E, 0x35, 0x36, 0x30, 0x35, 0x2D, 0x31,
    0x2E, 0x35, 0x26, 0x31, 0x37, 0x36, 0x2F, 0x37, 0x33, 0x37, 0x33, 0x37,
    0x30, 0x0D, 0x35, 0x36, 0x37, 0x33, 0x2E, 0x2C, 0x34, 0x2C, 0x33, 0x2E,
];
pub const LEVEL_TEMPO_TUNE_B: [u8; 60] = [
    0x41, 0x39, 0x3E, 0x3B, 0x3D, 0x3A, 0x32, 0x34, 0x35, 0x41, 0x3B, 0x2F,
    0x41, 0x32, 0x32, 0x32, 0x40, 0x3E, 0x41, 0x2E, 0x2F, 0x2F, 0x34, 0x34,
    0x34, 0x36, 0x3B, 0x2F, 0x32, 0x40, 0x35, 0x36, 0x30, 0x39, 0x2D, 0x31,
    0x2E, 0x35, 0x26, 0x31, 0x3F, 0x36, 0x2F, 0x37, 0x3C, 0x3F, 0x33, 0x37,
    0x3A, 0x0D, 0x39, 0x36, 0x37, 0x33, 0x2E, 0x2C, 0x34, 0x3B, 0x3C, 0x2E,
];
pub const SFX_EFFECT_MAP: [u16; 28] = [
    0x0012, 0x0011, 0x0017, 0x0018, 0x0010, 0x000A, 0x0016, 0x0040, 0x0045, 0x0043,
    0x003E, 0x0044, 0x0011, 0x0011, 0x0011, 0x0011, 0x0011, 0x0011, 0x0011, 0x0011,
    0x0011, 0x0000, 0x0018, 0x0043, 0x0043, 0x0043, 0x0043, 0x0043,
];
pub const RANDOM_TUNES: [[i32; 6]; 5] = [
    [103, 217, -1, 0, 0, 0],
    [89, 225, 226, 227, 101, -1],
    [122, 195, 194, -1, 0, 0],
    [93, 224, -1, 0, 0, 0],
    [86, 219, -1, 0, 0, 0],
];
/// Equal-power pan table (`env.c`, exact values).
pub const EQPOWER: [i32; 128] = [
    32767, 32764, 32757, 32744, 32727, 32704, 32677, 32644,
    32607, 32564, 32517, 32464, 32407, 32344, 32277, 32205,
    32127, 32045, 31958, 31866, 31770, 31668, 31561, 31450,
    31334, 31213, 31087, 30957, 30822, 30682, 30537, 30388,
    30234, 30075, 29912, 29744, 29572, 29395, 29214, 29028,
    28838, 28643, 28444, 28241, 28033, 27821, 27605, 27385,
    27160, 26931, 26698, 26461, 26220, 25975, 25726, 25473,
    25216, 24956, 24691, 24423, 24151, 23875, 23596, 23313,
    23026, 22736, 22442, 22145, 21845, 21541, 21234, 20924,
    20610, 20294, 19974, 19651, 19325, 18997, 18665, 18331,
    17993, 17653, 17310, 16965, 16617, 16266, 15913, 15558,
    15200, 14840, 14477, 14113, 13746, 13377, 13006, 12633,
    12258, 11881, 11503, 11122, 10740, 10357, 9971, 9584,
    9196, 8806, 8415, 8023, 7630, 7235, 6839, 6442,
    6044, 5646, 5246, 4845, 4444, 4042, 3640, 3237,
    2833, 2429, 2025, 1620, 1216, 810, 405, 0,
];

/// Sound bank / sequence format (`include/2.0D/PR/libaudio.h`,
/// `game/src/hd_code/audio/bnkf.c`, `music.c`).
///
/// `music.c` loads the banks by DMA-decompressing them with the
/// blast bitstream decoder (System A, `InitiateDma` arg3 0xD),
/// then `alBnkfNew(bank, &snd_unk1_ROM_START)` — the file's
/// pointers are offsets from the file base, patched by adding
/// the base; the wavetable `base` is patched by adding the
/// `snd_unk1`/`snd_unk2` wave-blob base (the wave data lives in
/// `snd_unk*`, NOT in the bank file). The sequence file is
/// loaded RAW (no decompression) and `alSeqFileNew` patches
/// its offsets the same way.
///
/// Layouts (big-endian, all pointers 4-byte file offsets):
///   ALBankFile: revision s16 @0, bankCount s16 @2,
///     bankArray[1] u32 @4.
///   ALBank: instCount s16 @0, flags u8 @2, pad u8 @3,
///     sampleRate s32 @4, percussion ptr @8, instArray @12.
///   ALInstrument: volume @0, pan @1, priority @2, flags @3,
///     tremType/Rate/Depth/Delay @4-7, vibType/Rate/Depth/
///     Delay @8-11, bendRange s16 @12, soundCount s16 @14,
///     soundArray @16.
///   ALSound: envelope ptr @0, keyMap ptr @4, wavetable ptr
///     @8, samplePan @12, sampleVolume @13, flags @14.
///   ALEnvelope: attackTime s32 @0, decayTime s32 @4,
///     releaseTime s32 @8 (all microseconds), attackVolume
///     u8 @12, decayVolume u8 @13.
///   ALKeyMap: velocityMin @0, velocityMax @1, keyMin @2,
///     keyMax @3, keyBase @4, detune i8 @5.
///   ALWaveTable: base ptr @0, len s32 @4, type u8 @8,
///     flags u8 @9, 2 pad bytes @10-11 (the pointer union
///     is 4-byte aligned), ADPCMWaveInfo {loop ptr @12,
///     book ptr @16} or RAWWaveInfo {loop ptr @12}.
///   ALADPCMloop: start u32 @0, end u32 @4, count u32 @8
///     (0 = no loop, -1 = loop forever — `load.c`),
///     ADPCM_STATE s16[16] @12 (RSP decoder state at the
///     loop start, stored but not needed by the linear
///     decode used here; see `decode_adpcm`).
///   ALADPCMBook: order s32 @0, npredictors s32 @4,
///     book s16[] @8 (npredictors * order coefficients).
///   ALSeqFile: revision s16 @0 ('S1' = 0x5331), seqCount
///     s16 @2, seqArray @4 (each ALSeqData: offset u32, len
///     s32, 8 bytes).
///
/// ADPCM (standard N64 VADPCM; the CPU decode is not in the
/// decomp — it is the RSP `aADPCMdec` in `audio/load.c`
/// `_decodeChunk`): 9-byte frames (1 header byte: scale =
/// high nibble, predictor = low nibble; 16 nibbles = 16
/// samples), sample = (nibble << scale) + ((c0*prev1 +
/// c1*prev2) >> 11), clamped to s16; the book is order 2.
///
/// The compact sequence format (`audio/cseq.c`, `ALCSeq`) is
/// documented on `CSeq` below.

/// Sound bank ROM spans (blob offset + 0x4CE0).
pub const SND_BANK0_ROM: usize = 0x350950;
pub const SND_BANK0_LEN: usize = 0x3050; // blob 0x34BC70..0x34ECC0 (bank 1 is 0x2FA0)
pub const SND_UNK1_ROM: usize = 0x3539A0;
pub const SND_UNK1_LEN: usize = 0x4DF80;
pub const SND_BANK1_ROM: usize = 0x3A1920;
pub const SND_BANK1_LEN: usize = 0x2FA0;
pub const SND_UNK2_ROM: usize = 0x3A48C0;
pub const SND_UNK2_LEN: usize = 0xAAD00;
pub const SND_SEQFILE_ROM: usize = 0x44F5C0;
pub const SND_SEQFILE_LEN: usize = 0x37A90;

/// `AL_BANK_VERSION` 0x4231 ('B1').
pub const AL_BANK_VERSION: u16 = 0x4231;
/// `AL_SEQBANK_VERSION` 0x5331 ('S1').
pub const AL_SEQ_VERSION: u16 = 0x5331;
/// Wave types: `AL_ADPCM_WAVE` 0, `AL_RAW16_WAVE` 1.
pub const WAVE_ADPCM: u8 = 0;
pub const WAVE_RAW16: u8 = 1;

pub struct Envelope {
    pub attack_time: i32,
    pub decay_time: i32,
    pub release_time: i32,
    pub attack_volume: u8,
    pub decay_volume: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Envelope {
    fn clone(&self) -> Self {
        Self {
            attack_time: self.attack_time.clone(),
            decay_time: self.decay_time.clone(),
            release_time: self.release_time.clone(),
            attack_volume: self.attack_volume.clone(),
            decay_volume: self.decay_volume.clone(),
        }
    }
}
impl Copy for Envelope {}
impl core::fmt::Debug for Envelope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Envelope")
            .field("attack_time", &self.attack_time)
            .field("decay_time", &self.decay_time)
            .field("release_time", &self.release_time)
            .field("attack_volume", &self.attack_volume)
            .field("decay_volume", &self.decay_volume)
            .finish()
    }
}
impl PartialEq for Envelope {
    fn eq(&self, other: &Self) -> bool {
        self.attack_time == other.attack_time && self.decay_time == other.decay_time && self.release_time == other.release_time && self.attack_volume == other.attack_volume && self.decay_volume == other.decay_volume
    }
}
impl Eq for Envelope {}

impl Envelope {
    pub fn new() -> Envelope {
        Envelope {
            attack_time: 0,
            decay_time: 0,
            release_time: 0,
            attack_volume: 127,
            decay_volume: 127,
        }
    }
}

impl Default for Envelope {
    fn default() -> Envelope {
        Envelope::new()
    }
}

pub struct KeyMap {
    pub velocity_min: u8,
    pub velocity_max: u8,
    pub key_min: u8,
    pub key_max: u8,
    pub key_base: u8,
    pub detune: i8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for KeyMap {
    fn clone(&self) -> Self {
        Self {
            velocity_min: self.velocity_min.clone(),
            velocity_max: self.velocity_max.clone(),
            key_min: self.key_min.clone(),
            key_max: self.key_max.clone(),
            key_base: self.key_base.clone(),
            detune: self.detune.clone(),
        }
    }
}
impl Copy for KeyMap {}
impl core::fmt::Debug for KeyMap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("KeyMap")
            .field("velocity_min", &self.velocity_min)
            .field("velocity_max", &self.velocity_max)
            .field("key_min", &self.key_min)
            .field("key_max", &self.key_max)
            .field("key_base", &self.key_base)
            .field("detune", &self.detune)
            .finish()
    }
}
impl PartialEq for KeyMap {
    fn eq(&self, other: &Self) -> bool {
        self.velocity_min == other.velocity_min && self.velocity_max == other.velocity_max && self.key_min == other.key_min && self.key_max == other.key_max && self.key_base == other.key_base && self.detune == other.detune
    }
}
impl Eq for KeyMap {}

impl KeyMap {
    pub fn new() -> KeyMap {
        KeyMap {
            velocity_min: 0,
            velocity_max: 127,
            key_min: 0,
            key_max: 127,
            key_base: 60,
            detune: 0,
        }
    }
}

impl Default for KeyMap {
    fn default() -> KeyMap {
        KeyMap::new()
    }
}

pub struct AdpcmLoop {
    pub start: u32,
    pub end: u32,
    pub count: i32,
    /// RSP decoder state at the loop start (`ADPCM_STATE`,
    /// 16 s16s). Parsed and stored; the linear decode in
    /// `decode_adpcm` does not consume it (see the note there).
    pub state: [i16; 16],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for AdpcmLoop {
    fn clone(&self) -> Self {
        Self {
            start: self.start.clone(),
            end: self.end.clone(),
            count: self.count.clone(),
            state: self.state.clone(),
        }
    }
}
impl core::fmt::Debug for AdpcmLoop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AdpcmLoop")
            .field("start", &self.start)
            .field("end", &self.end)
            .field("count", &self.count)
            .field("state", &self.state)
            .finish()
    }
}

pub struct AdpcmBook {
    pub order: i32,
    pub npredictors: i32,
    pub coefs: Vec<i16>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for AdpcmBook {
    fn clone(&self) -> Self {
        Self {
            order: self.order.clone(),
            npredictors: self.npredictors.clone(),
            coefs: self.coefs.clone(),
        }
    }
}
impl core::fmt::Debug for AdpcmBook {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AdpcmBook")
            .field("order", &self.order)
            .field("npredictors", &self.npredictors)
            .field("coefs", &self.coefs)
            .finish()
    }
}

pub struct WaveTable {
    /// Offset into the wave blob (`snd_unk1`/`snd_unk2`).
    pub base: u32,
    pub len: i32,
    pub wave_type: u8,
    pub flags: u8,
    pub loop_info: Option<AdpcmLoop>,
    pub book: Option<AdpcmBook>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for WaveTable {
    fn clone(&self) -> Self {
        Self {
            base: self.base.clone(),
            len: self.len.clone(),
            wave_type: self.wave_type.clone(),
            flags: self.flags.clone(),
            loop_info: self.loop_info.clone(),
            book: self.book.clone(),
        }
    }
}
impl core::fmt::Debug for WaveTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WaveTable")
            .field("base", &self.base)
            .field("len", &self.len)
            .field("wave_type", &self.wave_type)
            .field("flags", &self.flags)
            .field("loop_info", &self.loop_info)
            .field("book", &self.book)
            .finish()
    }
}

pub struct Sound {
    pub envelope: Envelope,
    pub key_map: KeyMap,
    pub wavetable: WaveTable,
    pub sample_pan: u8,
    pub sample_volume: u8,
    pub flags: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Sound {
    fn clone(&self) -> Self {
        Self {
            envelope: self.envelope.clone(),
            key_map: self.key_map.clone(),
            wavetable: self.wavetable.clone(),
            sample_pan: self.sample_pan.clone(),
            sample_volume: self.sample_volume.clone(),
            flags: self.flags.clone(),
        }
    }
}
impl core::fmt::Debug for Sound {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Sound")
            .field("envelope", &self.envelope)
            .field("key_map", &self.key_map)
            .field("wavetable", &self.wavetable)
            .field("sample_pan", &self.sample_pan)
            .field("sample_volume", &self.sample_volume)
            .field("flags", &self.flags)
            .finish()
    }
}

pub struct Instrument {
    pub volume: u8,
    pub pan: u8,
    pub priority: u8,
    pub flags: u8,
    pub trem_type: u8,
    pub trem_rate: u8,
    pub trem_depth: u8,
    pub trem_delay: u8,
    pub vib_type: u8,
    pub vib_rate: u8,
    pub vib_depth: u8,
    pub vib_delay: u8,
    pub bend_range: i16,
    pub sounds: Vec<Sound>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Instrument {
    fn clone(&self) -> Self {
        Self {
            volume: self.volume.clone(),
            pan: self.pan.clone(),
            priority: self.priority.clone(),
            flags: self.flags.clone(),
            trem_type: self.trem_type.clone(),
            trem_rate: self.trem_rate.clone(),
            trem_depth: self.trem_depth.clone(),
            trem_delay: self.trem_delay.clone(),
            vib_type: self.vib_type.clone(),
            vib_rate: self.vib_rate.clone(),
            vib_depth: self.vib_depth.clone(),
            vib_delay: self.vib_delay.clone(),
            bend_range: self.bend_range.clone(),
            sounds: self.sounds.clone(),
        }
    }
}
impl core::fmt::Debug for Instrument {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Instrument")
            .field("volume", &self.volume)
            .field("pan", &self.pan)
            .field("priority", &self.priority)
            .field("flags", &self.flags)
            .field("trem_type", &self.trem_type)
            .field("trem_rate", &self.trem_rate)
            .field("trem_depth", &self.trem_depth)
            .field("trem_delay", &self.trem_delay)
            .field("vib_type", &self.vib_type)
            .field("vib_rate", &self.vib_rate)
            .field("vib_depth", &self.vib_depth)
            .field("vib_delay", &self.vib_delay)
            .field("bend_range", &self.bend_range)
            .field("sounds", &self.sounds)
            .finish()
    }
}

pub struct Bank {
    pub inst_count: i16,
    pub sample_rate: i32,
    /// Index of the percussion instrument (`ALBank:
    /// percussion` pointer @8), if the bank has one.
    /// `__initChanState` puts channel 9 on it.
    pub percussion: Option<usize>,
    pub instruments: Vec<Instrument>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Bank {
    fn clone(&self) -> Self {
        Self {
            inst_count: self.inst_count.clone(),
            sample_rate: self.sample_rate.clone(),
            percussion: self.percussion.clone(),
            instruments: self.instruments.clone(),
        }
    }
}
impl core::fmt::Debug for Bank {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Bank")
            .field("inst_count", &self.inst_count)
            .field("sample_rate", &self.sample_rate)
            .field("percussion", &self.percussion)
            .field("instruments", &self.instruments)
            .finish()
    }
}

pub struct BankFile {
    pub revision: u16,
    pub banks: Vec<Bank>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BankFile {
    fn clone(&self) -> Self {
        Self {
            revision: self.revision.clone(),
            banks: self.banks.clone(),
        }
    }
}
impl core::fmt::Debug for BankFile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BankFile")
            .field("revision", &self.revision)
            .field("banks", &self.banks)
            .finish()
    }
}

pub struct SeqData {
    pub offset: u32,
    pub len: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqData {
    fn clone(&self) -> Self {
        Self {
            offset: self.offset.clone(),
            len: self.len.clone(),
        }
    }
}
impl core::fmt::Debug for SeqData {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqData")
            .field("offset", &self.offset)
            .field("len", &self.len)
            .finish()
    }
}

pub struct SeqFile {
    pub revision: u16,
    pub seqs: Vec<SeqData>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqFile {
    fn clone(&self) -> Self {
        Self {
            revision: self.revision.clone(),
            seqs: self.seqs.clone(),
        }
    }
}
impl core::fmt::Debug for SeqFile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqFile")
            .field("revision", &self.revision)
            .field("seqs", &self.seqs)
            .finish()
    }
}

fn be_u16(data: &[u8], off: usize) -> u16 {
    u16::from_be_bytes([data[off], data[off + 1]])
}

fn be_i16(data: &[u8], off: usize) -> i16 {
    i16::from_be_bytes([data[off], data[off + 1]])
}

fn be_u32(data: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn be_i32(data: &[u8], off: usize) -> i32 {
    i32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn parse_envelope(data: &[u8], off: usize) -> Result<Envelope, &'static str> {
    if off + 14 > data.len() {
        return Err("envelope outside bank file");
    }
    Ok(Envelope {
        attack_time: be_i32(data, off),
        decay_time: be_i32(data, off + 4),
        release_time: be_i32(data, off + 8),
        attack_volume: data[off + 12],
        decay_volume: data[off + 13],
    })
}

fn parse_key_map(data: &[u8], off: usize) -> Result<KeyMap, &'static str> {
    if off + 6 > data.len() {
        return Err("key map outside bank file");
    }
    Ok(KeyMap {
        velocity_min: data[off],
        velocity_max: data[off + 1],
        key_min: data[off + 2],
        key_max: data[off + 3],
        key_base: data[off + 4],
        detune: data[off + 5] as i8,
    })
}

fn parse_wavetable(data: &[u8], off: usize) -> Result<WaveTable, &'static str> {
    if off + 18 > data.len() {
        return Err("wavetable outside bank file");
    }
    let base = be_u32(data, off);
    let len = be_i32(data, off + 4);
    let wave_type = data[off + 8];
    let flags = data[off + 9];
    let mut loop_info: Option<AdpcmLoop> = None;
    let mut book: Option<AdpcmBook> = None;
    if wave_type == WAVE_ADPCM {
        let loop_ptr = be_u32(data, off + 12);
        let book_ptr = be_u32(data, off + 16);
        if loop_ptr != 0 {
            if loop_ptr as usize + 12 > data.len() {
                return Err("ADPCM loop outside bank file");
            }
            let mut state = [0i16; 16];
            let mut i = 0usize;
            while i < 16 {
                let at = loop_ptr as usize + 12 + i * 2;
                if at + 2 <= data.len() {
                    state[i] = be_i16(data, at);
                }
                i += 1;
            }
            loop_info = Some(AdpcmLoop {
                start: be_u32(data, loop_ptr as usize),
                end: be_u32(data, loop_ptr as usize + 4),
                count: be_i32(data, loop_ptr as usize + 8),
                state,
            });
        }
        if book_ptr != 0 {
            if book_ptr as usize + 8 > data.len() {
                return Err("ADPCM book outside bank file");
            }
            let order = be_i32(data, book_ptr as usize);
            let npredictors = be_i32(data, book_ptr as usize + 4);
            if order < 0 || npredictors < 0 || order > 8 || npredictors > 8 {
                return Err("ADPCM book order out of range");
            }
            let count = (order * npredictors) as usize;
            if book_ptr as usize + 8 + count * 2 > data.len() {
                return Err("ADPCM book coefficients outside bank file");
            }
            let mut coefs: Vec<i16> = Vec::new();
            let mut i = 0usize;
            while i < count {
                coefs.push(be_i16(data, book_ptr as usize + 8 + i * 2));
                i += 1;
            }
            book = Some(AdpcmBook { order, npredictors, coefs });
        }
    }
    Ok(WaveTable { base, len, wave_type, flags, loop_info, book })
}

fn parse_sound(data: &[u8], off: usize) -> Result<Sound, &'static str> {
    if off + 16 > data.len() {
        return Err("sound outside bank file");
    }
    let envelope_ptr = be_u32(data, off) as usize;
    let key_map_ptr = be_u32(data, off + 4) as usize;
    if envelope_ptr == 0 || key_map_ptr == 0 {
        return Err("sound has a null envelope or key map");
    }
    let envelope = parse_envelope(data, envelope_ptr)?;
    let key_map = parse_key_map(data, key_map_ptr)?;
    let wavetable_ptr = be_u32(data, off + 8) as usize;
    let wavetable = parse_wavetable(data, wavetable_ptr)?;
    Ok(Sound {
        envelope,
        key_map,
        wavetable,
        sample_pan: data[off + 12],
        sample_volume: data[off + 13],
        flags: data[off + 14],
    })
}

fn parse_instrument(data: &[u8], off: usize) -> Result<Instrument, &'static str> {
    if off + 16 > data.len() {
        return Err("instrument outside bank file");
    }
    let sound_count = be_i16(data, off + 14);
    if sound_count < 0 || sound_count > 512 {
        return Err("instrument sound count out of range");
    }
    let mut sounds: Vec<Sound> = Vec::new();
    let mut i = 0usize;
    while i < sound_count as usize {
        let ptr = be_u32(data, off + 16 + i * 4) as usize;
        sounds.push(parse_sound(data, ptr)?);
        i += 1;
    }
    Ok(Instrument {
        volume: data[off],
        pan: data[off + 1],
        priority: data[off + 2],
        flags: data[off + 3],
        trem_type: data[off + 4],
        trem_rate: data[off + 5],
        trem_depth: data[off + 6],
        trem_delay: data[off + 7],
        vib_type: data[off + 8],
        vib_rate: data[off + 9],
        vib_depth: data[off + 10],
        vib_delay: data[off + 11],
        bend_range: be_i16(data, off + 12),
        sounds,
    })
}

fn parse_bank(data: &[u8], off: usize) -> Result<Bank, &'static str> {
    if off + 12 > data.len() {
        return Err("bank outside bank file");
    }
    let inst_count = be_i16(data, off);
    let sample_rate = be_i32(data, off + 4);
    let percussion_ptr = be_u32(data, off + 8) as usize;
    if inst_count < 0 || inst_count > 256 {
        return Err("bank instrument count out of range");
    }
    let mut instruments: Vec<Instrument> = Vec::new();
    let mut percussion: Option<usize> = None;
    let mut i = 0usize;
    while i < inst_count as usize {
        let ptr = be_u32(data, off + 12 + i * 4) as usize;
        if ptr == percussion_ptr {
            percussion = Some(i);
        }
        instruments.push(parse_instrument(data, ptr)?);
        i += 1;
    }
    Ok(Bank { inst_count, sample_rate, percussion, instruments })
}

/// Parse an `ALBankFile` (decompressed bank bytes). All
/// pointers in the file are offsets from the file base.
pub fn parse_bank_file(data: &[u8]) -> Result<BankFile, &'static str> {
    if data.len() < 4 {
        return Err("bank file too short");
    }
    let revision = be_u16(data, 0);
    if revision != AL_BANK_VERSION {
        return Err("bad bank file revision");
    }
    let bank_count = be_i16(data, 2);
    if bank_count < 0 || bank_count > 8 {
        return Err("bank count out of range");
    }
    let mut banks: Vec<Bank> = Vec::new();
    let mut i = 0usize;
    while i < bank_count as usize {
        let ptr = be_u32(data, 4 + i * 4) as usize;
        banks.push(parse_bank(data, ptr)?);
        i += 1;
    }
    Ok(BankFile { revision, banks })
}

/// Parse an `ALSeqFile` (raw sequence-file bytes).
pub fn parse_seq_file(data: &[u8]) -> Result<SeqFile, &'static str> {
    if data.len() < 4 {
        return Err("sequence file too short");
    }
    let revision = be_u16(data, 0);
    if revision != AL_SEQ_VERSION {
        return Err("bad sequence file revision");
    }
    let seq_count = be_i16(data, 2);
    if seq_count < 0 || seq_count > 256 {
        return Err("sequence count out of range");
    }
    let mut seqs: Vec<SeqData> = Vec::new();
    let mut i = 0usize;
    while i < seq_count as usize {
        let off = 4 + i * 8;
        if off + 8 > data.len() {
            return Err("sequence entry outside file");
        }
        seqs.push(SeqData { offset: be_u32(data, off), len: be_i32(data, off + 4) });
        i += 1;
    }
    Ok(SeqFile { revision, seqs })
}

/// Decode one ADPCM wavetable to PCM16 samples (mono). The
/// wave data is the `len` bytes at `wave[base..]`; the book
/// supplies the predictor coefficients (order 2). The
/// straight decode (no loop repeats) is returned; the loop
/// is a player concern (see `Voice`).
///
/// Fidelity note: the RSP decoder in `load.c` restarts the
/// frame containing the loop start with the loop's saved
/// `ADPCM_STATE` when it wraps, so a looped replay is not
/// bit-identical to the straight linear decode past the loop
/// start. The port replays the linearly decoded
/// [loop.start, loop.end) segment on wrap; the predictor
/// state at the wrap is the linear-decode state, not the
/// saved loop state. The difference is bounded to the
/// predictor tail of one 16-sample frame at each wrap.
pub fn decode_adpcm(wave: &[u8], table: &WaveTable) -> Result<Vec<i16>, &'static str> {
    if table.wave_type != WAVE_ADPCM {
        return Err("not an ADPCM wavetable");
    }
    let book = table.book.as_ref().ok_or("ADPCM wavetable has no book")?;
    if book.order != 2 {
        return Err("ADPCM book order is not 2");
    }
    let base = table.base as usize;
    let len = table.len as usize;
    if base + len > wave.len() {
        return Err("ADPCM wave data outside blob");
    }
    let data = &wave[base..base + len];
    let frames = len / 9;
    let mut out: Vec<i16> = Vec::new();
    let mut prev1: i32 = 0;
    let mut prev2: i32 = 0;
    let mut f = 0usize;
    while f < frames {
        let header = data[f * 9];
        let scale = (header >> 4) as i32;
        let predictor = (header & 0x0F) as usize;
        let c0: i32 = if predictor * 2 < book.coefs.len() {
            book.coefs[predictor * 2] as i32
        } else {
            0
        };
        let c1: i32 = if predictor * 2 + 1 < book.coefs.len() {
            book.coefs[predictor * 2 + 1] as i32
        } else {
            0
        };
        let mut n = 0usize;
        while n < 16 {
            let byte = data[f * 9 + 1 + n / 2];
            let nibble_raw = if n % 2 == 0 { (byte >> 4) & 0x0F } else { byte & 0x0F };
            let nibble: i32 = if nibble_raw >= 8 { nibble_raw as i32 - 16 } else { nibble_raw as i32 };
            let mut sample = (nibble << scale) + ((c0 * prev1 + c1 * prev2) >> 11);
            if sample > 32767 {
                sample = 32767;
            }
            if sample < -32768 {
                sample = -32768;
            }
            out.push(sample as i16);
            prev2 = prev1;
            prev1 = sample;
            n += 1;
        }
        f += 1;
    }
    Ok(out)
}

/// Load a sound bank out of a ROM image: blast-decode the
/// bank (System A, a3 0xD), parse it, and return the bank
/// file plus the wave blob (`snd_unk1` for bank 0,
/// `snd_unk2` for bank 1).
pub fn load_bank_from_rom(rom: &[u8], bank_index: usize) -> Result<(BankFile, Vec<u8>), &'static str> {
    let (rom_off, rom_len, unk_off, unk_len) = if bank_index == 0 {
        (SND_BANK0_ROM, SND_BANK0_LEN, SND_UNK1_ROM, SND_UNK1_LEN)
    } else if bank_index == 1 {
        (SND_BANK1_ROM, SND_BANK1_LEN, SND_UNK2_ROM, SND_UNK2_LEN)
    } else {
        return Err("bank index out of range");
    };
    if rom_off + rom_len > rom.len() || unk_off + unk_len > rom.len() {
        return Err("sound bank ROM span outside image");
    }
    let (decoded, _) = crate::n64::blast::blast_decode_rom(rom, rom_off, rom_len, crate::n64::blast::BLAST_A3_BACKDROP_BANK)?;
    let bank_file = parse_bank_file(&decoded)?;
    let wave = rom[unk_off..unk_off + unk_len].to_vec();
    Ok((bank_file, wave))
}

/// Load the sequence file out of a ROM image (raw, no
/// decompression).
pub fn load_seq_file_from_rom(rom: &[u8]) -> Result<SeqFile, &'static str> {
    if SND_SEQFILE_ROM + SND_SEQFILE_LEN > rom.len() {
        return Err("sequence file ROM span outside image");
    }
    parse_seq_file(&rom[SND_SEQFILE_ROM..SND_SEQFILE_ROM + SND_SEQFILE_LEN])
}

/// Raw sequence-file bytes out of a ROM image (the sequences
/// themselves are read out of this blob by offset/length).
pub fn load_seq_bytes_from_rom(rom: &[u8]) -> Result<Vec<u8>, &'static str> {
    if SND_SEQFILE_ROM + SND_SEQFILE_LEN > rom.len() {
        return Err("sequence file ROM span outside image");
    }
    Ok(rom[SND_SEQFILE_ROM..SND_SEQFILE_ROM + SND_SEQFILE_LEN].to_vec())
}

/// The raw bytes of one sequence (`musicPlayTune` DMA: the
/// `len` bytes at `seqArray[id].offset`, rounded up to an
/// even length — `music.c` adds 1 when the length is odd).
pub fn seq_bytes(seq_file_data: &[u8], seq_file: &SeqFile, id: usize) -> Result<Vec<u8>, &'static str> {
    if id >= seq_file.seqs.len() {
        return Err("sequence id out of range");
    }
    let entry = &seq_file.seqs[id];
    if entry.len < 0 {
        return Err("sequence length is negative");
    }
    let mut len = entry.len as usize;
    if len & 1 != 0 {
        len += 1;
    }
    let off = entry.offset as usize;
    if off + len > seq_file_data.len() {
        return Err("sequence bytes outside sequence file");
    }
    Ok(seq_file_data[off..off + len].to_vec())
}

/// Compact sequence format (`audio/cseq.c`, `ALCSeq` in
/// `include/2.0D/PR/libaudio.h`).
///
/// A sequence is an `ALCMidiHdr`: 16 big-endian u32 track
/// offsets, then a big-endian u32 `division` (ticks per
/// quarter note; 384 in every sequence in this ROM, verified
/// by walking all 66). A track is a stream of delta-time
/// (variable-length) + event pairs. Events:
///   `0xFF 0x51 b1 b2 b3` — tempo meta, microseconds per
///     quarter note (3 bytes, big-endian).
///   `0xFF 0x2F` — end of track; the last remaining track
///     ending ends the sequence (`AL_SEQ_END_EVT`).
///   `0xFF 0x2E b b` — loop start (the two bytes are read
///     and ignored by `cseq.c`).
///   `0xFF 0x2D loopCt curLpCt off32` — loop end: `curLpCt`
///     is the remaining count stored IN the sequence data
///     (mutated in place by the player); 0 means the loop is
///     done (reset `curLpCt` to `loopCt` and continue past
///     the event), 0xFF means loop forever, otherwise
///     decrement and jump back `off32` bytes from the end of
///     the event.
///   MIDI channel messages with running status: note-on
///     (0x90) carries a variable-length duration after the
///     velocity (note-off is generated from the duration by
///     the player — the data contains no 0x80 events);
///     program change (0xC0) and channel pressure (0xD0)
///     carry only one data byte; control change (0xB0),
///     pitch bend (0xE0), poly pressure (0xA0) carry two.
///   `0xFE` block code — the compression: `0xFE hi lo len`
///     replays `len` bytes from `backup = (hi<<8)|lo` bytes
///     back (plus 4 for the code itself); a doubled `0xFE
///     0xFE` is a literal 0xFE byte.
///
/// The player reads the earliest pending delta across the
/// 16 tracks (`alCSeqNextEvent` / `__alCSeqNextDelta`).
/// `next_delta` mirrors `__alCSeqNextDelta` (peek the time
/// to the next event without consuming it); `next_event`
/// mirrors `alCSeqNextEvent` (consume it). Event `ticks`
/// are absolute sequence ticks (`lastTicks` in the C); the
/// C event itself carries the delta — the port reports the
/// absolute tick, computed from the same `lastTicks`.
///
/// Where the C reads one variable-length value past the
/// final end-of-track event (`evt.type != AL_TRACK_END`),
/// the port does not: the value is discarded (the track is
/// dead) and the read could run past the sequence end.

/// MIDI meta status (`libaudio.h`: `AL_MIDI_Meta` 0xFF).
pub const MIDI_META: u8 = 0xFF;
/// Tempo meta type (`libaudio.h`: `AL_MIDI_META_TEMPO` 0x51).
pub const MIDI_META_TEMPO: u8 = 0x51;
/// End-of-track meta type (`libaudio.h`: `AL_MIDI_META_EOT` 0x2F).
pub const MIDI_META_EOT: u8 = 0x2F;
/// Block (backup) code (`libaudio.h`: `AL_CMIDI_BLOCK_CODE` 0xFE).
pub const CMIDI_BLOCK_CODE: u8 = 0xFE;
/// Loop-start meta type (`libaudio.h`: `AL_CMIDI_LOOPSTART_CODE` 0x2E).
pub const CMIDI_LOOPSTART_CODE: u8 = 0x2E;
/// Loop-end meta type (`libaudio.h`: `AL_CMIDI_LOOPEND_CODE` 0x2D).
pub const CMIDI_LOOPEND_CODE: u8 = 0x2D;
/// Loop forever (`cseq.c`: `curLpCt == 0xFF`).
pub const LOOP_FOREVER: u8 = 0xFF;

/// One decoded sequence event. `ticks` is the absolute
/// sequence tick of the event.
pub enum SeqEvent {
    Midi {
        track: u8,
        status: u8,
        byte1: u8,
        byte2: u8,
        duration: u32,
        ticks: u32,
    },
    Tempo {
        us_per_quarter: u32,
        ticks: u32,
    },
    TrackEnd {
        track: u8,
        ticks: u32,
    },
    SeqEnd {
        ticks: u32,
    },
    LoopStart {
        ticks: u32,
    },
    LoopEnd {
        ticks: u32,
    },
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqEvent {
    fn clone(&self) -> Self {
        match self {
            Self::Midi { track, status, byte1, byte2, duration, ticks } => Self::Midi { track: track.clone(), status: status.clone(), byte1: byte1.clone(), byte2: byte2.clone(), duration: duration.clone(), ticks: ticks.clone() },
            Self::Tempo { us_per_quarter, ticks } => Self::Tempo { us_per_quarter: us_per_quarter.clone(), ticks: ticks.clone() },
            Self::TrackEnd { track, ticks } => Self::TrackEnd { track: track.clone(), ticks: ticks.clone() },
            Self::SeqEnd { ticks } => Self::SeqEnd { ticks: ticks.clone() },
            Self::LoopStart { ticks } => Self::LoopStart { ticks: ticks.clone() },
            Self::LoopEnd { ticks } => Self::LoopEnd { ticks: ticks.clone() },
        }
    }
}
impl Copy for SeqEvent {}
impl core::fmt::Debug for SeqEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Midi { track, status, byte1, byte2, duration, ticks } => f.debug_struct("Midi")
                .field("track", track)
                .field("status", status)
                .field("byte1", byte1)
                .field("byte2", byte2)
                .field("duration", duration)
                .field("ticks", ticks)
                .finish(),
            Self::Tempo { us_per_quarter, ticks } => f.debug_struct("Tempo")
                .field("us_per_quarter", us_per_quarter)
                .field("ticks", ticks)
                .finish(),
            Self::TrackEnd { track, ticks } => f.debug_struct("TrackEnd")
                .field("track", track)
                .field("ticks", ticks)
                .finish(),
            Self::SeqEnd { ticks } => f.debug_struct("SeqEnd")
                .field("ticks", ticks)
                .finish(),
            Self::LoopStart { ticks } => f.debug_struct("LoopStart")
                .field("ticks", ticks)
                .finish(),
            Self::LoopEnd { ticks } => f.debug_struct("LoopEnd")
                .field("ticks", ticks)
                .finish(),
        }
    }
}
impl PartialEq for SeqEvent {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Midi { track: a_track, status: a_status, byte1: a_byte1, byte2: a_byte2, duration: a_duration, ticks: a_ticks }, Self::Midi { track: b_track, status: b_status, byte1: b_byte1, byte2: b_byte2, duration: b_duration, ticks: b_ticks }) => a_track == b_track && a_status == b_status && a_byte1 == b_byte1 && a_byte2 == b_byte2 && a_duration == b_duration && a_ticks == b_ticks,
            (Self::Tempo { us_per_quarter: a_us_per_quarter, ticks: a_ticks }, Self::Tempo { us_per_quarter: b_us_per_quarter, ticks: b_ticks }) => a_us_per_quarter == b_us_per_quarter && a_ticks == b_ticks,
            (Self::TrackEnd { track: a_track, ticks: a_ticks }, Self::TrackEnd { track: b_track, ticks: b_ticks }) => a_track == b_track && a_ticks == b_ticks,
            (Self::SeqEnd { ticks: a_ticks }, Self::SeqEnd { ticks: b_ticks }) => a_ticks == b_ticks,
            (Self::LoopStart { ticks: a_ticks }, Self::LoopStart { ticks: b_ticks }) => a_ticks == b_ticks,
            (Self::LoopEnd { ticks: a_ticks }, Self::LoopEnd { ticks: b_ticks }) => a_ticks == b_ticks,
            _ => false,
        }
    }
}
impl Eq for SeqEvent {}

/// A parsed compact sequence (`ALCSeq` header + owned bytes).
/// The bytes are owned because the player mutates loop counts
/// in place, exactly as the C mutates its DMA-loaded copy.
pub struct CSeq {
    pub division: u32,
    pub track_offsets: [u32; 16],
    pub data: Vec<u8>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CSeq {
    fn clone(&self) -> Self {
        Self {
            division: self.division.clone(),
            track_offsets: self.track_offsets.clone(),
            data: self.data.clone(),
        }
    }
}
impl core::fmt::Debug for CSeq {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CSeq")
            .field("division", &self.division)
            .field("track_offsets", &self.track_offsets)
            .field("data", &self.data)
            .finish()
    }
}

impl CSeq {
    /// Parse an `ALCMidiHdr` + track data (`alCSeqNew` header
    /// read). The sequence must be at least the 68-byte header.
    pub fn new(data: &[u8]) -> Result<CSeq, &'static str> {
        if data.len() < 68 {
            return Err("sequence shorter than the ALCMidiHdr");
        }
        let mut track_offsets = [0u32; 16];
        let mut i = 0usize;
        while i < 16 {
            track_offsets[i] = be_u32(data, i * 4);
            i += 1;
        }
        let division = be_u32(data, 64);
        if division == 0 {
            return Err("sequence division is zero");
        }
        Ok(CSeq { division, track_offsets, data: data.to_vec() })
    }

    /// Ticks to seconds at a tempo (`alCSeqTicksToSec`).
    pub fn ticks_to_sec(&self, ticks: i32, tempo: u32) -> f32 {
        (ticks as f32 * tempo as f32) / (self.division as f32 * 1_000_000.0)
    }

    /// Seconds to ticks at a tempo (`alCSeqSecToTicks`).
    pub fn sec_to_ticks(&self, sec: f32, tempo: u32) -> u32 {
        ((sec * 1_000_000.0) * self.division as f32 / tempo as f32) as u32
    }

    /// Quarter notes per tick (`alCSeqNew`: `qnpt = 1/division`).
    pub fn qnpt(&self) -> f32 {
        1.0 / self.division as f32
    }
}

/// Playback cursor over a `CSeq` (`ALCSeq` runtime state).
pub struct CSeqCursor {
    pub valid_tracks: u32,
    pub last_ticks: u32,
    pub last_delta_ticks: u32,
    pub delta_flag: bool,
    pub cur_pos: [usize; 16],
    pub bu_ptr: [usize; 16],
    pub bu_len: [u32; 16],
    pub last_status: [u8; 16],
    pub evt_delta: [u32; 16],
    /// Set when the track data is malformed (out-of-bounds
    /// read, unknown meta type, running status with no prior
    /// status). The C would fault or misbehave here; the port
    /// stops the sequence instead.
    pub error: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CSeqCursor {
    fn clone(&self) -> Self {
        Self {
            valid_tracks: self.valid_tracks.clone(),
            last_ticks: self.last_ticks.clone(),
            last_delta_ticks: self.last_delta_ticks.clone(),
            delta_flag: self.delta_flag.clone(),
            cur_pos: self.cur_pos.clone(),
            bu_ptr: self.bu_ptr.clone(),
            bu_len: self.bu_len.clone(),
            last_status: self.last_status.clone(),
            evt_delta: self.evt_delta.clone(),
            error: self.error.clone(),
        }
    }
}
impl core::fmt::Debug for CSeqCursor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CSeqCursor")
            .field("valid_tracks", &self.valid_tracks)
            .field("last_ticks", &self.last_ticks)
            .field("last_delta_ticks", &self.last_delta_ticks)
            .field("delta_flag", &self.delta_flag)
            .field("cur_pos", &self.cur_pos)
            .field("bu_ptr", &self.bu_ptr)
            .field("bu_len", &self.bu_len)
            .field("last_status", &self.last_status)
            .field("evt_delta", &self.evt_delta)
            .field("error", &self.error)
            .finish()
    }
}

impl CSeqCursor {
    /// Initialise a cursor (`alCSeqNew`): valid tracks are
    /// those with a nonzero offset; each track's first delta
    /// is read immediately.
    pub fn new(seq: &CSeq) -> CSeqCursor {
        let mut cursor = CSeqCursor {
            valid_tracks: 0,
            last_ticks: 0,
            last_delta_ticks: 0,
            delta_flag: true,
            cur_pos: [0usize; 16],
            bu_ptr: [0usize; 16],
            bu_len: [0u32; 16],
            last_status: [0u8; 16],
            evt_delta: [0u32; 16],
            error: false,
        };
        let mut i = 0usize;
        while i < 16 {
            let off = seq.track_offsets[i];
            if off != 0 {
                cursor.valid_tracks |= 1 << i;
                cursor.cur_pos[i] = off as usize;
                let delta = cursor.read_varlen(seq, i);
                cursor.evt_delta[i] = delta;
            }
            i += 1;
        }
        cursor
    }

    /// Read one track byte, honouring backup (`BU`) mode
    /// (`__getTrackByte`). Returns `None` on malformed data.
    fn get_track_byte(&mut self, seq: &CSeq, track: usize) -> Option<u8> {
        if self.bu_len[track] > 0 {
            let at = self.bu_ptr[track];
            if at >= seq.data.len() {
                self.error = true;
                return None;
            }
            let byte = seq.data[at];
            self.bu_ptr[track] = at + 1;
            self.bu_len[track] -= 1;
            return Some(byte);
        }
        let at = self.cur_pos[track];
        if at >= seq.data.len() {
            self.error = true;
            return None;
        }
        let byte = seq.data[at];
        self.cur_pos[track] = at + 1;
        if byte == CMIDI_BLOCK_CODE {
            let next_at = self.cur_pos[track];
            if next_at >= seq.data.len() {
                self.error = true;
                return None;
            }
            let next_byte = seq.data[next_at];
            self.cur_pos[track] = next_at + 1;
            if next_byte != CMIDI_BLOCK_CODE {
                let hi = next_byte;
                let lo_at = self.cur_pos[track];
                if lo_at >= seq.data.len() {
                    self.error = true;
                    return None;
                }
                let lo = seq.data[lo_at];
                self.cur_pos[track] = lo_at + 1;
                let len_at = self.cur_pos[track];
                if len_at >= seq.data.len() {
                    self.error = true;
                    return None;
                }
                let len = seq.data[len_at];
                self.cur_pos[track] = len_at + 1;
                let backup = ((hi as usize) << 8) + lo as usize;
                if self.cur_pos[track] < backup + 4 {
                    self.error = true;
                    return None;
                }
                self.bu_ptr[track] = self.cur_pos[track] - (backup + 4);
                self.bu_len[track] = len as u32;
                let at2 = self.bu_ptr[track];
                if at2 >= seq.data.len() {
                    self.error = true;
                    return None;
                }
                let byte2 = seq.data[at2];
                self.bu_ptr[track] = at2 + 1;
                self.bu_len[track] -= 1;
                return Some(byte2);
            }
        }
        Some(byte)
    }

    /// Read a variable-length delta (`__readVarLen`).
    fn read_varlen(&mut self, seq: &CSeq, track: usize) -> u32 {
        let first = match self.get_track_byte(seq, track) {
            Some(byte) => byte as u32,
            None => return 0,
        };
        let mut value = first;
        if value & 0x80 != 0 {
            value &= 0x7F;
            loop {
                let c = match self.get_track_byte(seq, track) {
                    Some(byte) => byte as u32,
                    None => break,
                };
                value = (value << 7) + (c & 0x7F);
                if c & 0x80 == 0 {
                    break;
                }
            }
        }
        value
    }

    /// Subtract the last event delta from every valid track's
    /// pending delta (the shared first step of
    /// `alCSeqNextEvent` / `__alCSeqNextDelta`).
    fn subtract_last_delta(&mut self) {
        let last = self.last_delta_ticks;
        let mut i = 0usize;
        while i < 16 {
            if (self.valid_tracks >> i) & 1 != 0 {
                self.evt_delta[i] = self.evt_delta[i].saturating_sub(last);
            }
            i += 1;
        }
    }

    /// Earliest pending delta across the valid tracks.
    fn earliest(&self) -> Option<(u32, usize)> {
        let mut first: u32 = 0xFFFF_FFFF;
        let mut track: usize = 0;
        let mut found = false;
        let mut i = 0usize;
        while i < 16 {
            if (self.valid_tracks >> i) & 1 != 0 {
                if self.evt_delta[i] < first {
                    first = self.evt_delta[i];
                    track = i;
                    found = true;
                }
            }
            i += 1;
        }
        if found {
            Some((first, track))
        } else {
            None
        }
    }

    /// Time in ticks to the next event without consuming it
    /// (`__alCSeqNextDelta`). Returns `None` when no track
    /// is valid. Sets `delta_flag` false so the following
    /// `next_event` does not subtract the last delta twice.
    pub fn next_delta(&mut self) -> Option<u32> {
        if self.valid_tracks == 0 || self.error {
            return None;
        }
        if self.delta_flag {
            self.subtract_last_delta();
        }
        let (first, _) = self.earliest()?;
        self.delta_flag = false;
        Some(first)
    }

    /// Consume and return the next event (`alCSeqNextEvent`).
    /// Returns `None` when the sequence is over or malformed.
    pub fn next_event(&mut self, seq: &mut CSeq) -> Option<SeqEvent> {
        if self.valid_tracks == 0 || self.error {
            return None;
        }
        if self.delta_flag {
            self.subtract_last_delta();
        }
        let (first, track) = self.earliest()?;
        let event = self.get_track_event(seq, track)?;
        let ticks = self.last_ticks + first;
        self.last_ticks = ticks;
        self.last_delta_ticks = first;
        match event {
            SeqEvent::TrackEnd { .. } | SeqEvent::SeqEnd { .. } => {
                // The C reads no following delta for a track
                // end (and the port skips the dead read the C
                // does after the final end-of-track, see the
                // module docs).
            }
            _ => {
                let delta = self.read_varlen(seq, track);
                self.evt_delta[track] += delta;
            }
        }
        self.delta_flag = true;
        let mut event = event;
        match &mut event {
            SeqEvent::Midi { ticks: t, .. }
            | SeqEvent::Tempo { ticks: t, .. }
            | SeqEvent::TrackEnd { ticks: t, .. }
            | SeqEvent::SeqEnd { ticks: t, .. }
            | SeqEvent::LoopStart { ticks: t, .. }
            | SeqEvent::LoopEnd { ticks: t, .. } => *t = ticks,
        }
        Some(event)
    }

    /// Read one event from a track (`__alCSeqGetTrackEvent`).
    fn get_track_event(&mut self, seq: &mut CSeq, track: usize) -> Option<SeqEvent> {
        let status = self.get_track_byte(seq, track)?;
        if status == MIDI_META {
            let meta_type = self.get_track_byte(seq, track)?;
            if meta_type == MIDI_META_TEMPO {
                let byte1 = self.get_track_byte(seq, track)?;
                let byte2 = self.get_track_byte(seq, track)?;
                let byte3 = self.get_track_byte(seq, track)?;
                self.last_status[track] = 0;
                return Some(SeqEvent::Tempo {
                    us_per_quarter: ((byte1 as u32) << 16) | ((byte2 as u32) << 8) | byte3 as u32,
                    ticks: 0,
                });
            }
            if meta_type == MIDI_META_EOT {
                let flag: u32 = 1 << track;
                self.valid_tracks ^= flag;
                if self.valid_tracks != 0 {
                    return Some(SeqEvent::TrackEnd { track: track as u8, ticks: 0 });
                }
                return Some(SeqEvent::SeqEnd { ticks: 0 });
            }
            if meta_type == CMIDI_LOOPSTART_CODE {
                let _ = self.get_track_byte(seq, track)?;
                let _ = self.get_track_byte(seq, track)?;
                self.last_status[track] = 0;
                return Some(SeqEvent::LoopStart { ticks: 0 });
            }
            if meta_type == CMIDI_LOOPEND_CODE {
                let pos = self.cur_pos[track];
                if pos + 6 > seq.data.len() {
                    self.error = true;
                    return None;
                }
                let loop_ct = seq.data[pos];
                let cur_lp_ct = seq.data[pos + 1];
                if cur_lp_ct == 0 {
                    seq.data[pos + 1] = loop_ct;
                    self.cur_pos[track] = pos + 6;
                } else {
                    if cur_lp_ct != LOOP_FOREVER {
                        seq.data[pos + 1] = cur_lp_ct - 1;
                    }
                    let offset = be_u32(&seq.data, pos + 2) as usize;
                    if offset > pos + 6 {
                        self.error = true;
                        return None;
                    }
                    self.cur_pos[track] = pos + 6 - offset;
                }
                self.last_status[track] = 0;
                return Some(SeqEvent::LoopEnd { ticks: 0 });
            }
            self.error = true;
            return None;
        }
        let (status_byte, byte1) = if status & 0x80 != 0 {
            let byte1 = self.get_track_byte(seq, track)?;
            self.last_status[track] = status;
            (status, byte1)
        } else {
            let last = self.last_status[track];
            if last == 0 {
                self.error = true;
                return None;
            }
            (last, status)
        };
        let kind = status_byte & 0xF0;
        let mut byte2: u8 = 0;
        let mut duration: u32 = 0;
        if kind != 0xC0 && kind != 0xD0 {
            byte2 = self.get_track_byte(seq, track)?;
            if kind == 0x90 {
                duration = self.read_varlen(seq, track);
            }
        }
        Some(SeqEvent::Midi {
            track: track as u8,
            status: status_byte,
            byte1,
            byte2,
            duration,
            ticks: 0,
        })
    }
}

/// Pitch ratio from cents (`audio/cents2ratio.c`:
/// `alCents2Ratio` — ratio = 2^(cents/1200), computed by
/// binary exponentiation with the per-cent factors
/// 1.00057779 (up) / 0.9994225441 (down)). Replicated
/// exactly, including the iterative multiplication order.
pub fn cents_to_ratio(cents: i32) -> f32 {
    let mut ratio: f32 = 1.0;
    let mut x: f32 = if cents >= 0 { 1.00057779 } else { 0.9994225441 };
    let mut remaining: i64 = cents as i64;
    if remaining < 0 {
        remaining = -remaining;
    }
    while remaining != 0 {
        if remaining & 1 != 0 {
            ratio *= x;
        }
        x *= x;
        remaining >>= 1;
    }
    ratio
}

/// Voice / mixer / custom FX (`audio/env.c`, `audio/resample.c`,
/// `audio/mainbus.c`, `audio/auxbus.c`, `audio/reverb.c`,
/// `audio/drvrNew.c`, `synthInternals.h`, `include/2.0D/PR/abi.h`).
///
/// Voice start (`AL_FILTER_START_VOICE_ALT` in `env.c`) and
/// every `AL_FILTER_SET_VOLUME` square the volume first:
/// `volume = (volume * volume) >> 15`, then
/// `cvolL = (volume * eqpower[pan]) >> 15`,
/// `cvolR = (volume * eqpower[127 - pan]) >> 15`. The dry/wet
/// split is `dryamt = eqpower[fxMix]`,
/// `wetamt = eqpower[127 - fxMix]`. Volume changes ramp
/// linearly in cvol space over the given time (`_getRate` /
/// `_getVol`); the port models that as a linear ramp of
/// `cvolL`/`cvolR` toward the target over `ramp_left` samples.
///
/// The resampler (`resample.c`) is linear interpolation at a
/// ratio quantized to `UNITY_PITCH` (0x8000 = 32768):
/// `ratio = (s32)(ratio * UNITY_PITCH) / UNITY_PITCH`,
/// clipped to `MAX_RATIO` 1.99996 (`abi.h`).
///
/// The RSP `aEnvMixer` with `A_AUX` sends each voice dry to
/// MAIN scaled by `cvol * dryamt` and wet to AUX scaled by
/// `cvol * wetamt`; `MainBus` sums AUX into MAIN at gain
/// 0x7fff (approx 1.0). So the final sample is
/// dry_sum + FX(wet_sum), with the FX output mono on both
/// channels. The port renders whole fields at once (the RSP
/// chunks into `AL_MAX_RSP_SAMPLES` 160-sample pieces; the
/// sums are identical).

/// Maximum resample ratio (`abi.h`: `MAX_RATIO` 1.99996).
pub const MAX_RATIO: f32 = 1.99996;
/// Resample ratio quantum (`abi.h`: `UNITY_PITCH` 0x8000).
pub const UNITY_PITCH: f32 = 32768.0;
/// FX delay-line length in samples: 170 ms at 40 samples/ms
/// (`reverb.c`: `CUSTOM_FX_PARAMS_N` length 170).
pub const FX_DELAY_LEN: usize = 6800;
/// Samples per millisecond in the FX params (`reverb.c`:
/// `ms` macro is 40 samples).
pub const FX_SAMPLES_PER_MS: i32 = 40;

/// One custom-FX section (`reverb.c`: `CUSTOM_FX_PARAMS_N`).
/// `input`/`output` are delay offsets in milliseconds;
/// `fbcoef`/`ffcoef`/`gain` are s16-scale coefficients
/// (divided by 32768); `rate`/`depth` drive the chorus
/// (`_doModFunc`); `lpcoef` is the one-pole lowpass
/// coefficient (divided by 32768, `drvrNew.c`
/// `init_lpfilter`: `y[n] = x[n]*(1-k) + y[n-1]*k`).
pub struct FxSection {
    pub input_ms: i32,
    pub output_ms: i32,
    pub fbcoef: i32,
    pub ffcoef: i32,
    pub gain: i32,
    pub rate: i32,
    pub depth: i32,
    pub lpcoef: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for FxSection {
    fn clone(&self) -> Self {
        Self {
            input_ms: self.input_ms.clone(),
            output_ms: self.output_ms.clone(),
            fbcoef: self.fbcoef.clone(),
            ffcoef: self.ffcoef.clone(),
            gain: self.gain.clone(),
            rate: self.rate.clone(),
            depth: self.depth.clone(),
            lpcoef: self.lpcoef.clone(),
        }
    }
}
impl Copy for FxSection {}
impl core::fmt::Debug for FxSection {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FxSection")
            .field("input_ms", &self.input_ms)
            .field("output_ms", &self.output_ms)
            .field("fbcoef", &self.fbcoef)
            .field("ffcoef", &self.ffcoef)
            .field("gain", &self.gain)
            .field("rate", &self.rate)
            .field("depth", &self.depth)
            .field("lpcoef", &self.lpcoef)
            .finish()
    }
}

/// The eight FX sections (`audi.c`: `CUSTOM_FX_PARAMS_N`).
pub const FX_SECTIONS: [FxSection; 8] = [
    FxSection { input_ms: 0, output_ms: 4, fbcoef: 9830, ffcoef: -9830, gain: 0x0000, rate: 0x0000, depth: 0x00, lpcoef: 0x0000 },
    FxSection { input_ms: 4, output_ms: 8, fbcoef: 9830, ffcoef: -9830, gain: 0x2b84, rate: 0x0000, depth: 0x00, lpcoef: 0x2500 },
    FxSection { input_ms: 20, output_ms: 64, fbcoef: 16384, ffcoef: -16384, gain: 0x11eb, rate: 0x0000, depth: 0x00, lpcoef: 0x3000 },
    FxSection { input_ms: 24, output_ms: 48, fbcoef: 8192, ffcoef: -8192, gain: 0x0000, rate: 0x0000, depth: 0x00, lpcoef: 0x0000 },
    FxSection { input_ms: 80, output_ms: 140, fbcoef: 16384, ffcoef: -16384, gain: 0x11eb, rate: 0x0000, depth: 0x00, lpcoef: 0x3500 },
    FxSection { input_ms: 84, output_ms: 120, fbcoef: 8192, ffcoef: -8192, gain: 0x0000, rate: 0x0000, depth: 0x00, lpcoef: 0x0000 },
    FxSection { input_ms: 120, output_ms: 136, fbcoef: 8192, ffcoef: -8192, gain: 0x0000, rate: 0x0000, depth: 0x00, lpcoef: 0x0000 },
    FxSection { input_ms: 0, output_ms: 148, fbcoef: 13000, ffcoef: -13000, gain: 0x0000, rate: 0x017c, depth: 0x0a, lpcoef: 0x4500 },
];

/// Custom FX unit (`reverb.c`: `alFxPull`). The delay line
/// holds 6800 mono samples; the wet input is the mono mix
/// `0.707 * (L + R)` of the AUX bus. Each section reads at
/// its input and output offsets, applies feed-forward /
/// feed-back / one-pole lowpass, and adds its gain-scaled
/// output to the mono FX output. Only section 8 has a
/// chorus (`rate`/`depth`); its read position is modulated
/// by a triangle wave (`_doModFunc`), which the port
/// advances per sample (the C advances it once per pull by
/// `rsinc * count` — over a 368-sample field the difference
/// is under 0.01 of a sample of modulation, so the two are
/// equivalent here).
pub struct FxUnit {
    pub delay: Vec<f32>,
    pub wptr: usize,
    pub lp_state: [f32; 8],
    pub chorus_phase: f32,
    pub chorus_dir: f32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for FxUnit {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FxUnit")
            .field("delay", &self.delay)
            .field("wptr", &self.wptr)
            .field("lp_state", &self.lp_state)
            .field("chorus_phase", &self.chorus_phase)
            .field("chorus_dir", &self.chorus_dir)
            .finish()
    }
}

impl FxUnit {
    pub fn new() -> FxUnit {
        FxUnit {
            delay: vec![0.0; FX_DELAY_LEN],
            wptr: 0,
            lp_state: [0.0; 8],
            chorus_phase: 0.0,
            chorus_dir: 1.0,
        }
    }

    fn read_at(&self, offset_samples: i32) -> f32 {
        let len = FX_DELAY_LEN as i32;
        let mut pos = self.wptr as i32 - offset_samples;
        while pos < 0 {
            pos += len;
        }
        while pos >= len {
            pos -= len;
        }
        self.delay[pos as usize]
    }

    fn read_at_f32(&self, offset: f32) -> f32 {
        let len = FX_DELAY_LEN as i32;
        let mut pos = self.wptr as f32 - offset;
        while pos < 0.0 {
            pos += len as f32;
        }
        while pos >= len as f32 {
            pos -= len as f32;
        }
        let i0 = pos as usize;
        let frac = pos - i0 as f32;
        let i1 = if i0 + 1 >= FX_DELAY_LEN { 0 } else { i0 + 1 };
        self.delay[i0] + (self.delay[i1] - self.delay[i0]) * frac
    }

    fn write_at(&mut self, offset_samples: i32, value: f32) {
        let len = FX_DELAY_LEN as i32;
        let mut pos = self.wptr as i32 - offset_samples;
        while pos < 0 {
            pos += len;
        }
        while pos >= len {
            pos -= len;
        }
        self.delay[pos as usize] = value;
    }

    /// Process one wet mono sample; returns the mono FX output.
    pub fn process(&mut self, wet: f32) -> f32 {
        self.delay[self.wptr] = wet;
        let mut output: f32 = 0.0;
        let mut s = 0usize;
        while s < 8 {
            let sec = FX_SECTIONS[s];
            let in_off = sec.input_ms * FX_SAMPLES_PER_MS;
            let out_off = sec.output_ms * FX_SAMPLES_PER_MS;
            let mut buff1 = self.read_at(in_off);
            let chorus = sec.rate != 0;
            let mut buff2 = if chorus {
                // `_doModFunc`: triangle wave, `rsinc =
                // rate / 0xffffff`, gain in samples =
                // (depth / 173123.404906676) * (output-input).
                let rsinc = sec.rate as f32 / 16777215.0;
                self.chorus_phase += self.chorus_dir * rsinc;
                if self.chorus_phase > 1.0 {
                    self.chorus_phase = 2.0 - self.chorus_phase;
                    self.chorus_dir = -1.0;
                } else if self.chorus_phase < -1.0 {
                    self.chorus_phase = -2.0 - self.chorus_phase;
                    self.chorus_dir = 1.0;
                }
                let rsgain = (sec.depth as f32 / 173123.404906676) * (out_off - in_off) as f32;
                self.read_at_f32(out_off as f32 - self.chorus_phase * rsgain)
            } else {
                self.read_at(out_off)
            };
            if sec.ffcoef != 0 {
                buff2 += buff1 * sec.ffcoef as f32 / 32768.0;
                if !chorus && sec.lpcoef == 0 {
                    self.write_at(out_off, buff2);
                }
            }
            if sec.fbcoef != 0 {
                buff1 += buff2 * sec.fbcoef as f32 / 32768.0;
                self.write_at(in_off, buff1);
            }
            if sec.lpcoef != 0 {
                let k = sec.lpcoef as f32 / 32768.0;
                let y = buff2 * (1.0 - k) + self.lp_state[s] * k;
                self.lp_state[s] = y;
                buff2 = y;
            }
            if !chorus {
                self.write_at(out_off, buff2);
            }
            if sec.gain != 0 {
                output += buff2 * sec.gain as f32 / 32768.0;
            }
            s += 1;
        }
        self.wptr += 1;
        if self.wptr >= FX_DELAY_LEN {
            self.wptr = 0;
        }
        output
    }
}

/// One sounding voice: decoded mono PCM plus playback and
/// volume state. The envelope phase (attack/decay/sustain/
/// release) is owned by the player that started the voice
/// (`SeqPlayer` / `SfxPlayer`); the voice only holds the
/// current/target channel volumes and ramps between them.
pub struct Voice {
    pub active: bool,
    pub priority: u8,
    pub samples: Vec<i16>,
    pub pos: f32,
    pub ratio: f32,
    pub loop_start: usize,
    pub loop_end: usize,
    /// ADPCM loop count: 0 = no loop, -1 = loop forever,
    /// N > 0 = N repeats (`load.c` `_decodeChunk`).
    pub loop_count: i32,
    pub vol: i32,
    pub pan: i32,
    pub fxmix: i32,
    pub cvol_l: f32,
    pub cvol_r: f32,
    pub tgt_l: f32,
    pub tgt_r: f32,
    pub ramp_left: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for Voice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Voice")
            .field("active", &self.active)
            .field("priority", &self.priority)
            .field("samples", &self.samples)
            .field("pos", &self.pos)
            .field("ratio", &self.ratio)
            .field("loop_start", &self.loop_start)
            .field("loop_end", &self.loop_end)
            .field("loop_count", &self.loop_count)
            .field("vol", &self.vol)
            .field("pan", &self.pan)
            .field("fxmix", &self.fxmix)
            .field("cvol_l", &self.cvol_l)
            .field("cvol_r", &self.cvol_r)
            .field("tgt_l", &self.tgt_l)
            .field("tgt_r", &self.tgt_r)
            .field("ramp_left", &self.ramp_left)
            .finish()
    }
}

impl Voice {
    pub fn new() -> Voice {
        Voice {
            active: false,
            priority: 0,
            samples: Vec::new(),
            pos: 0.0,
            ratio: 1.0,
            loop_start: 0,
            loop_end: 0,
            loop_count: 0,
            vol: 0,
            pan: PAN_CENTER,
            fxmix: DEFAULT_FXMIX,
            cvol_l: 0.0,
            cvol_r: 0.0,
            tgt_l: 0.0,
            tgt_r: 0.0,
            ramp_left: 0,
        }
    }

    /// Start the voice on decoded samples (`alSynStartVoice`
    /// + `AL_FILTER_START_VOICE_ALT`). `ratio` is the
    /// playback ratio (already cents-derived); it is clipped
    /// to `MAX_RATIO` and quantized to `UNITY_PITCH`.
    /// `vol` is the AL volume (0..32767); `pan` 0..127;
    /// `fxmix` 0..127. With `attack_samples` nonzero the
    /// channel volumes ramp from 1 to the target over that
    /// many samples (`env.c`: `cvolL/R = 1` initially);
    /// with zero they are set directly.
    pub fn start(&mut self, samples: Vec<i16>, ratio: f32, loop_start: usize, loop_end: usize, loop_count: i32, vol: i32, pan: i32, fxmix: i32, priority: u8, attack_samples: i32) {
        let mut ratio = ratio;
        if ratio > MAX_RATIO {
            ratio = MAX_RATIO;
        }
        if ratio <= 0.0 {
            ratio = 0.0001;
        }
        let ratio = ((ratio * UNITY_PITCH) as i32) as f32 / UNITY_PITCH;
        self.active = true;
        self.priority = priority;
        self.samples = samples;
        self.pos = 0.0;
        self.ratio = ratio;
        self.loop_start = loop_start;
        self.loop_end = loop_end;
        self.loop_count = loop_count;
        self.vol = vol;
        self.pan = pan;
        self.fxmix = fxmix;
        let vol_sq = (vol * vol) >> 15;
        self.tgt_l = vol_sq as f32 * EQPOWER[pan.clamp(0, 127) as usize] as f32 / 32768.0;
        self.tgt_r = vol_sq as f32 * EQPOWER[(127 - pan.clamp(0, 127)) as usize] as f32 / 32768.0;
        if attack_samples > 0 {
            self.cvol_l = 1.0;
            self.cvol_r = 1.0;
            self.ramp_left = attack_samples;
        } else {
            self.cvol_l = self.tgt_l;
            self.cvol_r = self.tgt_r;
            self.ramp_left = 0;
        }
    }

    /// Retarget the channel volumes (`AL_FILTER_SET_VOLUME`:
    /// the volume is squared, then split by pan). The ramp
    /// runs over `ramp_samples` (0 = snap immediately).
    pub fn set_volume(&mut self, vol: i32, pan: i32, ramp_samples: i32) {
        self.vol = vol;
        self.pan = pan;
        let vol_sq = (vol * vol) >> 15;
        self.tgt_l = vol_sq as f32 * EQPOWER[pan.clamp(0, 127) as usize] as f32 / 32768.0;
        self.tgt_r = vol_sq as f32 * EQPOWER[(127 - pan.clamp(0, 127)) as usize] as f32 / 32768.0;
        if ramp_samples > 0 {
            self.ramp_left = ramp_samples;
        } else {
            self.cvol_l = self.tgt_l;
            self.cvol_r = self.tgt_r;
            self.ramp_left = 0;
        }
    }

    /// Retarget only the FX mix (`alSynSetFXMix`).
    pub fn set_fxmix(&mut self, fxmix: i32) {
        self.fxmix = fxmix.clamp(0, 127);
    }

    /// Retarget the playback ratio (`alSynSetPitch`): the
    /// ratio is clipped to `MAX_RATIO` and quantized to
    /// `UNITY_PITCH`, as in `start`.
    pub fn set_ratio(&mut self, ratio: f32) {
        let mut ratio = ratio;
        if ratio > MAX_RATIO {
            ratio = MAX_RATIO;
        }
        if ratio <= 0.0 {
            ratio = 0.0001;
        }
        self.ratio = ((ratio * UNITY_PITCH) as i32) as f32 / UNITY_PITCH;
    }

    /// Dry/wet amounts for the current FX mix.
    pub fn dry_wet(&self) -> (f32, f32) {
        let fx = self.fxmix.clamp(0, 127) as usize;
        (EQPOWER[fx] as f32 / 32768.0, EQPOWER[127 - fx] as f32 / 32768.0)
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.samples = Vec::new();
    }
}

/// The physical voice pool (`music.c`: `maxPVoices` 24).
/// Allocation returns a free slot, or `None` when the
/// pool is exhausted (`alSynAllocVoice` fails the same
/// way). Stealing is the owning player's job: the
/// sequence player steals one of its own voice slots and
/// the SFX player steals one of its own sound states —
/// neither steals the other's voice.
pub struct VoicePool {
    pub voices: Vec<Voice>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for VoicePool {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VoicePool")
            .field("voices", &self.voices)
            .finish()
    }
}

impl VoicePool {
    pub fn new() -> VoicePool {
        let mut voices = Vec::new();
        let mut i = 0usize;
        while i < MAX_PHYSICAL_VOICES {
            voices.push(Voice::new());
            i += 1;
        }
        VoicePool { voices }
    }

    pub fn active_count(&self) -> usize {
        let mut n = 0usize;
        let mut i = 0usize;
        while i < self.voices.len() {
            if self.voices[i].active {
                n += 1;
            }
            i += 1;
        }
        n
    }

    pub fn alloc(&mut self, _priority: u8) -> Option<usize> {
        let mut i = 0usize;
        while i < self.voices.len() {
            if !self.voices[i].active {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    /// Mix `n` stereo frames into `out` (interleaved PCM16,
    /// length `n * 2`). Dry sums go straight to the output;
    /// wet sums go through the FX unit and the mono FX
    /// output is added to both channels (`mainbus.c`).
    pub fn render(&mut self, n: usize, fx: &mut FxUnit, out: &mut [i16]) {
        let mut frame = 0usize;
        while frame < n {
            let mut dry_l: f32 = 0.0;
            let mut dry_r: f32 = 0.0;
            let mut wet_l: f32 = 0.0;
            let mut wet_r: f32 = 0.0;
            let mut v = 0usize;
            while v < self.voices.len() {
                if self.voices[v].active {
                    let voice = &mut self.voices[v];
                    if voice.ramp_left > 0 {
                        let left = voice.ramp_left as f32;
                        voice.cvol_l += (voice.tgt_l - voice.cvol_l) / left;
                        voice.cvol_r += (voice.tgt_r - voice.cvol_r) / left;
                        voice.ramp_left -= 1;
                    } else {
                        voice.cvol_l = voice.tgt_l;
                        voice.cvol_r = voice.tgt_r;
                    }
                    let mut sample: f32 = 0.0;
                    let mut ended = false;
                    if voice.samples.is_empty() {
                        ended = true;
                    } else {
                        let mut pos = voice.pos;
                        if voice.loop_end > voice.loop_start && (pos as usize) >= voice.loop_end {
                            if voice.loop_count == 0 {
                                // No loop: play to the end of the samples.
                            } else {
                                if voice.loop_count > 0 {
                                    voice.loop_count -= 1;
                                }
                                pos -= (voice.loop_end - voice.loop_start) as f32;
                                voice.pos = pos;
                            }
                        }
                        let idx = pos as usize;
                        if idx >= voice.samples.len() {
                            ended = true;
                        } else {
                            let s0 = voice.samples[idx] as f32;
                            let frac = pos - idx as f32;
                            let s1 = if idx + 1 < voice.samples.len() {
                                voice.samples[idx + 1] as f32
                            } else if voice.loop_end > voice.loop_start && voice.loop_count != 0 {
                                voice.samples[voice.loop_start] as f32
                            } else {
                                s0
                            };
                            sample = s0 + (s1 - s0) * frac;
                            voice.pos = pos + voice.ratio;
                        }
                    }
                    if ended {
                        voice.active = false;
                        voice.samples = Vec::new();
                    } else {
                        let (dryamt, wetamt) = voice.dry_wet();
                        dry_l += sample * voice.cvol_l * dryamt;
                        dry_r += sample * voice.cvol_r * dryamt;
                        wet_l += sample * voice.cvol_l * wetamt;
                        wet_r += sample * voice.cvol_r * wetamt;
                    }
                }
                v += 1;
            }
            let wet_mono = 0.70710678 * (wet_l + wet_r);
            let fx_out = fx.process(wet_mono);
            let mut left = dry_l + fx_out;
            let mut right = dry_r + fx_out;
            if left > 32767.0 {
                left = 32767.0;
            }
            if left < -32768.0 {
                left = -32768.0;
            }
            if right > 32767.0 {
                right = 32767.0;
            }
            if right < -32768.0 {
                right = -32768.0;
            }
            out[frame * 2] = left as i16;
            out[frame * 2 + 1] = right as i16;
            frame += 1;
        }
    }
}

/// Sequence player (`audio/csplayer.c`, `audio/seqplayer.c`,
/// `audio/event.c`, `include/2.0D/PR/libaudio.h`).
///
/// `ALCSPlayer` state: STOPPED (0), PLAYING (1), STOPPING (2).
/// Config from `music.c` `80261588`: maxVoices 24,
/// maxEvents 0x20, maxChannels 0x10; `alCSPNew` defaults
/// `uspt` 488, `vol` 0x7FFF, `frameTime` 16000 us.
///
/// Event scheduling is in absolute microseconds. The next
/// sequence event fires at `cur_time + uspt * delta_ticks`
/// (`__CSPPostNextSeqEvent`: the delta is converted with
/// `alCSeqTicksToSec`, which is `ticks * tempo / division`
/// = `ticks * uspt`).
///
/// Note-on (only while PLAYING): the instrument's keymaps
/// are binary-searched (`__lookupSoundQuick`: key in
/// [keyMin, keyMax] and velocity in [velocityMin,
/// velocityMax]); the pitch is
/// `(key - keyMap.keyBase) * 100 + keyMap.detune` cents,
/// times the channel pitch bend. The envelope starts at
/// `attackVolume` with `envEndTime = curTime + attackTime`;
/// an ENV event at attackTime moves the volume to
/// `decayVolume` over `decayTime`; a NOTEOFF event at
/// `uspt * duration` releases the voice over `releaseTime`
/// and a NOTE_END event frees it. A tempo change rescales
/// queued NOTEOFF deltas through ticks
/// (`__CSPHandleMetaMsg`). Tremolo/vibrato never run: the
/// game passes NULL oscillator callbacks, so `tremelo`
/// stays at its init value 64 (`__vsVol` divides it out).
///
/// Channel state (`__initChanState` / `__resetPerfChanState`
/// / `__setInstChanState`): every channel starts on the
/// first available instrument (channel 9 on the bank's
/// percussion instrument when the bank has one); reset is
/// fxId NONE, fxmix 0, pan 64, vol 127, priority 5,
/// sustain off, bendRange 200 cents, pitchBend 1.0. A
/// program change takes the instrument's pan / vol /
/// priority / bendRange. CCs handled: 7 volume, 10 pan,
/// 16 priority, 64 sustain (down: NOTEON -> SUSTAIN; up:
/// SUSTAIN -> NOTEON, SUSTREL -> RELEASE), 0x5B FX1.
/// Pitch bend is 14-bit; cents = `bendRange * bendVal /
/// 8192`, applied to all sounding voices on the channel.
///
/// SEQ_END moves the player to STOPPING and posts a STOP
/// event at the end of the queue (it fires once the queued
/// note-offs and envelope events drain); the STOP handler
/// frees all voices and sets STOPPED. `stop()` posts a
/// STOPPING event at delta 0: it flushes SEQ/NOTEOFF/MIDI
/// events and shortens any voice whose note-end is beyond
/// `KILL_TIME` (50 ms) to that time.

pub enum PlayerState {
    Stopped,
    Playing,
    Stopping,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for PlayerState {
    fn clone(&self) -> Self {
        match self {
            Self::Stopped => Self::Stopped,
            Self::Playing => Self::Playing,
            Self::Stopping => Self::Stopping,
        }
    }
}
impl Copy for PlayerState {}
impl core::fmt::Debug for PlayerState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Stopped => f.write_str("Stopped"),
            Self::Playing => f.write_str("Playing"),
            Self::Stopping => f.write_str("Stopping"),
        }
    }
}
impl PartialEq for PlayerState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Stopped, Self::Stopped) => true,
            (Self::Playing, Self::Playing) => true,
            (Self::Stopping, Self::Stopping) => true,
            _ => false,
        }
    }
}
impl Eq for PlayerState {}

pub enum VoicePhase {
    /// Sounding, sustain pedal up.
    NoteOn,
    /// Sounding, sustain pedal down.
    Sustain,
    /// Released, sustain pedal down (waiting for pedal up).
    SustRel,
    /// Releasing (volume ramping to 0).
    Release,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VoicePhase {
    fn clone(&self) -> Self {
        match self {
            Self::NoteOn => Self::NoteOn,
            Self::Sustain => Self::Sustain,
            Self::SustRel => Self::SustRel,
            Self::Release => Self::Release,
        }
    }
}
impl Copy for VoicePhase {}
impl core::fmt::Debug for VoicePhase {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoteOn => f.write_str("NoteOn"),
            Self::Sustain => f.write_str("Sustain"),
            Self::SustRel => f.write_str("SustRel"),
            Self::Release => f.write_str("Release"),
        }
    }
}
impl PartialEq for VoicePhase {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::NoteOn, Self::NoteOn) => true,
            (Self::Sustain, Self::Sustain) => true,
            (Self::SustRel, Self::SustRel) => true,
            (Self::Release, Self::Release) => true,
            _ => false,
        }
    }
}
impl Eq for VoicePhase {}

pub struct ChanState {
    pub instrument: usize,
    pub vol: i32,
    pub pan: i32,
    pub priority: u8,
    pub sustain: bool,
    pub bend_range: i16,
    pub pitch_bend: f32,
    pub fxmix: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ChanState {
    fn clone(&self) -> Self {
        Self {
            instrument: self.instrument.clone(),
            vol: self.vol.clone(),
            pan: self.pan.clone(),
            priority: self.priority.clone(),
            sustain: self.sustain.clone(),
            bend_range: self.bend_range.clone(),
            pitch_bend: self.pitch_bend.clone(),
            fxmix: self.fxmix.clone(),
        }
    }
}
impl Copy for ChanState {}
impl core::fmt::Debug for ChanState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ChanState")
            .field("instrument", &self.instrument)
            .field("vol", &self.vol)
            .field("pan", &self.pan)
            .field("priority", &self.priority)
            .field("sustain", &self.sustain)
            .field("bend_range", &self.bend_range)
            .field("pitch_bend", &self.pitch_bend)
            .field("fxmix", &self.fxmix)
            .finish()
    }
}

impl ChanState {
    pub fn new() -> ChanState {
        ChanState {
            instrument: 0,
            vol: VOL_FULL,
            pan: PAN_CENTER,
            priority: DEFAULT_PRIORITY,
            sustain: false,
            bend_range: DEFAULT_BEND_RANGE,
            pitch_bend: 1.0,
            fxmix: DEFAULT_FXMIX,
        }
    }
}

impl Default for ChanState {
    fn default() -> ChanState {
        ChanState::new()
    }
}

pub struct SeqVoice {
    pub voice_idx: usize,
    pub channel: usize,
    pub key: u8,
    pub velocity: u8,
    pub phase: VoicePhase,
    pub env: Envelope,
    pub env_gain: i32,
    pub env_end_us: i64,
    pub sample_volume: u8,
    pub sample_pan: u8,
    pub base_ratio: f32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqVoice {
    fn clone(&self) -> Self {
        Self {
            voice_idx: self.voice_idx.clone(),
            channel: self.channel.clone(),
            key: self.key.clone(),
            velocity: self.velocity.clone(),
            phase: self.phase.clone(),
            env: self.env.clone(),
            env_gain: self.env_gain.clone(),
            env_end_us: self.env_end_us.clone(),
            sample_volume: self.sample_volume.clone(),
            sample_pan: self.sample_pan.clone(),
            base_ratio: self.base_ratio.clone(),
        }
    }
}
impl core::fmt::Debug for SeqVoice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqVoice")
            .field("voice_idx", &self.voice_idx)
            .field("channel", &self.channel)
            .field("key", &self.key)
            .field("velocity", &self.velocity)
            .field("phase", &self.phase)
            .field("env", &self.env)
            .field("env_gain", &self.env_gain)
            .field("env_end_us", &self.env_end_us)
            .field("sample_volume", &self.sample_volume)
            .field("sample_pan", &self.sample_pan)
            .field("base_ratio", &self.base_ratio)
            .finish()
    }
}

pub enum SeqPlayerEventKind {
    NextSeq,
    Env { slot: usize },
    NoteOff { slot: usize },
    NoteEnd { slot: usize },
    Stop,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqPlayerEventKind {
    fn clone(&self) -> Self {
        match self {
            Self::NextSeq => Self::NextSeq,
            Self::Env { slot } => Self::Env { slot: slot.clone() },
            Self::NoteOff { slot } => Self::NoteOff { slot: slot.clone() },
            Self::NoteEnd { slot } => Self::NoteEnd { slot: slot.clone() },
            Self::Stop => Self::Stop,
        }
    }
}
impl Copy for SeqPlayerEventKind {}
impl core::fmt::Debug for SeqPlayerEventKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NextSeq => f.write_str("NextSeq"),
            Self::Env { slot } => f.debug_struct("Env")
                .field("slot", slot)
                .finish(),
            Self::NoteOff { slot } => f.debug_struct("NoteOff")
                .field("slot", slot)
                .finish(),
            Self::NoteEnd { slot } => f.debug_struct("NoteEnd")
                .field("slot", slot)
                .finish(),
            Self::Stop => f.write_str("Stop"),
        }
    }
}

pub struct SeqPlayerEvent {
    pub time_us: i64,
    pub kind: SeqPlayerEventKind,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqPlayerEvent {
    fn clone(&self) -> Self {
        Self {
            time_us: self.time_us.clone(),
            kind: self.kind.clone(),
        }
    }
}
impl Copy for SeqPlayerEvent {}
impl core::fmt::Debug for SeqPlayerEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqPlayerEvent")
            .field("time_us", &self.time_us)
            .field("kind", &self.kind)
            .finish()
    }
}

/// The saved position of a sequence (`ALCSeqMarker`):
/// valid tracks, last ticks, last delta, and the per-track
/// cursor state. Loop counts are NOT part of the marker —
/// they live in the sequence data itself (mutated in
/// place), exactly as in the C.
pub struct SeqMarker {
    pub cursor: CSeqCursor,
    pub tempo_us_per_quarter: u32,
    pub chan_state: [ChanState; 16],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SeqMarker {
    fn clone(&self) -> Self {
        Self {
            cursor: self.cursor.clone(),
            tempo_us_per_quarter: self.tempo_us_per_quarter.clone(),
            chan_state: self.chan_state.clone(),
        }
    }
}
impl core::fmt::Debug for SeqMarker {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqMarker")
            .field("cursor", &self.cursor)
            .field("tempo_us_per_quarter", &self.tempo_us_per_quarter)
            .field("chan_state", &self.chan_state)
            .finish()
    }
}

pub struct SeqPlayer {
    pub state: PlayerState,
    pub seq: Option<CSeq>,
    pub cursor: Option<CSeqCursor>,
    pub channels: [ChanState; 16],
    pub uspt: i32,
    pub vol: i16,
    pub cur_time_us: i64,
    pub events: Vec<SeqPlayerEvent>,
    pub voices: Vec<Option<SeqVoice>>,
    pub wave_cache: Vec<(u32, Vec<i16>)>,
    pub notes_started: u64,
    pub notes_dropped_no_voice: u64,
    pub notes_dropped_no_sound: u64,
    pub tempo_changes: u64,
    pub events_fired: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for SeqPlayer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SeqPlayer")
            .field("state", &self.state)
            .field("seq", &self.seq)
            .field("cursor", &self.cursor)
            .field("channels", &self.channels)
            .field("uspt", &self.uspt)
            .field("vol", &self.vol)
            .field("cur_time_us", &self.cur_time_us)
            .field("events", &self.events)
            .field("voices", &self.voices)
            .field("wave_cache", &self.wave_cache)
            .field("notes_started", &self.notes_started)
            .field("notes_dropped_no_voice", &self.notes_dropped_no_voice)
            .field("notes_dropped_no_sound", &self.notes_dropped_no_sound)
            .field("tempo_changes", &self.tempo_changes)
            .field("events_fired", &self.events_fired)
            .finish()
    }
}

impl SeqPlayer {
    pub fn new() -> SeqPlayer {
        SeqPlayer {
            state: PlayerState::Stopped,
            seq: None,
            cursor: None,
            channels: [ChanState::new(); 16],
            uspt: DEFAULT_USPT,
            vol: 0x7FFF,
            cur_time_us: 0,
            events: Vec::new(),
            voices: Vec::new(),
            wave_cache: Vec::new(),
            notes_started: 0,
            notes_dropped_no_voice: 0,
            notes_dropped_no_sound: 0,
            tempo_changes: 0,
            events_fired: 0,
        }
    }

    /// Reset the channel state (`__initChanState`): all
    /// channels on the first instrument, channel 9 on the
    /// bank's percussion instrument when it has one.
    pub fn init_channels(&mut self, bank: &Bank) {
        let mut c = 0usize;
        while c < 16 {
            self.channels[c] = ChanState::new();
            c += 1;
        }
        if let Some(perc) = bank.percussion {
            if perc < bank.instruments.len() {
                self.channels[9].instrument = perc;
            }
        }
    }

    /// Load a sequence (`alCSPSetSeq` + `alCSeqNew` state):
    /// fresh cursor, tempo from 500000 us per quarter
    /// (`AL_SEQP_SEQ_EVT`: `__setUsptFromTempo(seqp,
    /// 500000.0)`), reset channels. The player state is
    /// left alone (the C calls this between `alCSPStop`
    /// and `alCSPPlay`).
    pub fn set_seq(&mut self, bank: &Bank, seq: CSeq) {
        self.init_channels(bank);
        self.cursor = Some(CSeqCursor::new(&seq));
        self.seq = Some(seq);
        if let Some(seq) = self.seq.as_ref() {
            self.uspt = (500000.0f32 * seq.qnpt()) as i32;
            if self.uspt <= 0 {
                self.uspt = 1;
            }
        }
        self.events.retain(|e| !matches!(e.kind, SeqPlayerEventKind::NextSeq));
    }

    /// Start playback (`alCSPPlay`): post the first
    /// sequence event at `cur_time + uspt * first_delta`.
    pub fn play(&mut self) {
        if self.seq.is_none() {
            return;
        }
        self.state = PlayerState::Playing;
        if let Some(cursor) = self.cursor.as_mut() {
            if let Some(delta) = cursor.next_delta() {
                let time = self.cur_time_us + self.uspt as i64 * delta as i64;
                self.events.push(SeqPlayerEvent { time_us: time, kind: SeqPlayerEventKind::NextSeq });
            } else {
                self.events.push(SeqPlayerEvent { time_us: self.cur_time_us, kind: SeqPlayerEventKind::NextSeq });
            }
        }
    }

    /// Stop (`alCSPStop`): post a STOPPING event at delta
    /// 0. The handler only acts while PLAYING: it flushes
    /// sequence/note-off events, releases every sounding
    /// voice whose note-end is beyond `KILL_TIME` over
    /// `KILL_TIME` (`__voiceNeedsNoteKill` /
    /// `__seqpReleaseVoice`), and posts a STOP event at
    /// the end of the queue (it fires once the queued
    /// events drain). The STOP handler then frees all
    /// voices and sets STOPPED.
    /// Stop (`alCSPStop`): post a STOPPING event at delta
    /// 0. The handler only acts while PLAYING: it flushes
    /// sequence/note-off events, releases every sounding
    /// voice whose note-end is beyond `KILL_TIME` over
    /// `KILL_TIME` (`__voiceNeedsNoteKill` /
    /// `__seqpReleaseVoice`), and posts a STOP event at
    /// the end of the queue (it fires once the queued
    /// events drain). The STOP handler then frees all
    /// voices and sets STOPPED.
    pub fn stop(&mut self, pool: &mut VoicePool) {
        if self.state != PlayerState::Playing {
            return;
        }
        self.state = PlayerState::Stopping;
        self.events.retain(|e| {
            !matches!(e.kind, SeqPlayerEventKind::NextSeq | SeqPlayerEventKind::NoteOff { .. })
        });
        let kill_at = self.cur_time_us + KILL_TIME_US;
        let mut s = 0usize;
        while s < self.voices.len() {
            let action = match self.voices[s].as_ref() {
                Some(voice) => {
                    if voice.phase == VoicePhase::Release {
                        let mut end_time: Option<i64> = None;
                        let mut i = 0usize;
                        while i < self.events.len() {
                            if let SeqPlayerEventKind::NoteEnd { slot } = self.events[i].kind {
                                if slot == s {
                                    end_time = Some(self.events[i].time_us);
                                }
                            }
                            i += 1;
                        }
                        match end_time {
                            Some(t) if t > kill_at => Some(1),
                            _ => None,
                        }
                    } else {
                        Some(0)
                    }
                }
                None => None,
            };
            match action {
                Some(0) => {
                    self.release_voice_at(pool, s, KILL_TIME_US);
                }
                Some(1) => {
                    // Already releasing, but its end is
                    // beyond KILL_TIME: re-ramp over
                    // KILL_TIME and move the NoteEnd.
                    let (voice_idx, pan) = {
                        let voice = self.voices[s].as_ref().unwrap();
                        (voice.voice_idx, SeqPlayer::vs_pan(self.channels[voice.channel].pan, voice.sample_pan))
                    };
                    if voice_idx < pool.voices.len() {
                        pool.voices[voice_idx].set_volume(0, pan, SeqPlayer::us_to_samples(KILL_TIME_US));
                    }
                    if let Some(voice) = self.voices[s].as_mut() {
                        voice.env_end_us = kill_at;
                    }
                    let mut i = 0usize;
                    while i < self.events.len() {
                        if let SeqPlayerEventKind::NoteEnd { slot } = self.events[i].kind {
                            if slot == s {
                                self.events[i].time_us = kill_at;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            s += 1;
        }
        let stop_at = self.latest_event_time().unwrap_or(self.cur_time_us);
        self.events.push(SeqPlayerEvent { time_us: stop_at, kind: SeqPlayerEventKind::Stop });
    }

    fn latest_event_time(&self) -> Option<i64> {
        let mut latest: Option<i64> = None;
        let mut i = 0usize;
        while i < self.events.len() {
            let t = self.events[i].time_us;
            if latest.is_none() || t > latest.unwrap() {
                latest = Some(t);
            }
            i += 1;
        }
        latest
    }

    /// Set the player volume (`AL_SEQP_VOL_EVT`):
    /// refresh every sounding voice through `__vsVol` /
    /// `__vsDelta`.
    pub fn set_vol(&mut self, vol: i16, pool: &mut VoicePool) {
        self.vol = vol;
        let mut s = 0usize;
        while s < self.voices.len() {
            let update = match self.voices[s].as_ref() {
                Some(voice) => {
                    let chan = self.channels[voice.channel];
                    let v = self.vs_vol(voice.velocity, voice.env_gain, voice.sample_volume, chan.vol);
                    let pan = SeqPlayer::vs_pan(chan.pan, voice.sample_pan);
                    Some((voice.voice_idx, v, pan))
                }
                None => None,
            };
            if let Some((voice_idx, v, pan)) = update {
                let ramp = SeqPlayer::us_to_samples(self.vs_delta(s));
                if voice_idx < pool.voices.len() {
                    pool.voices[voice_idx].set_volume(v, pan, ramp);
                }
            }
            s += 1;
        }
    }

    pub fn tempo_us_per_quarter(&self) -> u32 {
        if let Some(seq) = self.seq.as_ref() {
            (self.uspt as i64 * seq.division as i64) as u32
        } else {
            0
        }
    }

    /// Set the tempo from microseconds per quarter
    /// (`alCSPSetTempo`: `uspt = tempo * qnpt`).
    pub fn set_tempo_us_per_quarter(&mut self, tempo: u32) {
        if let Some(seq) = self.seq.as_ref() {
            let qnpt = seq.qnpt();
            self.uspt = (tempo as f32 * qnpt) as i32;
            if self.uspt <= 0 {
                self.uspt = 1;
            }
        }
    }

    pub fn last_ticks(&self) -> u32 {
        match self.cursor.as_ref() {
            Some(cursor) => cursor.last_ticks,
            None => 0,
        }
    }

    /// Save the current position (`alCSeqGetLoc`).
    pub fn get_marker(&self) -> Option<SeqMarker> {
        let cursor = self.cursor.as_ref()?;
        Some(SeqMarker {
            cursor: cursor.clone(),
            tempo_us_per_quarter: self.tempo_us_per_quarter(),
            chan_state: self.channels,
        })
    }

    /// Restore a saved position (`alCSeqSetLoc`).
    pub fn set_marker(&mut self, marker: &SeqMarker) {
        self.cursor = Some(marker.cursor.clone());
        self.set_tempo_us_per_quarter(marker.tempo_us_per_quarter);
        self.channels = marker.chan_state;
        self.events.retain(|e| !matches!(e.kind, SeqPlayerEventKind::NextSeq));
        if let Some(cursor) = self.cursor.as_mut() {
            if let Some(delta) = cursor.next_delta() {
                let time = self.cur_time_us + self.uspt as i64 * delta as i64;
                self.events.push(SeqPlayerEvent { time_us: time, kind: SeqPlayerEventKind::NextSeq });
            }
        }
    }

    /// Advance the player to `end_us`, processing every
    /// event due by then in time order.
    pub fn advance(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, end_us: i64) {
        loop {
            let mut best: Option<usize> = None;
            let mut best_time: i64 = 0;
            let mut i = 0usize;
            while i < self.events.len() {
                let t = self.events[i].time_us;
                if t <= end_us && (best.is_none() || t < best_time) {
                    best = Some(i);
                    best_time = t;
                }
                i += 1;
            }
            let idx = match best {
                Some(idx) => idx,
                None => break,
            };
            let event = self.events.remove(idx);
            self.cur_time_us = event.time_us;
            self.handle_event(bank, wave, pool, event);
            if self.state == PlayerState::Stopped {
                // The STOP handler freed everything; nothing
                // else can fire.
                if self.events.is_empty() {
                    break;
                }
            }
        }
        self.cur_time_us = end_us;
    }

    fn handle_event(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, event: SeqPlayerEvent) {
        self.events_fired += 1;
        match event.kind {
            SeqPlayerEventKind::NextSeq => self.handle_next_seq(bank, wave, pool),
            SeqPlayerEventKind::Env { slot } => self.handle_env(pool, slot),
            SeqPlayerEventKind::NoteOff { slot } => self.handle_note_off(pool, slot),
            SeqPlayerEventKind::NoteEnd { slot } => self.handle_note_end(pool, slot),
            SeqPlayerEventKind::Stop => self.handle_stop(pool),
        }
    }

    fn handle_next_seq(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool) {
        if self.state != PlayerState::Playing {
            return;
        }
        let seq_event = {
            let seq = match self.seq.as_mut() {
                Some(seq) => seq,
                None => return,
            };
            let cursor = match self.cursor.as_mut() {
                Some(cursor) => cursor,
                None => return,
            };
            cursor.next_event(seq)
        };
        let seq_event = match seq_event {
            Some(event) => event,
            None => {
                // Sequence over (or malformed data): stop
                // like a SEQ_END.
                self.seq_ended(pool);
                return;
            }
        };
        match seq_event {
            SeqEvent::SeqEnd { .. } => {
                self.seq_ended(pool);
            }
            SeqEvent::TrackEnd { .. } | SeqEvent::LoopStart { .. } | SeqEvent::LoopEnd { .. } => {
                self.schedule_next_seq();
            }
            SeqEvent::Tempo { us_per_quarter, .. } => {
                self.handle_tempo(us_per_quarter);
                self.schedule_next_seq();
            }
            SeqEvent::Midi { track, status, byte1, byte2, duration, .. } => {
                self.handle_midi(bank, wave, pool, track as usize, status, byte1, byte2, duration);
                self.schedule_next_seq();
            }
        }
    }

    fn seq_ended(&mut self, pool: &mut VoicePool) {
        // SEQ_END: STOPPING, STOP event at the end of the
        // queue (fires once the queued events drain).
        self.state = PlayerState::Stopping;
        let stop_at = self.latest_event_time().unwrap_or(self.cur_time_us);
        self.events.push(SeqPlayerEvent { time_us: stop_at, kind: SeqPlayerEventKind::Stop });
        let _ = pool;
    }

    fn schedule_next_seq(&mut self) {
        if self.state != PlayerState::Playing {
            return;
        }
        if let Some(cursor) = self.cursor.as_mut() {
            if let Some(delta) = cursor.next_delta() {
                let time = self.cur_time_us + self.uspt as i64 * delta as i64;
                self.events.push(SeqPlayerEvent { time_us: time, kind: SeqPlayerEventKind::NextSeq });
            } else {
                self.events.push(SeqPlayerEvent { time_us: self.cur_time_us, kind: SeqPlayerEventKind::NextSeq });
            }
        }
    }

    fn handle_tempo(&mut self, us_per_quarter: u32) {
        let old_uspt = self.uspt;
        self.set_tempo_us_per_quarter(us_per_quarter);
        let new_uspt = self.uspt;
        if old_uspt != new_uspt && old_uspt > 0 {
            // `__CSPHandleMetaMsg`: rescale every queued
            // NOTEOFF delta through ticks.
            let cur = self.cur_time_us;
            let mut i = 0usize;
            while i < self.events.len() {
                if let SeqPlayerEventKind::NoteOff { .. } = self.events[i].kind {
                    let t = self.events[i].time_us;
                    if t > cur {
                        let ticks = (t - cur) / old_uspt as i64;
                        self.events[i].time_us = cur + ticks * new_uspt as i64;
                    }
                }
                i += 1;
            }
        }
        self.tempo_changes += 1;
    }

    fn handle_midi(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, track: usize, status: u8, byte1: u8, byte2: u8, duration: u32) {
        let channel = (status & 0x0F) as usize;
        let kind = status & 0xF0;
        if channel >= 16 {
            return;
        }
        match kind {
            0x90 => {
                if byte2 == 0 {
                    self.note_off(bank, pool, channel, byte1);
                } else {
                    self.note_on(bank, wave, pool, channel, byte1, byte2, duration);
                }
            }
            0x80 => {
                self.note_off(bank, pool, channel, byte1);
            }
            0xC0 => {
                self.program_change(bank, channel, byte1);
            }
            0xB0 => {
                self.control_change(pool, channel, byte1, byte2);
            }
            0xE0 => {
                self.pitch_bend(pool, channel, byte1, byte2);
            }
            _ => {}
        }
        let _ = track;
    }

    /// `__vsVol` (tremelo is 64 with no oscillator):
    /// `t1 = velocity * envGain`; `t2 = (sampleVolume *
    /// seqp->vol * chanVol) >> 14`; `vol = (t1 * t2) >> 15`.
    pub fn vs_vol(&self, velocity: u8, env_gain: i32, sample_volume: u8, chan_vol: i32) -> i32 {
        let t1: i32 = velocity as i32 * env_gain;
        let t2: i32 = (sample_volume as i32 * self.vol as i32 * chan_vol) >> 14;
        (t1 * t2) >> 15
    }

    /// `__vsPan`: `chanPan - 64 + samplePan`, clamped.
    pub fn vs_pan(chan_pan: i32, sample_pan: u8) -> i32 {
        (chan_pan - PAN_CENTER + sample_pan as i32).clamp(PAN_LEFT, PAN_RIGHT)
    }

    /// `__vsDelta`: `envEndTime - t`, else
    /// `AL_GAIN_CHANGE_TIME` (1000 us).
    fn vs_delta(&self, slot: usize) -> i64 {
        if let Some(Some(voice)) = self.voices.get(slot) {
            let delta = voice.env_end_us - self.cur_time_us;
            if delta > 0 {
                return delta;
            }
        }
        GAIN_CHANGE_TIME_US as i64
    }

    fn us_to_samples(us: i64) -> i32 {
        ((us * OUTPUT_RATE_HZ as i64) / 1_000_000) as i32
    }

    fn lookup_sound<'a>(inst: &'a Instrument, key: u8, velocity: u8) -> Option<&'a Sound> {
        // `__lookupSoundQuick`: binary search over the
        // instrument's keymaps.
        let sounds = &inst.sounds;
        if sounds.is_empty() {
            return None;
        }
        let mut lo = 0usize;
        let mut hi = sounds.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            let map = &sounds[mid].key_map;
            if key < map.key_min {
                hi = mid;
            } else if key > map.key_max {
                lo = mid + 1;
            } else if velocity < map.velocity_min {
                hi = mid;
            } else if velocity > map.velocity_max {
                lo = mid + 1;
            } else {
                return Some(&sounds[mid]);
            }
        }
        None
    }

    fn decode_wave(&mut self, wave: &[u8], table: &WaveTable) -> Result<Vec<i16>, &'static str> {
        if table.wave_type == WAVE_RAW16 {
            let base = table.base as usize;
            let len = table.len as usize;
            if base + len > wave.len() {
                return Err("RAW16 wave data outside blob");
            }
            let mut out: Vec<i16> = Vec::new();
            let mut i = 0usize;
            while i + 1 < len {
                out.push(i16::from_be_bytes([wave[base + i], wave[base + i + 1]]));
                i += 2;
            }
            return Ok(out);
        }
        let mut i = 0usize;
        while i < self.wave_cache.len() {
            if self.wave_cache[i].0 == table.base {
                return Ok(self.wave_cache[i].1.clone());
            }
            i += 1;
        }
        let decoded = decode_adpcm(wave, table)?;
        if self.wave_cache.len() < 64 {
            self.wave_cache.push((table.base, decoded.clone()));
        }
        Ok(decoded)
    }

    fn note_on(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, channel: usize, key: u8, velocity: u8, duration: u32) {
        if self.state != PlayerState::Playing {
            return;
        }
        let chan = self.channels[channel];
        let inst = match bank.instruments.get(chan.instrument) {
            Some(inst) => inst,
            None => {
                self.notes_dropped_no_sound += 1;
                return;
            }
        };
        let sound = match SeqPlayer::lookup_sound(inst, key, velocity) {
            Some(sound) => sound.clone(),
            None => {
                self.notes_dropped_no_sound += 1;
                return;
            }
        };
        let cents = (key as i32 - sound.key_map.key_base as i32) * 100 + sound.key_map.detune as i32;
        let base_ratio = cents_to_ratio(cents);
        let ratio = base_ratio * chan.pitch_bend;
        let env = sound.envelope;
        let env_gain = env.attack_volume as i32;
        let vol = self.vs_vol(velocity, env_gain, sound.sample_volume, chan.vol);
        let pan = SeqPlayer::vs_pan(chan.pan, sound.sample_pan);
        let (loop_start, loop_end, loop_count) = match sound.wavetable.loop_info.as_ref() {
            Some(loop_info) => (loop_info.start as usize, loop_info.end as usize, loop_info.count),
            None => (0usize, 0usize, 0i32),
        };
        let samples = match self.decode_wave(wave, &sound.wavetable) {
            Ok(samples) => samples,
            Err(_) => {
                self.notes_dropped_no_sound += 1;
                return;
            }
        };
        let attack_samples = SeqPlayer::us_to_samples(env.attack_time as i64);
        // Allocate a player slot: free first, else steal the
        // lowest-priority sounding voice (`__mapVoice`).
        let mut slot: Option<usize> = None;
        let mut i = 0usize;
        while i < self.voices.len() {
            if self.voices[i].is_none() {
                slot = Some(i);
                break;
            }
            i += 1;
        }
        if slot.is_none() && self.voices.len() < MAX_MUSIC_VOICES {
            self.voices.push(None);
            slot = Some(self.voices.len() - 1);
        }
        if slot.is_none() {
            let mut best: Option<usize> = None;
            let mut best_priority: u8 = 255;
            let mut i = 0usize;
            while i < self.voices.len() {
                if let Some(voice) = self.voices[i].as_ref() {
                    let p = self.channels[voice.channel].priority;
                    if p < chan.priority && p < best_priority {
                        best_priority = p;
                        best = Some(i);
                    }
                }
                i += 1;
            }
            slot = best;
        }
        let slot = match slot {
            Some(slot) => slot,
            None => {
                self.notes_dropped_no_voice += 1;
                return;
            }
        };
        // Free the stolen slot's voice and pending events.
        if let Some(old) = self.voices[slot].take() {
            if old.voice_idx < pool.voices.len() {
                pool.voices[old.voice_idx].stop();
            }
            self.events.retain(|e| !matches!(e.kind, SeqPlayerEventKind::Env { slot: s } | SeqPlayerEventKind::NoteOff { slot: s } | SeqPlayerEventKind::NoteEnd { slot: s } if s == slot));
        }
        let voice_idx = match pool.alloc(chan.priority) {
            Some(idx) => idx,
            None => {
                self.notes_dropped_no_voice += 1;
                return;
            }
        };
        let env_end_us = self.cur_time_us + env.attack_time as i64;
        pool.voices[voice_idx].start(samples, ratio, loop_start, loop_end, loop_count, vol, pan, chan.fxmix, chan.priority, attack_samples);
        self.voices[slot] = Some(SeqVoice {
            voice_idx,
            channel,
            key,
            velocity,
            phase: VoicePhase::NoteOn,
            env,
            env_gain,
            env_end_us,
            sample_volume: sound.sample_volume,
            sample_pan: sound.sample_pan,
            base_ratio,
        });
        self.events.push(SeqPlayerEvent { time_us: env_end_us, kind: SeqPlayerEventKind::Env { slot } });
        if duration != 0 {
            let off_at = self.cur_time_us + self.uspt as i64 * duration as i64;
            self.events.push(SeqPlayerEvent { time_us: off_at, kind: SeqPlayerEventKind::NoteOff { slot } });
        }
        self.notes_started += 1;
    }

    fn note_off(&mut self, _bank: &Bank, pool: &mut VoicePool, channel: usize, key: u8) {
        let mut s = 0usize;
        while s < self.voices.len() {
            let matches = match self.voices[s].as_ref() {
                Some(voice) => voice.channel == channel && voice.key == key,
                None => false,
            };
            if matches {
                self.release_voice(pool, s);
            }
            s += 1;
        }
    }

    /// Release a voice (`__seqpReleaseVoice`): SUSTAIN ->
    /// SUSTREL (waits for the pedal), otherwise the volume
    /// ramps to 0 over `releaseTime` and a NOTE_END event
    /// frees the voice.
    fn release_voice(&mut self, pool: &mut VoicePool, slot: usize) {
        let (phase, release_time) = match self.voices[slot].as_ref() {
            Some(voice) => (voice.phase, voice.env.release_time as i64),
            None => return,
        };
        if phase == VoicePhase::Sustain {
            if let Some(voice) = self.voices[slot].as_mut() {
                voice.phase = VoicePhase::SustRel;
            }
            return;
        }
        if phase == VoicePhase::Release {
            return;
        }
        self.release_voice_at(pool, slot, release_time);
    }

    /// Release a voice over `release_us` microseconds,
    /// posting the NOTE_END at the end of the ramp. Used
    /// by `release_voice` (envelope release time) and by
    /// `stop()` (`KILL_TIME`).
    fn release_voice_at(&mut self, pool: &mut VoicePool, slot: usize, release_us: i64) {
        let (voice_idx, pan) = match self.voices[slot].as_ref() {
            Some(voice) => (voice.voice_idx, SeqPlayer::vs_pan(self.channels[voice.channel].pan, voice.sample_pan)),
            None => return,
        };
        // Cancel the pending envelope event; the release
        // takes over the volume ramp.
        self.events.retain(|e| !matches!(e.kind, SeqPlayerEventKind::Env { slot: s } if s == slot));
        let release_samples = SeqPlayer::us_to_samples(release_us);
        if voice_idx < pool.voices.len() {
            pool.voices[voice_idx].set_volume(0, pan, release_samples);
        }
        if let Some(voice) = self.voices[slot].as_mut() {
            voice.phase = VoicePhase::Release;
            voice.env_gain = 0;
            voice.env_end_us = self.cur_time_us + release_us;
        }
        let end_at = self.cur_time_us + release_us;
        self.events.push(SeqPlayerEvent { time_us: end_at, kind: SeqPlayerEventKind::NoteEnd { slot } });
    }

    fn handle_env(&mut self, pool: &mut VoicePool, slot: usize) {
        // Attack finished: volume -> decayVolume over
        // decayTime.
        let (voice_idx, env, pan, chan_vol, velocity, sample_volume) = match self.voices[slot].as_ref() {
            Some(voice) => {
                let chan = self.channels[voice.channel];
                (voice.voice_idx, voice.env, SeqPlayer::vs_pan(chan.pan, voice.sample_pan), chan.vol, voice.velocity, voice.sample_volume)
            }
            None => return,
        };
        let vol = self.vs_vol(velocity, env.decay_volume as i32, sample_volume, chan_vol);
        let decay_samples = SeqPlayer::us_to_samples(env.decay_time as i64);
        if voice_idx < pool.voices.len() {
            pool.voices[voice_idx].set_volume(vol, pan, decay_samples);
        }
        if let Some(voice) = self.voices[slot].as_mut() {
            voice.env_gain = env.decay_volume as i32;
            voice.env_end_us = self.cur_time_us + env.decay_time as i64;
        }
    }

    fn handle_note_off(&mut self, pool: &mut VoicePool, slot: usize) {
        self.release_voice(pool, slot);
    }

    fn handle_note_end(&mut self, pool: &mut VoicePool, slot: usize) {
        if let Some(voice) = self.voices[slot].take() {
            if voice.voice_idx < pool.voices.len() {
                pool.voices[voice.voice_idx].stop();
            }
        }
    }

    fn handle_stop(&mut self, pool: &mut VoicePool) {
        // STOP (`AL_SEQP_STOP_EVT`): only acts while
        // STOPPING — a stale STOP from an earlier stop is
        // a no-op once a new tune is playing. Free all
        // voices, STOPPED.
        if self.state != PlayerState::Stopping {
            return;
        }
        let mut s = 0usize;
        while s < self.voices.len() {
            if let Some(voice) = self.voices[s].take() {
                if voice.voice_idx < pool.voices.len() {
                    pool.voices[voice.voice_idx].stop();
                }
            }
            s += 1;
        }
        self.events.clear();
        self.state = PlayerState::Stopped;
        let _ = pool;
    }

    fn program_change(&mut self, bank: &Bank, channel: usize, program: u8) {
        // `__setInstChanState`: the instrument's pan / vol /
        // priority / bendRange become the channel's.
        if (program as usize) < bank.instruments.len() {
            let inst = &bank.instruments[program as usize];
            let chan = &mut self.channels[channel];
            chan.instrument = program as usize;
            chan.pan = inst.pan as i32;
            chan.vol = inst.volume as i32;
            chan.priority = inst.priority;
            chan.bend_range = inst.bend_range;
        }
    }

    fn control_change(&mut self, pool: &mut VoicePool, channel: usize, controller: u8, value: u8) {
        match controller {
            7 => {
                self.channels[channel].vol = value as i32;
                self.refresh_channel_voices(pool, channel);
            }
            10 => {
                self.channels[channel].pan = value as i32;
                self.refresh_channel_voices(pool, channel);
            }
            16 => {
                self.channels[channel].priority = value;
            }
            64 => {
                if value as i32 >= SUSTAIN_THRESHOLD {
                    self.channels[channel].sustain = true;
                    let mut s = 0usize;
                    while s < self.voices.len() {
                        if let Some(voice) = self.voices[s].as_mut() {
                            if voice.channel == channel && voice.phase == VoicePhase::NoteOn {
                                voice.phase = VoicePhase::Sustain;
                            }
                        }
                        s += 1;
                    }
                } else {
                    self.channels[channel].sustain = false;
                    let mut s = 0usize;
                    while s < self.voices.len() {
                        let release = match self.voices[s].as_ref() {
                            Some(voice) => voice.channel == channel && (voice.phase == VoicePhase::Sustain || voice.phase == VoicePhase::SustRel),
                            None => false,
                        };
                        if release {
                            self.release_voice(pool, s);
                        }
                        s += 1;
                    }
                }
            }
            0x5B => {
                self.channels[channel].fxmix = value as i32;
                let mut s = 0usize;
                while s < self.voices.len() {
                    if let Some(voice) = self.voices[s].as_ref() {
                        if voice.channel == channel && voice.voice_idx < pool.voices.len() {
                            pool.voices[voice.voice_idx].set_fxmix(value as i32);
                        }
                    }
                    s += 1;
                }
            }
            _ => {}
        }
    }

    /// Recompute the volume/pan of every sounding voice on
    /// a channel after a CC7/CC10 change (`__vsVol` /
    /// `__vsPan`, ramped over `__vsDelta`).
    fn refresh_channel_voices(&mut self, pool: &mut VoicePool, channel: usize) {
        let mut s = 0usize;
        while s < self.voices.len() {
            let update = match self.voices[s].as_ref() {
                Some(voice) => {
                    if voice.channel == channel {
                        let chan = self.channels[channel];
                        let vol = self.vs_vol(voice.velocity, voice.env_gain, voice.sample_volume, chan.vol);
                        let pan = SeqPlayer::vs_pan(chan.pan, voice.sample_pan);
                        Some((voice.voice_idx, vol, pan))
                    } else {
                        None
                    }
                }
                None => None,
            };
            if let Some((voice_idx, vol, pan)) = update {
                let ramp = SeqPlayer::us_to_samples(self.vs_delta(s));
                if voice_idx < pool.voices.len() {
                    pool.voices[voice_idx].set_volume(vol, pan, ramp);
                }
            }
            s += 1;
        }
    }

    fn pitch_bend(&mut self, pool: &mut VoicePool, channel: usize, byte1: u8, byte2: u8) {
        let bend_val = ((byte2 as i32) << 7) + byte1 as i32 - 8192;
        let cents = self.channels[channel].bend_range as i32 * bend_val / 8192;
        let ratio = cents_to_ratio(cents);
        self.channels[channel].pitch_bend = ratio;
        let mut s = 0usize;
        while s < self.voices.len() {
            let update = match self.voices[s].as_ref() {
                Some(voice) => {
                    if voice.channel == channel {
                        Some((voice.voice_idx, voice.base_ratio * ratio))
                    } else {
                        None
                    }
                }
                None => None,
            };
            if let Some((voice_idx, new_ratio)) = update {
                if voice_idx < pool.voices.len() {
                    pool.voices[voice_idx].set_ratio(new_ratio);
                }
            }
            s += 1;
        }
    }
}

/// SFX player (`1A630.c`, `snd.h`).
///
/// `sndPlaySfx(bank1, sndId, pendingState)`: guards
/// (`sndId == 0`; `sndId == 0xC` on frame 0; `sndId ==
/// 0x14/0x15` on SHUTTLE_ISLAND / END_SEQUENCE); the sound
/// is `instArray[0]->soundArray[sndId - 1]` (1-based).
/// `sndSetupSound`: priority 0x40 (+1 if decayTime == -1,
/// and then `unk3e |= 2`); `pitch_28 =
/// cents2ratio(keyBase*100 + detune - 6000)` — or without
/// the detune when `(keyMax & 0xF0) & 0x20`; `unk3e =
/// keyMax & 0xF0`; vol 0x7FFF, pan centre, fxmix 0,
/// `pitch_2c = 1.0`, retry counter `unk38 = 2`.
///
/// Chain: each link's PLAY is posted at its own
/// `deltaLoop + 1` (`velocityMax * 33333 us + 1`), except
/// a link with `unk3e & 0x10`, whose PLAY is posted at the
/// accumulated `deltaTotal + 1` and which schedules a
/// PLAY_SFX event at `deltaLoop + 1` that re-plays the
/// same id (with post-events copying vol/pan/fxmix/pitch
/// onto the new state) — a self-perpetuating loop until
/// `sndDeactivate` clears 0x10. The next link id is
/// `keyMap.velocityMin + (keyMap.keyMin & 0xC0) * 4`; the
/// last link gets `unk3e |= 0x1`.
///
/// PLAY (only from the fresh/retrying states): if 8
/// sounds are already allocated, allocation may still
/// proceed when `unk3e & 0x50`; on allocation failure it
/// retries after 33333 us while `unk3e & 0x52` or the
/// retry counter lasts, else it steals the most recently
/// allocated voice with `unk3e & 4`, not `unk3e & 0x52`
/// and not already stopping (ending it over 1 ms), else
/// disposes the sound. On start: `unk3e |= 4`,
/// `delta = attackTime / pitch_2c / pitch_28`, volume
/// `slotVol[keyMin & 0x3F] * ((attackVolume * vol *
/// sampleVolume) / 16129) / 32767` (integer math, minus 1
/// if positive, else 0), ramped from 0 over `delta`;
/// pan = clamp(state.pan - 64 + samplePan); pitch =
/// `pitch_2c * pitch_28`; fxmix =
/// clamp((fxMix + (keyMax & 0xF)) * 8, 0, 127); DECAY
/// posted at the attack delta.
///
/// DECAY (unless `unk3e & 2`, i.e. decayTime == -1): the
/// volume is recomputed with `decayVolume` over
/// `decayTime / pitch` and a STOP is posted at that
/// delta; when `unk3e & 0x20` a pitch event is created
/// (`cents2ratio(detune) * pitch_2c`, re-posted every
/// 33333 us while playing). STOP / DEACTIVATE (and
/// UNKNOWN_12, only when `unk3e & 2`): the DECAY event
/// is removed, the volume ramps to 0 over
/// `releaseTime / pitch`, and an END event frees the
/// sound (or it is disposed at once when the release
/// delta is 0). VOL events recompute the volume with the
/// decay formula over 1 ms; PAN/FX events update pan /
/// fxmix; RELEASE events set the decay-formula volume
/// over the release delta.
///
/// `sndDeactivateAllSfxByFlag(flag)` deactivates every
/// sound with `(unk3e & flag) == flag`; `80260A30(slot)`
/// deactivates every sound with `(keyMin & 0x3F) ==
/// slot`; `sndSetSfxSlotVolume(slot, vol)` sets the slot
/// volume and posts VOL events to matching playing
/// sounds. Slot volumes default to 0x7FFF.

pub enum SfxPlayingState {
    Stopped,
    Playing,
    Stopping,
    Retrying,
    Fresh,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SfxPlayingState {
    fn clone(&self) -> Self {
        match self {
            Self::Stopped => Self::Stopped,
            Self::Playing => Self::Playing,
            Self::Stopping => Self::Stopping,
            Self::Retrying => Self::Retrying,
            Self::Fresh => Self::Fresh,
        }
    }
}
impl Copy for SfxPlayingState {}
impl core::fmt::Debug for SfxPlayingState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Stopped => f.write_str("Stopped"),
            Self::Playing => f.write_str("Playing"),
            Self::Stopping => f.write_str("Stopping"),
            Self::Retrying => f.write_str("Retrying"),
            Self::Fresh => f.write_str("Fresh"),
        }
    }
}
impl PartialEq for SfxPlayingState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Stopped, Self::Stopped) => true,
            (Self::Playing, Self::Playing) => true,
            (Self::Stopping, Self::Stopping) => true,
            (Self::Retrying, Self::Retrying) => true,
            (Self::Fresh, Self::Fresh) => true,
            _ => false,
        }
    }
}
impl Eq for SfxPlayingState {}

pub struct SfxState {
    pub active: bool,
    pub snd_id: u16,
    pub playing_state: SfxPlayingState,
    pub priority: u8,
    pub unk3e: u8,
    pub retry: u8,
    pub pitch_2c: f32,
    pub pitch_28: f32,
    pub vol: i32,
    pub pan: i32,
    pub fxmix: i32,
    pub voice_idx: Option<usize>,
    pub sound: Sound,
    /// The caller's persistent state this sound belongs to
    /// (`sndPlaySfx` `pendingState`): the engine-loop sound
    /// passes its own state here so `sndDeactivate` can
    /// find it again. The port tracks it as an index into
    /// the caller's table (0 = none).
    pub pending: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SfxState {
    fn clone(&self) -> Self {
        Self {
            active: self.active.clone(),
            snd_id: self.snd_id.clone(),
            playing_state: self.playing_state.clone(),
            priority: self.priority.clone(),
            unk3e: self.unk3e.clone(),
            retry: self.retry.clone(),
            pitch_2c: self.pitch_2c.clone(),
            pitch_28: self.pitch_28.clone(),
            vol: self.vol.clone(),
            pan: self.pan.clone(),
            fxmix: self.fxmix.clone(),
            voice_idx: self.voice_idx.clone(),
            sound: self.sound.clone(),
            pending: self.pending.clone(),
        }
    }
}
impl core::fmt::Debug for SfxState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SfxState")
            .field("active", &self.active)
            .field("snd_id", &self.snd_id)
            .field("playing_state", &self.playing_state)
            .field("priority", &self.priority)
            .field("unk3e", &self.unk3e)
            .field("retry", &self.retry)
            .field("pitch_2c", &self.pitch_2c)
            .field("pitch_28", &self.pitch_28)
            .field("vol", &self.vol)
            .field("pan", &self.pan)
            .field("fxmix", &self.fxmix)
            .field("voice_idx", &self.voice_idx)
            .field("sound", &self.sound)
            .field("pending", &self.pending)
            .finish()
    }
}

pub enum SfxEventKind {
    Play { state: usize },
    Decay { state: usize },
    Stop { state: usize },
    Deactivate { state: usize },
    End { state: usize },
    PlaySfx { state: usize, snd_id: u16 },
    Pitch { state: usize, pitch: f32 },
    Pan { state: usize, pan: i32 },
    Fx { state: usize, fxmix: i32 },
    Vol { state: usize, vol: i32 },
    Release { state: usize },
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SfxEventKind {
    fn clone(&self) -> Self {
        match self {
            Self::Play { state } => Self::Play { state: state.clone() },
            Self::Decay { state } => Self::Decay { state: state.clone() },
            Self::Stop { state } => Self::Stop { state: state.clone() },
            Self::Deactivate { state } => Self::Deactivate { state: state.clone() },
            Self::End { state } => Self::End { state: state.clone() },
            Self::PlaySfx { state, snd_id } => Self::PlaySfx { state: state.clone(), snd_id: snd_id.clone() },
            Self::Pitch { state, pitch } => Self::Pitch { state: state.clone(), pitch: pitch.clone() },
            Self::Pan { state, pan } => Self::Pan { state: state.clone(), pan: pan.clone() },
            Self::Fx { state, fxmix } => Self::Fx { state: state.clone(), fxmix: fxmix.clone() },
            Self::Vol { state, vol } => Self::Vol { state: state.clone(), vol: vol.clone() },
            Self::Release { state } => Self::Release { state: state.clone() },
        }
    }
}
impl Copy for SfxEventKind {}
impl core::fmt::Debug for SfxEventKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Play { state } => f.debug_struct("Play")
                .field("state", state)
                .finish(),
            Self::Decay { state } => f.debug_struct("Decay")
                .field("state", state)
                .finish(),
            Self::Stop { state } => f.debug_struct("Stop")
                .field("state", state)
                .finish(),
            Self::Deactivate { state } => f.debug_struct("Deactivate")
                .field("state", state)
                .finish(),
            Self::End { state } => f.debug_struct("End")
                .field("state", state)
                .finish(),
            Self::PlaySfx { state, snd_id } => f.debug_struct("PlaySfx")
                .field("state", state)
                .field("snd_id", snd_id)
                .finish(),
            Self::Pitch { state, pitch } => f.debug_struct("Pitch")
                .field("state", state)
                .field("pitch", pitch)
                .finish(),
            Self::Pan { state, pan } => f.debug_struct("Pan")
                .field("state", state)
                .field("pan", pan)
                .finish(),
            Self::Fx { state, fxmix } => f.debug_struct("Fx")
                .field("state", state)
                .field("fxmix", fxmix)
                .finish(),
            Self::Vol { state, vol } => f.debug_struct("Vol")
                .field("state", state)
                .field("vol", vol)
                .finish(),
            Self::Release { state } => f.debug_struct("Release")
                .field("state", state)
                .finish(),
        }
    }
}

pub struct SfxEvent {
    pub time_us: i64,
    pub kind: SfxEventKind,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SfxEvent {
    fn clone(&self) -> Self {
        Self {
            time_us: self.time_us.clone(),
            kind: self.kind.clone(),
        }
    }
}
impl Copy for SfxEvent {}
impl core::fmt::Debug for SfxEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SfxEvent")
            .field("time_us", &self.time_us)
            .field("kind", &self.kind)
            .finish()
    }
}

pub struct SfxPlayer {
    pub states: Vec<SfxState>,
    pub slot_vol: [i32; SFX_SLOT_COUNT],
    pub events: Vec<SfxEvent>,
    pub cur_time_us: i64,
    pub wave_cache: Vec<(u32, Vec<i16>)>,
    pub allocated_voices: usize,
    /// Current game frame / level, for the `sndPlaySfx`
    /// guards when a looping sound replays itself. Kept
    /// current by `play_sfx` and by the engine each tick.
    pub frame: u64,
    pub level: u8,
    pub played: u64,
    pub dropped: u64,
    pub retried: u64,
    pub stolen: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for SfxPlayer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SfxPlayer")
            .field("states", &self.states)
            .field("slot_vol", &self.slot_vol)
            .field("events", &self.events)
            .field("cur_time_us", &self.cur_time_us)
            .field("wave_cache", &self.wave_cache)
            .field("allocated_voices", &self.allocated_voices)
            .field("frame", &self.frame)
            .field("level", &self.level)
            .field("played", &self.played)
            .field("dropped", &self.dropped)
            .field("retried", &self.retried)
            .field("stolen", &self.stolen)
            .finish()
    }
}

impl SfxPlayer {
    pub fn new() -> SfxPlayer {
        SfxPlayer {
            states: Vec::new(),
            slot_vol: [0x7FFF; SFX_SLOT_COUNT],
            events: Vec::new(),
            cur_time_us: 0,
            wave_cache: Vec::new(),
            allocated_voices: 0,
            frame: 0,
            level: 0,
            played: 0,
            dropped: 0,
            retried: 0,
            stolen: 0,
        }
    }

    /// SFX volume (`1A630.c` PLAY/DECAY/VOL formula):
    /// `slotVol[slot] * ((envVolume * vol * sampleVolume) /
    /// 16129) / 32767`, minus 1 if positive, else 0.
    pub fn sfx_vol(&self, slot: usize, env_volume: u8, vol: i32, sample_volume: u8) -> i32 {
        let slot_vol = self.slot_vol[slot % SFX_SLOT_COUNT];
        let inner = (env_volume as i32 * vol * sample_volume as i32) / 16129;
        let value = (slot_vol * inner) / 32767;
        if value <= 0 {
            0
        } else {
            value - 1
        }
    }

    fn setup_sound(&mut self, bank: &Bank, snd_id: u16) -> Option<(usize, Sound)> {
        let inst = bank.instruments.first()?;
        if snd_id == 0 || (snd_id as usize) > inst.sounds.len() {
            return None;
        }
        let sound = inst.sounds[(snd_id - 1) as usize].clone();
        let slot = self.alloc_state()?;
        let key_map = &sound.key_map;
        let decay_flag = sound.envelope.decay_time == -1;
        let mut unk3e = key_map.key_max & 0xF0;
        let pitch_28 = if unk3e & 0x20 != 0 {
            cents_to_ratio(key_map.key_base as i32 * 100 + SFX_SETUP_PITCH_SHIFT_CENTS)
        } else {
            cents_to_ratio(key_map.key_base as i32 * 100 + key_map.detune as i32 + SFX_SETUP_PITCH_SHIFT_CENTS)
        };
        if decay_flag {
            unk3e |= 2;
        }
        let priority: u8 = if decay_flag { 0x41 } else { 0x40 };
        self.states[slot] = SfxState {
            active: true,
            snd_id,
            playing_state: SfxPlayingState::Fresh,
            priority,
            unk3e,
            retry: 2,
            pitch_2c: 1.0,
            pitch_28,
            vol: 0x7FFF,
            pan: PAN_CENTER,
            fxmix: DEFAULT_FXMIX,
            voice_idx: None,
            sound: sound.clone(),
            pending: 0,
        };
        Some((slot, sound))
    }

    fn alloc_state(&mut self) -> Option<usize> {
        let mut i = 0usize;
        while i < self.states.len() {
            if !self.states[i].active {
                return Some(i);
            }
            i += 1;
        }
        if self.states.len() < SFX_STATE_COUNT {
            self.states.push(SfxState {
                active: false,
                snd_id: 0,
                playing_state: SfxPlayingState::Stopped,
                priority: 0,
                unk3e: 0,
                retry: 0,
                pitch_2c: 1.0,
                pitch_28: 1.0,
                vol: 0,
                pan: PAN_CENTER,
                fxmix: 0,
                voice_idx: None,
                sound: Sound {
                    envelope: Envelope::new(),
                    key_map: KeyMap::new(),
                    wavetable: WaveTable { base: 0, len: 0, wave_type: WAVE_ADPCM, flags: 0, loop_info: None, book: None },
                    sample_pan: 0,
                    sample_volume: 0,
                    flags: 0,
                },
                pending: 0,
            });
            return Some(self.states.len() - 1);
        }
        None
    }

    /// `sndPlaySfx(bank1, sndId, pendingState)`. Returns
    /// the last chained state index, or `None` when the
    /// guards refuse the sound. `frame` and `level` feed
    /// the guards (`sndId == 0xC` on frame 0;
    /// `0x14/0x15` on SHUTTLE_ISLAND / END_SEQUENCE).
    /// `pending` is the caller's persistent-state index
    /// (0 = none); the returned state links to it.
    pub fn play_sfx(&mut self, bank: &Bank, snd_id: u16, frame: u64, level: u8, pending: usize) -> Option<usize> {
        self.frame = frame;
        self.level = level;
        if snd_id == 0
            || (frame == 0 && snd_id == 0xC)
            || ((snd_id == 0x14 || snd_id == 0x15)
                && (level == LEVEL_SHUTTLE_ISLAND || level == LEVEL_END_SEQUENCE))
        {
            return None;
        }
        let mut id = snd_id;
        let mut delta_total: i64 = 0;
        let mut event_snd_id: u16 = 0;
        let mut play_sfx_delta: i64 = 0;
        let mut next_state: Option<usize> = None;
        loop {
            let (slot, sound) = match self.setup_sound(bank, id) {
                Some(pair) => pair,
                None => break,
            };
            let delta_loop = sound.key_map.velocity_max as i64 * SFX_DELTA_US;
            let loop_flag = self.states[slot].unk3e & 0x10 != 0;
            if loop_flag {
                self.states[slot].unk3e &= !0x10;
                self.events.push(SfxEvent {
                    time_us: self.cur_time_us + delta_total + 1,
                    kind: SfxEventKind::Play { state: slot },
                });
                play_sfx_delta = delta_loop + 1;
                event_snd_id = id;
            } else {
                self.events.push(SfxEvent {
                    time_us: self.cur_time_us + delta_loop + 1,
                    kind: SfxEventKind::Play { state: slot },
                });
            }
            next_state = Some(slot);
            delta_total += delta_loop;
            let key_map = sound.key_map;
            id = (key_map.velocity_min as u16 + ((key_map.key_min & 0xC0) as u16) * 4) as u16;
            if id == 0 {
                break;
            }
        }
        if let Some(slot) = next_state {
            self.states[slot].unk3e |= 0x1;
            self.states[slot].pending = pending;
            if event_snd_id != 0 {
                self.states[slot].unk3e |= 0x10;
                self.events.push(SfxEvent {
                    time_us: self.cur_time_us + play_sfx_delta,
                    kind: SfxEventKind::PlaySfx { state: slot, snd_id: event_snd_id },
                });
            }
        }
        next_state
    }

    /// `802619D0(effectId)`: the effect map (`802E8E7C`)
    /// translates an effect id to a sound id (0 = none).
    pub fn play_effect(&mut self, bank: &Bank, effect_id: usize, frame: u64, level: u8) -> Option<usize> {
        if effect_id >= SFX_EFFECT_MAP.len() {
            return None;
        }
        let snd_id = SFX_EFFECT_MAP[effect_id];
        if snd_id == 0 {
            return None;
        }
        self.play_sfx(bank, snd_id, frame, level, 0)
    }

    /// `sndDeactivate(state)`: clear the loop flag and post
    /// a DEACTIVATE at delta 0.
    pub fn deactivate(&mut self, state: usize) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        self.states[state].unk3e &= !0x10;
        self.events.push(SfxEvent { time_us: self.cur_time_us, kind: SfxEventKind::Deactivate { state } });
    }

    /// `sndDeactivateAllSfxByFlag(flag)`.
    pub fn deactivate_all_by_flag(&mut self, flag: u8) {
        let mut i = 0usize;
        while i < self.states.len() {
            if self.states[i].active && (self.states[i].unk3e & flag) == flag {
                self.deactivate(i);
            }
            i += 1;
        }
    }

    /// `80260A30(slot)`: deactivate every sound whose
    /// `keyMin & 0x3F` is the slot.
    pub fn deactivate_all_by_slot(&mut self, slot: u8) {
        let mut i = 0usize;
        while i < self.states.len() {
            if self.states[i].active && (self.states[i].sound.key_map.key_min & 0x3F) == slot {
                self.deactivate(i);
            }
            i += 1;
        }
    }

    /// `sndSetSfxSlotVolume(slot, vol)`: set the slot
    /// volume and post VOL events to matching playing
    /// sounds.
    pub fn set_slot_volume(&mut self, slot: usize, vol: i32) {
        if slot >= SFX_SLOT_COUNT {
            return;
        }
        self.slot_vol[slot] = vol;
        let mut i = 0usize;
        while i < self.states.len() {
            if self.states[i].active
                && self.states[i].playing_state == SfxPlayingState::Playing
                && (self.states[i].sound.key_map.key_min & 0x3F) as usize == slot
            {
                self.events.push(SfxEvent {
                    time_us: self.cur_time_us,
                    kind: SfxEventKind::Vol { state: i, vol },
                });
            }
            i += 1;
        }
    }

    /// Advance the SFX player to `end_us`, processing
    /// every event due by then in time order.
    pub fn advance(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, end_us: i64) {
        loop {
            let mut best: Option<usize> = None;
            let mut best_time: i64 = 0;
            let mut i = 0usize;
            while i < self.events.len() {
                let t = self.events[i].time_us;
                if t <= end_us && (best.is_none() || t < best_time) {
                    best = Some(i);
                    best_time = t;
                }
                i += 1;
            }
            let idx = match best {
                Some(idx) => idx,
                None => break,
            };
            let event = self.events.remove(idx);
            self.cur_time_us = event.time_us;
            self.handle_event(bank, wave, pool, event);
        }
        self.cur_time_us = end_us;
    }

    fn handle_event(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, event: SfxEvent) {
        match event.kind {
            SfxEventKind::Play { state } => self.handle_play(bank, wave, pool, state),
            SfxEventKind::Decay { state } => self.handle_decay(pool, state),
            SfxEventKind::Stop { state } | SfxEventKind::Deactivate { state } => {
                self.handle_stop(pool, state, matches!(event.kind, SfxEventKind::Deactivate { .. }))
            }
            SfxEventKind::End { state } => self.dispose(state, pool),
            SfxEventKind::PlaySfx { state, snd_id } => self.handle_play_sfx(bank, state, snd_id),
            SfxEventKind::Pitch { state, pitch } => self.handle_pitch(pool, state, pitch),
            SfxEventKind::Pan { state, pan } => self.handle_pan(pool, state, pan),
            SfxEventKind::Fx { state, fxmix } => self.handle_fx(pool, state, fxmix),
            SfxEventKind::Vol { state, vol } => self.handle_vol(pool, state, vol),
            SfxEventKind::Release { state } => self.handle_release(pool, state),
        }
    }

    fn decode_wave(&mut self, wave: &[u8], table: &WaveTable) -> Result<Vec<i16>, &'static str> {
        if table.wave_type == WAVE_RAW16 {
            let base = table.base as usize;
            let len = table.len as usize;
            if base + len > wave.len() {
                return Err("RAW16 wave data outside blob");
            }
            let mut out: Vec<i16> = Vec::new();
            let mut i = 0usize;
            while i + 1 < len {
                out.push(i16::from_be_bytes([wave[base + i], wave[base + i + 1]]));
                i += 2;
            }
            return Ok(out);
        }
        let mut i = 0usize;
        while i < self.wave_cache.len() {
            if self.wave_cache[i].0 == table.base {
                return Ok(self.wave_cache[i].1.clone());
            }
            i += 1;
        }
        let decoded = decode_adpcm(wave, table)?;
        if self.wave_cache.len() < 64 {
            self.wave_cache.push((table.base, decoded.clone()));
        }
        Ok(decoded)
    }

    fn handle_play(&mut self, bank: &Bank, wave: &[u8], pool: &mut VoicePool, state: usize) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        let playing = self.states[state].playing_state;
        if playing != SfxPlayingState::Fresh && playing != SfxPlayingState::Retrying {
            return;
        }
        let full = self.allocated_voices >= MAX_SFX_SOUNDS;
        let may_alloc_anyway = self.states[state].unk3e & 0x50 != 0;
        let mut voice_idx: Option<usize> = None;
        if !full || may_alloc_anyway {
            voice_idx = pool.alloc(self.states[state].priority);
        }
        if voice_idx.is_none() {
            if self.states[state].unk3e & 0x52 != 0 || self.states[state].retry > 0 {
                self.states[state].playing_state = SfxPlayingState::Retrying;
                if self.states[state].retry > 0 {
                    self.states[state].retry -= 1;
                }
                self.retried += 1;
                self.events.push(SfxEvent {
                    time_us: self.cur_time_us + SFX_DELTA_US,
                    kind: SfxEventKind::Play { state },
                });
                return;
            }
            if full {
                // Steal the most recently allocated victim:
                // `unk3e & 4`, not `unk3e & 0x52`, not
                // already stopping.
                let mut victim: Option<usize> = None;
                let mut i = self.states.len();
                while i > 0 {
                    i -= 1;
                    let s = &self.states[i];
                    if s.active
                        && s.playing_state == SfxPlayingState::Playing
                        && s.unk3e & 0x52 == 0
                        && s.unk3e & 4 != 0
                    {
                        victim = Some(i);
                        break;
                    }
                }
                if let Some(victim) = victim {
                    self.stolen += 1;
                    if let Some(vidx) = self.states[victim].voice_idx {
                        if vidx < pool.voices.len() {
                            pool.voices[vidx].set_volume(0, PAN_CENTER, SeqPlayer::us_to_samples(SFX_DELTA_1MS_US));
                        }
                    }
                    self.states[victim].playing_state = SfxPlayingState::Stopping;
                    self.events.push(SfxEvent {
                        time_us: self.cur_time_us + SFX_DELTA_1MS_US,
                        kind: SfxEventKind::End { state: victim },
                    });
                    self.states[state].retry = 2;
                    self.events.push(SfxEvent {
                        time_us: self.cur_time_us + SFX_DELTA_1MS_US + 1,
                        kind: SfxEventKind::Play { state },
                    });
                    return;
                }
            }
            self.dispose(state, pool);
            self.dropped += 1;
            return;
        }
        let voice_idx = voice_idx.unwrap();
        let (sound, pitch_2c, pitch_28, vol, pan, fxmix) = {
            let s = &self.states[state];
            (s.sound.clone(), s.pitch_2c, s.pitch_28, s.vol, s.pan, s.fxmix)
        };
        let attack_delta_us = (sound.envelope.attack_time as f32 / pitch_2c / pitch_28) as i64;
        let slot = (sound.key_map.key_min & 0x3F) as usize;
        let sfx_vol = self.sfx_vol(slot, sound.envelope.attack_volume, vol, sound.sample_volume);
        let pan_value = (pan - PAN_CENTER + sound.sample_pan as i32).clamp(PAN_LEFT, PAN_RIGHT);
        let fxmix_value = ((fxmix + (sound.key_map.key_max & 0xF) as i32) * 8).clamp(DEFAULT_FXMIX, VOL_FULL);
        let (loop_start, loop_end, loop_count) = match sound.wavetable.loop_info.as_ref() {
            Some(loop_info) => (loop_info.start as usize, loop_info.end as usize, loop_info.count),
            None => (0usize, 0usize, 0i32),
        };
        let samples = match self.decode_wave(wave, &sound.wavetable) {
            Ok(samples) => samples,
            Err(_) => {
                self.dispose(state, pool);
                self.dropped += 1;
                return;
            }
        };
        let attack_samples = SeqPlayer::us_to_samples(attack_delta_us);
        pool.voices[voice_idx].start(
            samples,
            pitch_2c * pitch_28,
            loop_start,
            loop_end,
            loop_count,
            sfx_vol,
            pan_value,
            fxmix_value,
            self.states[state].priority,
            attack_samples,
        );
        self.states[state].unk3e |= 4;
        self.states[state].playing_state = SfxPlayingState::Playing;
        self.states[state].voice_idx = Some(voice_idx);
        self.allocated_voices += 1;
        self.played += 1;
        let _ = bank;
        self.events.push(SfxEvent {
            time_us: self.cur_time_us + attack_delta_us,
            kind: SfxEventKind::Decay { state },
        });
    }

    fn handle_decay(&mut self, pool: &mut VoicePool, state: usize) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        if self.states[state].playing_state != SfxPlayingState::Playing {
            return;
        }
        if self.states[state].unk3e & 2 != 0 {
            return;
        }
        let (sound, pitch_2c, pitch_28, vol) = {
            let s = &self.states[state];
            (s.sound.clone(), s.pitch_2c, s.pitch_28, s.vol)
        };
        let slot = (sound.key_map.key_min & 0x3F) as usize;
        let sfx_vol = self.sfx_vol(slot, sound.envelope.decay_volume, vol, sound.sample_volume);
        let decay_delta_us = (sound.envelope.decay_time as f32 / pitch_28 / pitch_2c) as i64;
        let decay_samples = SeqPlayer::us_to_samples(decay_delta_us);
        if let Some(vidx) = self.states[state].voice_idx {
            if vidx < pool.voices.len() {
                let pan = self.states[state].pan;
                pool.voices[vidx].set_volume(sfx_vol, pan, decay_samples);
            }
        }
        self.events.push(SfxEvent {
            time_us: self.cur_time_us + decay_delta_us,
            kind: SfxEventKind::Stop { state },
        });
        if self.states[state].unk3e & 0x20 != 0 {
            self.create_pitch_event(state);
        }
    }

    /// `sndCreatePitchEvent`: pitch =
    /// `cents2ratio(detune) * pitch_2c`, posted 33333 us
    /// out; the PITCH handler re-posts it while playing.
    fn create_pitch_event(&mut self, state: usize) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        let pitch = cents_to_ratio(self.states[state].sound.key_map.detune as i32) * self.states[state].pitch_2c;
        self.events.push(SfxEvent {
            time_us: self.cur_time_us + SFX_DELTA_US,
            kind: SfxEventKind::Pitch { state, pitch },
        });
    }

    fn handle_pitch(&mut self, pool: &mut VoicePool, state: usize, pitch: f32) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        self.states[state].pitch_2c = pitch;
        if self.states[state].playing_state == SfxPlayingState::Playing {
            if let Some(vidx) = self.states[state].voice_idx {
                if vidx < pool.voices.len() {
                    let applied = self.states[state].pitch_2c * self.states[state].pitch_28;
                    pool.voices[vidx].set_ratio(applied);
                }
            }
            if self.states[state].unk3e & 0x20 != 0 {
                self.create_pitch_event(state);
            }
        }
    }

    fn handle_pan(&mut self, pool: &mut VoicePool, state: usize, pan: i32) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        self.states[state].pan = pan;
        if self.states[state].playing_state == SfxPlayingState::Playing {
            if let Some(vidx) = self.states[state].voice_idx {
                if vidx < pool.voices.len() {
                    let pan_value = (pan - PAN_CENTER + self.states[state].sound.sample_pan as i32).clamp(PAN_LEFT, PAN_RIGHT);
                    let vol = self.states[state].vol;
                    pool.voices[vidx].set_volume(vol, pan_value, 0);
                }
            }
        }
    }

    fn handle_fx(&mut self, pool: &mut VoicePool, state: usize, fxmix: i32) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        self.states[state].fxmix = fxmix;
        if self.states[state].playing_state == SfxPlayingState::Playing {
            if let Some(vidx) = self.states[state].voice_idx {
                if vidx < pool.voices.len() {
                    let fxmix_value = ((fxmix + (self.states[state].sound.key_map.key_max & 0xF) as i32) * 8).clamp(DEFAULT_FXMIX, VOL_FULL);
                    pool.voices[vidx].set_fxmix(fxmix_value);
                }
            }
        }
    }

    fn handle_vol(&mut self, pool: &mut VoicePool, state: usize, vol: i32) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        self.states[state].vol = vol;
        if self.states[state].playing_state == SfxPlayingState::Playing {
            let (sound, vol_now) = {
                let s = &self.states[state];
                (s.sound.clone(), s.vol)
            };
            let slot = (sound.key_map.key_min & 0x3F) as usize;
            let sfx_vol = self.sfx_vol(slot, sound.envelope.decay_volume, vol_now, sound.sample_volume);
            if let Some(vidx) = self.states[state].voice_idx {
                if vidx < pool.voices.len() {
                    let pan = self.states[state].pan;
                    pool.voices[vidx].set_volume(sfx_vol, pan, SeqPlayer::us_to_samples(SFX_DELTA_1MS_US));
                }
            }
        }
    }

    fn handle_release(&mut self, pool: &mut VoicePool, state: usize) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        if self.states[state].playing_state != SfxPlayingState::Playing {
            return;
        }
        let (sound, pitch_2c, pitch_28, vol) = {
            let s = &self.states[state];
            (s.sound.clone(), s.pitch_2c, s.pitch_28, s.vol)
        };
        let release_delta_us = (sound.envelope.release_time as f32 / pitch_28 / pitch_2c) as i64;
        let slot = (sound.key_map.key_min & 0x3F) as usize;
        let sfx_vol = self.sfx_vol(slot, sound.envelope.decay_volume, vol, sound.sample_volume);
        if let Some(vidx) = self.states[state].voice_idx {
            if vidx < pool.voices.len() {
                let pan = self.states[state].pan;
                pool.voices[vidx].set_volume(sfx_vol, pan, SeqPlayer::us_to_samples(release_delta_us));
            }
        }
    }

    /// STOP / DEACTIVATE: remove the DECAY event, ramp to
    /// 0 over `releaseTime / pitch`, END at that delta (or
    /// dispose at once when the delta is 0). Fresh/retrying
    /// states are disposed at once. UNKNOWN_12 is modelled
    /// by the `deactivate` flag: it only acts when
    /// `unk3e & 2`.
    fn handle_stop(&mut self, pool: &mut VoicePool, state: usize, is_deactivate: bool) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        // (The C routes DEACTIVATE and UNKNOWN_12 through
        // the same case; UNKNOWN_12 only acts when
        // `unk3e & 2`, which is an internal queue-drain
        // detail the port does not need to model: a
        // DEACTIVATE always acts here.)
        let _ = is_deactivate;
        match self.states[state].playing_state {
            SfxPlayingState::Playing => {
                self.events.retain(|e| !matches!(e.kind, SfxEventKind::Decay { state: s } if s == state));
                let (sound, pitch_2c, pitch_28) = {
                    let s = &self.states[state];
                    (s.sound.clone(), s.pitch_2c, s.pitch_28)
                };
                let delta_us = (sound.envelope.release_time as f32 / pitch_28 / pitch_2c) as i64;
                if let Some(vidx) = self.states[state].voice_idx {
                    if vidx < pool.voices.len() {
                        let pan = self.states[state].pan;
                        pool.voices[vidx].set_volume(0, pan, SeqPlayer::us_to_samples(delta_us));
                    }
                }
                if delta_us != 0 {
                    self.states[state].playing_state = SfxPlayingState::Stopping;
                    self.events.push(SfxEvent {
                        time_us: self.cur_time_us + delta_us,
                        kind: SfxEventKind::End { state },
                    });
                } else {
                    self.dispose(state, pool);
                }
            }
            SfxPlayingState::Fresh | SfxPlayingState::Retrying => {
                self.dispose(state, pool);
            }
            _ => {}
        }
    }

    fn handle_play_sfx(&mut self, bank: &Bank, state: usize, snd_id: u16) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        if self.states[state].unk3e & 0x10 == 0 {
            return;
        }
        let pending = self.states[state].pending;
        let (vol, pan, fxmix, pitch_2c) = {
            let s = &self.states[state];
            (s.vol, s.pan, s.fxmix, s.pitch_2c)
        };
        let (frame, level) = (self.frame, self.level);
        let new_state = self.play_sfx(bank, snd_id, frame, level, pending);
        if let Some(new_state) = new_state {
            // Post-events copy vol/pan/fxmix/pitch onto the
            // replayed chain's last state.
            self.events.push(SfxEvent { time_us: self.cur_time_us, kind: SfxEventKind::Vol { state: new_state, vol } });
            self.events.push(SfxEvent { time_us: self.cur_time_us, kind: SfxEventKind::Pan { state: new_state, pan } });
            self.events.push(SfxEvent { time_us: self.cur_time_us, kind: SfxEventKind::Fx { state: new_state, fxmix } });
            self.events.push(SfxEvent { time_us: self.cur_time_us, kind: SfxEventKind::Pitch { state: new_state, pitch: pitch_2c } });
        }
    }

    /// `sndDisposeSound`: stop + free the voice, unlink
    /// the state, remove all its events.
    pub fn dispose(&mut self, state: usize, pool: &mut VoicePool) {
        if state >= self.states.len() || !self.states[state].active {
            return;
        }
        if self.states[state].unk3e & 4 != 0 {
            if let Some(vidx) = self.states[state].voice_idx {
                if vidx < pool.voices.len() {
                    pool.voices[vidx].stop();
                }
            }
            if self.allocated_voices > 0 {
                self.allocated_voices -= 1;
            }
        }
        self.states[state].active = false;
        self.states[state].playing_state = SfxPlayingState::Stopped;
        self.states[state].voice_idx = None;
        self.states[state].unk3e = 0;
        self.events.retain(|e| {
            !matches!(
                e.kind,
                SfxEventKind::Play { state: s }
                    | SfxEventKind::Decay { state: s }
                    | SfxEventKind::Stop { state: s }
                    | SfxEventKind::Deactivate { state: s }
                    | SfxEventKind::End { state: s }
                    | SfxEventKind::PlaySfx { state: s, .. }
                    | SfxEventKind::Pitch { state: s, .. }
                    | SfxEventKind::Pan { state: s, .. }
                    | SfxEventKind::Fx { state: s, .. }
                    | SfxEventKind::Vol { state: s, .. }
                    | SfxEventKind::Release { state: s }
                if s == state
            )
        });
    }

    /// Number of sounds currently sounding.
    pub fn playing_count(&self) -> usize {
        let mut n = 0usize;
        let mut i = 0usize;
        while i < self.states.len() {
            if self.states[i].active && self.states[i].playing_state == SfxPlayingState::Playing {
                n += 1;
            }
            i += 1;
        }
        n
    }
}

/// Music director (`music.c`).
///
/// `80367708` current tune, `8036770C` target volume,
/// `802E8D88` master volume, `8036772A` ramp flag,
/// `80367728` pop state, `80367729` push state,
/// `80367730` auto-pop flag, `8036772C` saved tempo,
/// `80367714` pop volume, `80367710` default volume
/// (1.0, 0.7 for SHUTTLE_ISLAND entry), stack
/// `80366C30[4]` with pointer `80367400`.
///
/// Per audio frame (`amMain`, after the synth):
/// ramp `802613C8` when the flag is set; pop machine
/// `80261068`; push machine `80261284`; auto-pop
/// `802611F0`; tempo restore `80261528`.
///
/// The ramp moves the player volume toward
/// `SEQ_VOLUME[cur] * master * target` by 7.5% of the
/// remaining distance per frame, snapping (and clearing
/// the flag) when within 10.
pub struct StackEntry {
    pub tune: u8,
    pub marker: Option<SeqMarker>,
    pub tempo_us_per_quarter: u32,
    pub chan_state: [ChanState; 16],
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for StackEntry {
    fn clone(&self) -> Self {
        Self {
            tune: self.tune.clone(),
            marker: self.marker.clone(),
            tempo_us_per_quarter: self.tempo_us_per_quarter.clone(),
            chan_state: self.chan_state.clone(),
        }
    }
}
impl core::fmt::Debug for StackEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StackEntry")
            .field("tune", &self.tune)
            .field("marker", &self.marker)
            .field("tempo_us_per_quarter", &self.tempo_us_per_quarter)
            .field("chan_state", &self.chan_state)
            .finish()
    }
}

pub struct MusicDirector {
    pub current_tune: u8,
    pub target_volume: f32,
    pub master_volume: f32,
    pub ramp_active: bool,
    pub pop_state: u8,
    pub push_state: u8,
    pub auto_pop: bool,
    pub saved_tempo: u32,
    pub pop_volume: f32,
    pub default_volume: f32,
    pub stack: Vec<StackEntry>,
    /// The entry most recently popped by `pop_tune`,
    /// held for the pop machine's case 1 restore.
    pub pop_entry: Option<StackEntry>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for MusicDirector {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MusicDirector")
            .field("current_tune", &self.current_tune)
            .field("target_volume", &self.target_volume)
            .field("master_volume", &self.master_volume)
            .field("ramp_active", &self.ramp_active)
            .field("pop_state", &self.pop_state)
            .field("push_state", &self.push_state)
            .field("auto_pop", &self.auto_pop)
            .field("saved_tempo", &self.saved_tempo)
            .field("pop_volume", &self.pop_volume)
            .field("default_volume", &self.default_volume)
            .field("stack", &self.stack)
            .field("pop_entry", &self.pop_entry)
            .finish()
    }
}

impl MusicDirector {
    pub fn new() -> MusicDirector {
        MusicDirector {
            current_tune: 0,
            target_volume: 1.0,
            master_volume: 1.0,
            ramp_active: false,
            pop_state: 0,
            push_state: 0,
            auto_pop: true,
            saved_tempo: 0,
            pop_volume: 1.0,
            default_volume: 1.0,
            stack: Vec::new(),
            pop_entry: None,
        }
    }

    /// `80261570(vol)`: set the target volume and arm the
    /// ramp.
    pub fn set_target_volume(&mut self, vol: f32) {
        self.target_volume = vol;
        self.ramp_active = true;
    }

    /// `musicSetMasterVolume`: set the master volume and
    /// apply it to the player at once.
    pub fn set_master_volume(&mut self, vol: f32, player: &mut SeqPlayer, pool: &mut VoicePool) {
        self.master_volume = vol;
        let target = SEQ_VOLUME[self.current_tune as usize] as f32 * self.target_volume * vol;
        player.set_vol(target as i16, pool);
    }

    /// `musicPlayTune(seq, vol)`: stop the player, ramp
    /// off, set the target volume and current tune, load
    /// the sequence, play it, set the player volume at
    /// once to `SEQ_VOLUME[seq] * vol * master`.
    pub fn play_tune(&mut self, seq_id: u8, vol: f32, seq_bytes: Vec<u8>, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        self.ramp_active = false;
        self.target_volume = vol;
        self.current_tune = seq_id;
        player.stop(pool);
        if let Ok(seq) = CSeq::new(&seq_bytes) {
            player.set_seq(bank, seq);
        }
        player.play();
        let target = SEQ_VOLUME[seq_id as usize] as f32 * vol * self.master_volume;
        player.set_vol(target as i16, pool);
    }

    /// `80261FB0(seq)`: reset pop/push states and the
    /// stack, auto-pop on, play the tune at the default
    /// volume.
    pub fn play_tune_direct(&mut self, seq_id: u8, seq_bytes: Vec<u8>, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        self.pop_state = 0;
        self.push_state = 0;
        self.stack.clear();
        self.auto_pop = true;
        let vol = self.default_volume;
        self.play_tune(seq_id, vol, seq_bytes, bank, player, pool);
    }

    /// `80262008(seq, vol)`: reset the stack, auto-pop on,
    /// play the tune at the given volume (pop/push states
    /// are NOT reset, unlike `80261FB0`).
    pub fn play_tune_volume(&mut self, seq_id: u8, vol: f32, seq_bytes: Vec<u8>, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        self.stack.clear();
        self.auto_pop = true;
        self.play_tune(seq_id, vol, seq_bytes, bank, player, pool);
    }

    /// `80260EE0(arg0)` push: refuse while popping; else
    /// save the current tune into the stack entry, make
    /// arg0 current, auto-pop off, push state 1.
    pub fn push_tune(&mut self, seq_id: u8) {
        if self.pop_state != 0 {
            return;
        }
        if self.stack.len() >= MUSIC_STACK_DEPTH {
            return;
        }
        self.stack.push(StackEntry {
            tune: self.current_tune,
            marker: None,
            tempo_us_per_quarter: 0,
            chan_state: [ChanState::new(); 16],
        });
        self.current_tune = seq_id;
        self.auto_pop = false;
        self.push_state = 1;
    }

    /// `80260F60(arg0)` pop: if the stack is empty return;
    /// pop the entry, auto-pop on when the stack empties,
    /// current = saved tune, stop the player, pop state 2,
    /// pop volume = arg0.
    pub fn pop_tune(&mut self, vol: f32, player: &mut SeqPlayer, pool: &mut VoicePool) {
        if self.stack.is_empty() {
            return;
        }
        let entry = self.stack.pop().unwrap();
        if self.stack.is_empty() {
            self.auto_pop = true;
        }
        self.current_tune = entry.tune;
        self.pop_entry = Some(entry);
        player.stop(pool);
        self.pop_state = 2;
        self.pop_volume = vol;
    }

    /// `80260DFC`: push the level's push tune.
    pub fn push_level_tune(&mut self, level: usize) {
        if level < LEVEL_PUSH_TUNE.len() {
            self.push_tune(LEVEL_PUSH_TUNE[level]);
        }
    }

    /// `80260E2C`: save the tempo, play the level's tempo
    /// tune A.
    pub fn tempo_tune_a(&mut self, level: usize, seq_bytes: Vec<u8>, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        self.saved_tempo = player.tempo_us_per_quarter();
        if level < LEVEL_TEMPO_TUNE_A.len() {
            let seq_id = LEVEL_TEMPO_TUNE_A[level];
            self.play_tune_direct(seq_id, seq_bytes, bank, player, pool);
        }
    }

    /// `80260E80`: play the level's tempo tune B.
    pub fn tempo_tune_b(&mut self, level: usize, seq_bytes: Vec<u8>, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        if level < LEVEL_TEMPO_TUNE_B.len() {
            let seq_id = LEVEL_TEMPO_TUNE_B[level];
            self.play_tune_direct(seq_id, seq_bytes, bank, player, pool);
        }
    }

    /// `8026205C(set)`: a random entry from the set. The C
    /// indexes with `osGetCount() % count` (the retrace
    /// count); the port uses the frame counter as the
    /// stand-in. NOTE: every caller passes the result to
    /// `sndPlaySfx` (`17E10.c:486`, `1D990.c:1271`,
    /// `80277EDC`), so these are bank-1 SFX sound ids, NOT
    /// music sequence ids — play them with `play_sfx`, never
    /// push them as tunes.
    pub fn random_tune(set: usize, frame: u64) -> u8 {
        if set >= RANDOM_TUNES.len() {
            return 0;
        }
        let tunes = &RANDOM_TUNES[set];
        let mut count = 0usize;
        while count < tunes.len() && tunes[count] != -1 {
            count += 1;
        }
        if count == 0 {
            return 0;
        }
        tunes[(frame as usize) % count] as u8
    }

    /// The per-frame director step (`amMain`, after the
    /// synth): ramp, pop machine, push machine, auto-pop,
    /// tempo restore. The sequence bytes are looked up
    /// from the sequence-file data (no closures: the
    /// packaged guest forbids them).
    pub fn step_frame(&mut self, seq_data: &[u8], seq_file: &SeqFile, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        if self.ramp_active {
            self.step_ramp(player, pool);
        }
        self.step_pop(seq_data, seq_file, bank, player, pool);
        self.step_push(seq_data, seq_file, bank, player, pool);
        self.step_auto_pop(player, pool);
        self.step_tempo_restore(player);
    }

    /// `802613C8` ramp step.
    fn step_ramp(&mut self, player: &mut SeqPlayer, pool: &mut VoicePool) {
        let cur = player.vol as f32;
        let base = SEQ_VOLUME[self.current_tune as usize] as f32 * self.master_volume;
        let target = base * self.target_volume;
        let mut next = cur + (target - cur) * 0.075;
        if (next - target).abs() < 10.0 {
            next = target;
            self.ramp_active = false;
        }
        player.set_vol(next as i16, pool);
    }

    /// `80261068` pop machine.
    fn step_pop(&mut self, seq_data: &[u8], seq_file: &SeqFile, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        match self.pop_state {
            2 => {
                if player.state == PlayerState::Stopped {
                    if let Ok(bytes) = seq_bytes(seq_data, seq_file, self.current_tune as usize) {
                        let vol = self.pop_volume;
                        self.play_tune(self.current_tune, vol, bytes, bank, player, pool);
                    }
                    self.pop_state = 1;
                }
            }
            1 => {
                if player.state == PlayerState::Playing && player.last_ticks() != 0 {
                    // Restore the saved marker, tempo and
                    // channel state from the stack entry
                    // the pop came from. The entry was
                    // popped by `pop_tune`; the marker
                    // lives on the player-side stack tail.
                    if let Some(entry) = self.pop_entry.take() {
                        if let Some(marker) = entry.marker.as_ref() {
                            player.set_marker(marker);
                        }
                        player.set_tempo_us_per_quarter(entry.tempo_us_per_quarter);
                        player.channels = entry.chan_state;
                    }
                    self.pop_state = 0;
                    if self.pop_volume != 1.0 {
                        self.set_target_volume(1.0);
                    }
                }
            }
            _ => {}
        }
    }

    /// `80261284` push machine.
    fn step_push(&mut self, seq_data: &[u8], seq_file: &SeqFile, bank: &Bank, player: &mut SeqPlayer, pool: &mut VoicePool) {
        match self.push_state {
            1 => {
                if player.state == PlayerState::Playing {
                    if let Some(entry) = self.stack.last_mut() {
                        entry.marker = player.get_marker();
                        entry.tempo_us_per_quarter = player.tempo_us_per_quarter();
                        entry.chan_state = player.channels;
                    }
                    player.stop(pool);
                    self.push_state = 2;
                }
            }
            2 => {
                if player.state == PlayerState::Stopped {
                    if let Ok(bytes) = seq_bytes(seq_data, seq_file, self.current_tune as usize) {
                        self.play_tune(self.current_tune, 1.0, bytes, bank, player, pool);
                    }
                    self.push_state = 0;
                }
            }
            _ => {}
        }
    }

    /// `802611F0` auto-pop: when nothing is pushing or
    /// popping, the player is stopped, and the current
    /// tune advanced past tick 0, pop with volume 0.
    fn step_auto_pop(&mut self, player: &mut SeqPlayer, pool: &mut VoicePool) {
        if self.push_state == 0
            && self.pop_state == 0
            && player.state == PlayerState::Stopped
            && player.last_ticks() != 0
            && !self.auto_pop
        {
            self.pop_tune(0.0, player, pool);
        }
    }

    /// `80261528` tempo restore.
    fn step_tempo_restore(&mut self, player: &mut SeqPlayer) {
        if self.saved_tempo != 0 && player.state == PlayerState::Playing {
            player.set_tempo_us_per_quarter(self.saved_tempo);
            self.saved_tempo = 0;
        }
    }
}

/// Audio statistics (for `--audio` / stats overlay).
pub struct AudioStats {
    pub frames_mixed: u64,
    pub samples_produced: u64,
    pub notes_started: u64,
    pub notes_dropped_no_voice: u64,
    pub notes_dropped_no_sound: u64,
    pub sfx_played: u64,
    pub sfx_dropped: u64,
    pub sfx_retried: u64,
    pub sfx_stolen: u64,
    pub voices_peak: usize,
    pub peak_sample: i16,
    pub seq_events: u64,
    pub tempo_changes: u64,
    pub underruns: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for AudioStats {
    fn clone(&self) -> Self {
        Self {
            frames_mixed: self.frames_mixed.clone(),
            samples_produced: self.samples_produced.clone(),
            notes_started: self.notes_started.clone(),
            notes_dropped_no_voice: self.notes_dropped_no_voice.clone(),
            notes_dropped_no_sound: self.notes_dropped_no_sound.clone(),
            sfx_played: self.sfx_played.clone(),
            sfx_dropped: self.sfx_dropped.clone(),
            sfx_retried: self.sfx_retried.clone(),
            sfx_stolen: self.sfx_stolen.clone(),
            voices_peak: self.voices_peak.clone(),
            peak_sample: self.peak_sample.clone(),
            seq_events: self.seq_events.clone(),
            tempo_changes: self.tempo_changes.clone(),
            underruns: self.underruns.clone(),
        }
    }
}
impl core::fmt::Debug for AudioStats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AudioStats")
            .field("frames_mixed", &self.frames_mixed)
            .field("samples_produced", &self.samples_produced)
            .field("notes_started", &self.notes_started)
            .field("notes_dropped_no_voice", &self.notes_dropped_no_voice)
            .field("notes_dropped_no_sound", &self.notes_dropped_no_sound)
            .field("sfx_played", &self.sfx_played)
            .field("sfx_dropped", &self.sfx_dropped)
            .field("sfx_retried", &self.sfx_retried)
            .field("sfx_stolen", &self.sfx_stolen)
            .field("voices_peak", &self.voices_peak)
            .field("peak_sample", &self.peak_sample)
            .field("seq_events", &self.seq_events)
            .field("tempo_changes", &self.tempo_changes)
            .field("underruns", &self.underruns)
            .finish()
    }
}
impl Default for AudioStats {
    fn default() -> Self {
        Self {
            frames_mixed: Default::default(),
            samples_produced: Default::default(),
            notes_started: Default::default(),
            notes_dropped_no_voice: Default::default(),
            notes_dropped_no_sound: Default::default(),
            sfx_played: Default::default(),
            sfx_dropped: Default::default(),
            sfx_retried: Default::default(),
            sfx_stolen: Default::default(),
            voices_peak: Default::default(),
            peak_sample: Default::default(),
            seq_events: Default::default(),
            tempo_changes: Default::default(),
            underruns: Default::default(),
        }
    }
}

/// The audio engine: banks + waves, sequence file, the
/// sequence player, the SFX player, the FX unit, the music
/// director and the shared voice pool. One `tick_frame`
/// advances the director and both players to the end of
/// the field and mixes the field's samples at 22,050 Hz.
///
/// Ordering note: the C runs the synth first and the
/// director machines after it (`amMain`); the port runs
/// the director first and then the players. The
/// difference is at most one field (16 ms) in when a
/// tune change or ramp step takes effect.
pub struct AudioEngine {
    pub bank0: Option<Bank>,
    pub wave0: Vec<u8>,
    pub bank1: Option<Bank>,
    pub wave1: Vec<u8>,
    pub seq_file: Option<SeqFile>,
    pub seq_bytes: Vec<u8>,
    pub player: SeqPlayer,
    pub sfx: SfxPlayer,
    pub fx: FxUnit,
    pub pool: VoicePool,
    pub director: MusicDirector,
    pub stats: AudioStats,
    pub remainder: u32,
    pub cur_time_us: i64,
    pub loaded: bool,
    /// Capped log of recent SFX plays (id, frame) for
    /// `--level`/`--menu` verification.
    pub sfx_log: Vec<(u16, u64)>,
    /// Capped log of recent sequence events (kind, tick).
    pub seq_log: Vec<(u8, u32)>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for AudioEngine {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AudioEngine")
            .field("bank0", &self.bank0)
            .field("wave0", &self.wave0)
            .field("bank1", &self.bank1)
            .field("wave1", &self.wave1)
            .field("seq_file", &self.seq_file)
            .field("seq_bytes", &self.seq_bytes)
            .field("player", &self.player)
            .field("sfx", &self.sfx)
            .field("fx", &self.fx)
            .field("pool", &self.pool)
            .field("director", &self.director)
            .field("stats", &self.stats)
            .field("remainder", &self.remainder)
            .field("cur_time_us", &self.cur_time_us)
            .field("loaded", &self.loaded)
            .field("sfx_log", &self.sfx_log)
            .field("seq_log", &self.seq_log)
            .finish()
    }
}

impl AudioEngine {
    pub fn new() -> AudioEngine {
        AudioEngine {
            bank0: None,
            wave0: Vec::new(),
            bank1: None,
            wave1: Vec::new(),
            seq_file: None,
            seq_bytes: Vec::new(),
            player: SeqPlayer::new(),
            sfx: SfxPlayer::new(),
            fx: FxUnit::new(),
            pool: VoicePool::new(),
            director: MusicDirector::new(),
            stats: AudioStats::default(),
            remainder: 0,
            cur_time_us: 0,
            loaded: false,
            sfx_log: Vec::new(),
            seq_log: Vec::new(),
        }
    }

    /// Load banks + sequence file out of a ROM image.
    pub fn load_from_rom(&mut self, rom: &[u8]) -> Result<(), &'static str> {
        let (bank0_file, wave0) = load_bank_from_rom(rom, 0)?;
        let (bank1_file, wave1) = load_bank_from_rom(rom, 1)?;
        let seq_file = load_seq_file_from_rom(rom)?;
        let seq_bytes = load_seq_bytes_from_rom(rom)?;
        self.bank0 = bank0_file.banks.first().cloned();
        self.wave0 = wave0;
        self.bank1 = bank1_file.banks.first().cloned();
        self.wave1 = wave1;
        self.seq_file = Some(seq_file);
        self.seq_bytes = seq_bytes;
        self.loaded = true;
        Ok(())
    }

    /// The raw bytes of one sequence.
    pub fn seq_bytes_for(&self, seq_id: u8) -> Option<Vec<u8>> {
        let seq_file = self.seq_file.as_ref()?;
        seq_bytes(&self.seq_bytes, seq_file, seq_id as usize).ok()
    }

    /// `80261A44` entry side effects for a new game state:
    /// deactivate SFX by flag 3 unless the state is 4,
    /// always deactivate by flag 0x11, set the slot
    /// volumes (`80261E9C`), and deactivate slots 0 and 5
    /// when the state matches `0xC9FD8FE7FBFFC0B0`.
    pub fn apply_selector_side_effects(&mut self, state: u64) {
        if state != 4 {
            self.sfx.deactivate_all_by_flag(3);
        }
        self.sfx.deactivate_all_by_flag(0x11);
        match state {
            0x2 => {
                self.sfx.set_slot_volume(0, 0x5DC0);
                self.sfx.set_slot_volume(5, 0x5DC0);
            }
            0x20000000 => {
                self.sfx.set_slot_volume(0, 0x61A8);
            }
            0x40 => {
                self.sfx.set_slot_volume(0, 0x4E20);
                self.sfx.set_slot_volume(5, 0x4E20);
            }
            0x800 | 0x1000 => {
                self.sfx.set_slot_volume(0, 0x6D60);
                self.sfx.set_slot_volume(5, 0x6D60);
            }
            _ => {
                self.sfx.set_slot_volume(0, 0x7FFF);
                self.sfx.set_slot_volume(5, 0x7FFF);
            }
        }
        if (state & 0xC9FD8FE7FBFFC0B0) != 0 {
            self.sfx.deactivate_all_by_slot(0);
            self.sfx.deactivate_all_by_slot(5);
        }
    }

    /// Keep the SFX guards current (`sndPlaySfx`
    /// reads the frame count and the current level).
    pub fn set_frame_level(&mut self, frame: u64, level: u8) {
        self.sfx.frame = frame;
        self.sfx.level = level;
    }

    /// Play a sound effect by direct sound id
    /// (`sndPlaySfx(bank1, id, ...)`).
    pub fn play_sfx(&mut self, snd_id: u16, frame: u64, level: u8) -> Option<usize> {
        let bank1 = self.bank1.as_ref()?;
        let state = self.sfx.play_sfx(bank1, snd_id, frame, level, 0);
        if state.is_some() {
            if self.sfx_log.len() >= 64 {
                self.sfx_log.remove(0);
            }
            self.sfx_log.push((snd_id, frame));
        }
        state
    }

    /// Play a sound effect by effect id (`802619D0`).
    pub fn play_effect(&mut self, effect_id: usize, frame: u64, level: u8) -> Option<usize> {
        let bank1 = self.bank1.as_ref()?;
        self.sfx.play_effect(bank1, effect_id, frame, level)
    }

    /// Engine-loop sound (sound 7, persistent):
    /// `4B5E0.c:512` starts it when the vehicle is active
    /// and deactivates it when stopped. The pitch follows
    /// the speed — grounded in `func_802C4584`
    /// (`port/engine/7F8B0.c`): `0.5 + |speed| * scale`
    /// with the per-vehicle pre-scaling (see
    /// `vehicles::engine_pitch`); retail range ~0.5-0.9,
    /// so the old modelled [1.0, 2.0] clamp is removed.
    pub fn engine_sound_update(&mut self, active: bool, vehicle_type: u8, speed: f32, frame: u64, level: u8) {
        // The persistent state is tracked by its `pending`
        // index 1; find the playing engine-loop state.
        let mut engine_state: Option<usize> = None;
        let mut i = 0usize;
        while i < self.sfx.states.len() {
            if self.sfx.states[i].active && self.sfx.states[i].pending == 1 {
                engine_state = Some(i);
                break;
            }
            i += 1;
        }
        if active {
            if engine_state.is_none() {
                if let Some(bank1) = self.bank1.clone() {
                    if let Some(state) = self.sfx.play_sfx(&bank1, 7, frame, level, 1) {
                        let _ = state;
                    }
                }
            } else {
                // Pitch follows the speed (grounded,
                // `func_802C4584` — see the fn docs). Equivalent
                // to posting a PITCH event with the computed
                // pitch, applied at once.
                let state = engine_state.unwrap();
                let pitch = engine_pitch(vehicle_type, speed);
                self.sfx.states[state].pitch_2c = pitch;
                if let Some(vidx) = self.sfx.states[state].voice_idx {
                    if vidx < self.pool.voices.len() {
                        let pitch_28 = self.sfx.states[state].pitch_28;
                        self.pool.voices[vidx].set_ratio(pitch * pitch_28);
                    }
                }
            }
        } else if let Some(state) = engine_state {
            self.sfx.deactivate(state);
        }
    }

    /// Mix one field of audio at the game's cadence.
    /// `ntsc` selects 367/368 vs 441 samples per field.
    /// Returns the interleaved stereo PCM16 for the field.
    pub fn tick_frame(&mut self, frame: u64, ntsc: bool) -> Vec<i16> {
        let (samples, remainder) = samples_for_field(ntsc, self.remainder);
        self.remainder = remainder;
        let field_us = (samples as i64 * 1_000_000) / OUTPUT_RATE_HZ as i64;
        let end_us = self.cur_time_us + field_us;
        if self.loaded {
            if let (Some(bank0), Some(bank1), Some(seq_file)) =
                (self.bank0.as_ref(), self.bank1.as_ref(), self.seq_file.as_ref())
            {
                let seq_data: &[u8] = &self.seq_bytes;
                let wave0: &[u8] = &self.wave0;
                let wave1: &[u8] = &self.wave1;
                // Director machines first (see the ordering
                // note on `AudioEngine`).
                self.director.step_frame(seq_data, seq_file, bank0, &mut self.player, &mut self.pool);
                self.player.advance(bank0, wave0, &mut self.pool, end_us);
                self.sfx.advance(bank1, wave1, &mut self.pool, end_us);
            }
            self.stats.seq_events = self.player.events_fired;
            self.stats.tempo_changes = self.player.tempo_changes;
            self.stats.notes_started = self.player.notes_started;
            self.stats.notes_dropped_no_voice = self.player.notes_dropped_no_voice;
            self.stats.notes_dropped_no_sound = self.player.notes_dropped_no_sound;
            self.stats.sfx_played = self.sfx.played;
            self.stats.sfx_dropped = self.sfx.dropped;
            self.stats.sfx_retried = self.sfx.retried;
            self.stats.sfx_stolen = self.sfx.stolen;
        }
        let mut out: Vec<i16> = vec![0; (samples as usize) * 2];
        self.pool.render(samples as usize, &mut self.fx, &mut out);
        let mut peak: i16 = 0;
        let mut i = 0usize;
        while i < out.len() {
            let v = out[i].abs();
            if v > peak {
                peak = v;
            }
            i += 1;
        }
        if peak > self.stats.peak_sample {
            self.stats.peak_sample = peak;
        }
        let active = self.pool.active_count();
        if active > self.stats.voices_peak {
            self.stats.voices_peak = active;
        }
        self.stats.frames_mixed += 1;
        self.stats.samples_produced += samples as u64;
        self.cur_time_us = end_us;
        let _ = frame;
        out
    }
}

