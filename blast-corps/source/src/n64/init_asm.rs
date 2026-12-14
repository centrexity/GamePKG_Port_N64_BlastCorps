//! Remaining `init/` GLOBAL_ASM functions and the debug-arg parser.
//!
//! The four functions in `init/src/init/1A30.c` that are still
//! `#pragma GLOBAL_ASM` (the fifth, `func_init_80220730`, is
//! decompiled under NON_MATCHING and is ported in `boot.rs`):
//!
//! | Address | Notes |
//! |---|---|
//! | `func_init_80220900` | Inside `1A30.c` (init +0x1A30..0x1EA0). |
//! | `func_init_80220998` | Inside `1A30.c`. |
//! | `func_init_80220A50` | Inside `1A30.c`. |
//! | `func_init_80220B5C` | Inside `1A30.c`. |
//!
//! They cannot be `mips_to_c`'d from this checkout: the
//! `asm/nonmatchings/init/1A30/` sources are absent from the
//! SlaveOfIDO/blastcorps checkout (commit 482714c), and none of
//! the four is called from any decompiled C in `init/` or
//! `game/src` — the decompiled `func_init_80220730` calls only
//! `func_init_80220360` (rarezip), `osInitialize`,
//! `osPiRawStartDma`, `osPiGetStatus`, `osSyncPrintf` and
//! `MainJump`. They are therefore NOT on the boot path: the boot
//! in `boot.rs` is complete without them. If the asm appears in a
//! later decomp checkout, convert them then; until then they are
//! recorded here, not invented.
//!
//! What IS recoverable and IS ported here: the debug-argument
//! parser `func_hd_code_80270AE0` (`game/src/hd_code/2B3F0.c`),
//! which MainJump runs over the 16 words read from 0xFFB000.

/// Debug flags set by `func_hd_code_80270AE0`'s argument parser.
pub struct DebugFlags {
    /// `-d`: prevents the double start of Thread3 in Thread1.
    pub no_double_thread3: bool,
    /// `-v`: unused flag.
    pub verbose: bool,
    /// `-s`: unused flag.
    pub flag_s: bool,
    /// `-j`: unused flag.
    pub flag_j: bool,
    /// `-m`: unused flag.
    pub flag_m: bool,
    /// `-l`: sets D_hd_code_802FA264.
    pub flag_l: bool,
    /// `-c`: sets D_hd_code_802FA268.
    pub flag_c: bool,
    /// `-C`: sets D_hd_code_802FA26C and D_hd_code_802FA268.
    pub flag_cap_c: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for DebugFlags {
    fn clone(&self) -> Self {
        Self {
            no_double_thread3: self.no_double_thread3.clone(),
            verbose: self.verbose.clone(),
            flag_s: self.flag_s.clone(),
            flag_j: self.flag_j.clone(),
            flag_m: self.flag_m.clone(),
            flag_l: self.flag_l.clone(),
            flag_c: self.flag_c.clone(),
            flag_cap_c: self.flag_cap_c.clone(),
        }
    }
}
impl Copy for DebugFlags {}
impl core::fmt::Debug for DebugFlags {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DebugFlags")
            .field("no_double_thread3", &self.no_double_thread3)
            .field("verbose", &self.verbose)
            .field("flag_s", &self.flag_s)
            .field("flag_j", &self.flag_j)
            .field("flag_m", &self.flag_m)
            .field("flag_l", &self.flag_l)
            .field("flag_c", &self.flag_c)
            .field("flag_cap_c", &self.flag_cap_c)
            .finish()
    }
}
impl PartialEq for DebugFlags {
    fn eq(&self, other: &Self) -> bool {
        self.no_double_thread3 == other.no_double_thread3 && self.verbose == other.verbose && self.flag_s == other.flag_s && self.flag_j == other.flag_j && self.flag_m == other.flag_m && self.flag_l == other.flag_l && self.flag_c == other.flag_c && self.flag_cap_c == other.flag_cap_c
    }
}
impl Eq for DebugFlags {}
impl Default for DebugFlags {
    fn default() -> Self {
        Self {
            no_double_thread3: Default::default(),
            verbose: Default::default(),
            flag_s: Default::default(),
            flag_j: Default::default(),
            flag_m: Default::default(),
            flag_l: Default::default(),
            flag_c: Default::default(),
            flag_cap_c: Default::default(),
        }
    }
}

impl DebugFlags {
    /// Parse the argument bytes exactly like `func_hd_code_80270AE0`:
    /// split on spaces (spaces are overwritten with NUL in the
    /// original), then consume leading `-x` tokens while the first
    /// token starts with `-`. Stops at the first non-flag token.
    /// Returns the flags; the remaining tokens are the game's
    /// arguments (unused by the boot path).
    pub fn parse(args: &[u8]) -> DebugFlags {
        let mut flags = DebugFlags::default();
        let mut i = 0usize;
        // Skip leading spaces.
        while i < args.len() && args[i] == b' ' {
            i += 1;
        }
        while i + 1 < args.len() && args[i] == b'-' {
            let option = args[i + 1];
            if option == b'd' {
                flags.no_double_thread3 = true;
            } else if option == b'v' {
                flags.verbose = true;
            } else if option == b's' {
                flags.flag_s = true;
            } else if option == b'j' {
                flags.flag_j = true;
            } else if option == b'm' {
                flags.flag_m = true;
            } else if option == b'l' {
                flags.flag_l = true;
            } else if option == b'c' {
                flags.flag_c = true;
            } else if option == b'C' {
                flags.flag_cap_c = true;
                flags.flag_c = true;
            } else {
                break;
            }
            i += 2;
            // Skip the rest of this token, then spaces, to the next.
            while i < args.len() && args[i] != b' ' && args[i] != 0 {
                i += 1;
            }
            while i < args.len() && (args[i] == b' ' || args[i] == 0) {
                i += 1;
            }
            if i >= args.len() || args[i] != b'-' {
                break;
            }
        }
        flags
    }
}

/// The 16 words MainJump reads from 0xFFB000, as bytes. Retail
/// leaves no debug arguments there, so the port models them as
/// zero (all debug flags off). The parse above runs over these
/// bytes in `boot.rs`'s MainJump stage.
pub const RETAIL_BOOT_ARGS: [u8; 64] = [0; 64];

