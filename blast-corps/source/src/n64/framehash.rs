//! Determinism harness: per-frame FNV-1a hashes of the
//! framebuffer (plus the audio sample stream when one is
//! present), like the TM2 port framehash mode.
//!
//! The framebuffer leg hashes the raw RGBA pixels of each
//! rendered frame. The audio leg hashes the per-frame mixed
//! sample slice; in Phase 4 the in-level audio pipeline is not
//! stepped yet (full music playback is Phase 5), so the slice
//! is empty in --level / --playthrough runs and the hash is
//! framebuffer-only. The leg exists so Phase 5 can feed it
//! without changing the hash format. Two runs of the same level
//! with the same deterministic inputs must produce
//! byte-identical hash logs; the combined hash is the single
//! value to compare across runs.

/// FNV-1a 64-bit offset basis.
pub const FNV_OFFSET: u64 = 0xcbf29ce484222325;
/// FNV-1a 64-bit prime.
pub const FNV_PRIME: u64 = 0x100000001b3;

/// FNV-1a 64-bit hash of a byte slice.
pub fn fnv1a(data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    let mut i = 0usize;
    while i < data.len() {
        h ^= data[i] as u64;
        h = h.wrapping_mul(FNV_PRIME);
        i += 1;
    }
    h
}

/// Hash one rendered frame: FNV-1a over the framebuffer pixels
/// (each u32 as little-endian bytes), then over the audio
/// samples (each i16 as little-endian bytes).
pub fn frame_hash(pixels: &[u32], audio_samples: &[i16]) -> u64 {
    let mut h = FNV_OFFSET;
    let mut i = 0usize;
    while i < pixels.len() {
        let bytes = pixels[i].to_le_bytes();
        let mut j = 0usize;
        while j < 4 {
            h ^= bytes[j] as u64;
            h = h.wrapping_mul(FNV_PRIME);
            j += 1;
        }
        i += 1;
    }
    let mut k = 0usize;
    while k < audio_samples.len() {
        let bytes = audio_samples[k].to_le_bytes();
        let mut j = 0usize;
        while j < 2 {
            h ^= bytes[j] as u64;
            h = h.wrapping_mul(FNV_PRIME);
            j += 1;
        }
        k += 1;
    }
    h
}

/// A log of per-frame hashes for one run.
pub struct FrameHashLog {
    pub hashes: Vec<u64>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for FrameHashLog {
    fn clone(&self) -> Self {
        Self {
            hashes: self.hashes.clone(),
        }
    }
}
impl core::fmt::Debug for FrameHashLog {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FrameHashLog")
            .field("hashes", &self.hashes)
            .finish()
    }
}
impl Default for FrameHashLog {
    fn default() -> Self {
        Self {
            hashes: Default::default(),
        }
    }
}

impl FrameHashLog {
    pub fn new() -> FrameHashLog {
        FrameHashLog { hashes: Vec::new() }
    }

    pub fn push(&mut self, hash: u64) {
        self.hashes.push(hash);
    }

    /// Combined hash: FNV-1a over the little-endian encodings
    /// of the per-frame hashes, in order. Two runs are
    /// deterministic-identical iff their combined hashes (and
    /// lengths) match.
    pub fn combined(&self) -> u64 {
        let mut h = FNV_OFFSET;
        let mut i = 0usize;
        while i < self.hashes.len() {
            let bytes = self.hashes[i].to_le_bytes();
            let mut j = 0usize;
            while j < 8 {
                h ^= bytes[j] as u64;
                h = h.wrapping_mul(FNV_PRIME);
                j += 1;
            }
            i += 1;
        }
        h
    }

    /// True when both logs have the same frames and the same
    /// combined hash.
    pub fn matches(&self, other: &FrameHashLog) -> bool {
        self.hashes.len() == other.hashes.len() && self.combined() == other.combined()
    }
}

