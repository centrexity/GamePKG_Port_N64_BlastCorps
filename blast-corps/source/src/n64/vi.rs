//! VI (video interface): mode, cadence, framebuffer swap.
//!
//! Source: `hd.c:4198` (`osCreateScheduler(..., OS_TV_NTSC ?
//! OS_VI_PAL_LAN1 : OS_VI_NTSC_LAN1, ...)`) and `sched.c`
//! (`osViSetMode`, `osViSwapBuffer`, retrace messages).
//! NTSC LAN1 is 320x240 at 60 Hz; PAL LAN1 is 320x240 at 50 Hz.

/// NTSC field rate in Hz.
pub const NTSC_HZ: u64 = 60;
/// PAL field rate in Hz.
pub const PAL_HZ: u64 = 50;
/// Nanoseconds per NTSC field (one VI retrace).
pub const NTSC_FIELD_NS: u64 = 1_000_000_000 / NTSC_HZ;
/// Nanoseconds per PAL field.
pub const PAL_FIELD_NS: u64 = 1_000_000_000 / PAL_HZ;

/// TV standard, from `osTvType` in the decomp.
pub enum TvStandard {
    Ntsc,
    Pal,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for TvStandard {
    fn clone(&self) -> Self {
        match self {
            Self::Ntsc => Self::Ntsc,
            Self::Pal => Self::Pal,
        }
    }
}
impl Copy for TvStandard {}
impl core::fmt::Debug for TvStandard {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Ntsc => f.write_str("Ntsc"),
            Self::Pal => f.write_str("Pal"),
        }
    }
}
impl PartialEq for TvStandard {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ntsc, Self::Ntsc) => true,
            (Self::Pal, Self::Pal) => true,
            _ => false,
        }
    }
}
impl Eq for TvStandard {}

impl TvStandard {
    /// VI mode name used by the decomp's scheduler setup.
    pub fn vi_mode(&self) -> &'static str {
        if *self == TvStandard::Ntsc {
            "OS_VI_NTSC_LAN1"
        } else {
            "OS_VI_PAL_LAN1"
        }
    }

    pub fn field_hz(&self) -> u64 {
        if *self == TvStandard::Ntsc {
            NTSC_HZ
        } else {
            PAL_HZ
        }
    }

    pub fn field_ns(&self) -> u64 {
        if *self == TvStandard::Ntsc {
            NTSC_FIELD_NS
        } else {
            PAL_FIELD_NS
        }
    }

    /// Internal render width for this mode (both LAN1 modes are
    /// 320 wide; height is 240 in both).
    pub fn width(&self) -> u32 {
        320
    }

    pub fn height(&self) -> u32 {
        240
    }
}

/// VI state: which standard, which buffer is displayed, and how
/// many fields have passed. The host present path (ops 58,
/// 160-164) replaces `osViSwapBuffer` + the retrace message queue.
pub struct Vi {
    pub standard: TvStandard,
    pub displayed_buffer: usize,
    pub field: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Vi {
    fn clone(&self) -> Self {
        Self {
            standard: self.standard.clone(),
            displayed_buffer: self.displayed_buffer.clone(),
            field: self.field.clone(),
        }
    }
}
impl Copy for Vi {}
impl core::fmt::Debug for Vi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Vi")
            .field("standard", &self.standard)
            .field("displayed_buffer", &self.displayed_buffer)
            .field("field", &self.field)
            .finish()
    }
}

impl Vi {
    pub fn new(standard: TvStandard) -> Vi {
        Vi {
            standard,
            displayed_buffer: 0,
            field: 0,
        }
    }

    /// One retrace: advance the field counter and swap buffers.
    /// Returns the buffer the VI displays now.
    pub fn retrace(&mut self) -> usize {
        self.field += 1;
        self.displayed_buffer = (self.displayed_buffer + 1) % 2;
        self.displayed_buffer
    }

    /// Session time of the current field, in nanoseconds.
    pub fn field_time_ns(&self) -> u64 {
        self.field * self.standard.field_ns()
    }
}

