//! RSP display-list pipeline (F3D Beta microcode).
//!
//! Source: `game/src/hd_code/gfx.c` (`gfxInitMicrocode`,
//! `gfxSubmitTask`) and `hd.c`. The game builds `Gfx` display
//! lists and submits them as `OSScTask`s (`M_GFXTASK`) to the RSP.
//! The port translates each display list into host J3D raster calls
//! (ops 156/157/175-184) or the 2D present path — it does not
//! execute RSP microcode.

/// Gfx task slots from `gfxInitMicrocode` (`gfx.c`).
pub const TASK_SLOT_MENU: u8 = 0;
pub const TASK_SLOT_F3D_A: u8 = 1;
pub const TASK_SLOT_F3D_B: u8 = 2;
pub const TASK_SLOT_F3D_C: u8 = 3;
pub const TASK_SLOT_DP_WAIT: u8 = 4;
pub const TASK_SLOTS: usize = 5;

/// One N64 `Gfx` display-list word pair (8 bytes): command word
/// followed by its argument word.
pub struct Gfx {
    pub w0: u32,
    pub w1: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Gfx {
    fn clone(&self) -> Self {
        Self {
            w0: self.w0.clone(),
            w1: self.w1.clone(),
        }
    }
}
impl Copy for Gfx {}
impl core::fmt::Debug for Gfx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Gfx")
            .field("w0", &self.w0)
            .field("w1", &self.w1)
            .finish()
    }
}
impl PartialEq for Gfx {
    fn eq(&self, other: &Self) -> bool {
        self.w0 == other.w0 && self.w1 == other.w1
    }
}
impl Eq for Gfx {}
impl Default for Gfx {
    fn default() -> Self {
        Self {
            w0: Default::default(),
            w1: Default::default(),
        }
    }
}

impl Gfx {
    pub fn new(w0: u32, w1: u32) -> Gfx {
        Gfx { w0, w1 }
    }

    /// The F3D command byte is the top byte of `w0`.
    pub fn opcode(&self) -> u8 {
        (self.w0 >> 24) as u8
    }
}

/// A submitted graphics task: a display list plus the slot it runs
/// in. Slot 4 (`TASK_SLOT_DP_WAIT`) waits for the RDP; the menu
/// slot runs the front-end menu RSP ucode, slots 1-3 run F3D Beta.
pub struct GfxTask {
    pub slot: u8,
    pub entries: u32,
    pub dp_wait: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for GfxTask {
    fn clone(&self) -> Self {
        Self {
            slot: self.slot.clone(),
            entries: self.entries.clone(),
            dp_wait: self.dp_wait.clone(),
        }
    }
}
impl Copy for GfxTask {}
impl core::fmt::Debug for GfxTask {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GfxTask")
            .field("slot", &self.slot)
            .field("entries", &self.entries)
            .field("dp_wait", &self.dp_wait)
            .finish()
    }
}
impl PartialEq for GfxTask {
    fn eq(&self, other: &Self) -> bool {
        self.slot == other.slot && self.entries == other.entries && self.dp_wait == other.dp_wait
    }
}
impl Eq for GfxTask {}

impl GfxTask {
    pub fn new(slot: u8, entries: u32) -> GfxTask {
        GfxTask {
            slot,
            entries,
            dp_wait: slot == TASK_SLOT_DP_WAIT,
        }
    }

    /// Byte size of the display list (`entries * sizeof(Gfx)`).
    pub fn list_bytes(&self) -> u32 {
        self.entries * 8
    }

    pub fn is_menu_task(&self) -> bool {
        self.slot == TASK_SLOT_MENU
    }
}

