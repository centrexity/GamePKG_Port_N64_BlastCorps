//! The six remaining `hd_front_end/E5FA0.c` GLOBAL_ASM functions.
//!
//! They cannot be `mips_to_c`'d from this checkout: the
//! `asm/nonmatchings/hd_front_end/E5FA0/` sources are absent from
//! the SlaveOfIDO/blastcorps checkout (commit 482714c). What the
//! decompiled callers DO show is recorded below — signatures,
//! call sites, and argument shapes — so Phase 2 (front end) can
//! convert them the moment the asm is available. Nothing here is
//! an invented implementation: there are no bodies, only the
//! evidence table.
//!
//! What the call sites show (all in `game/src/hd_front_end/`):
//! - `D8D10.c` (`func_hd_front_end_801F55D8`, the intro-logo
//!   setup): loads model `0x96` (150) into a heap model pointer
//!   plus two frame-matrix slots and two display-list slots,
//!   translates/scales the model matrices (150, -45, 0; scale
//!   1.5), builds the per-frame matrices, then runs the two
//!   per-part calls with index 1 and 2.
//! - `D8D10.c` (`func_hd_front_end_801F51C8`, per-frame intro
//!   render): interpolates between the two frame matrices into a
//!   0x300-byte scratch buffer, advances a rotation angle by 3
//!   degrees per frame (`D_hd_front_end_80218730 += 3`,
//!   `guAlign(..., angle % 360, 0, 1, 0)`), and issues the
//!   display lists.
//! - `CAEA0.c:170` calls `func_hd_front_end_80202380` with one
//!   s32 during menu setup; `CAEA0.c:355` calls
//!   `func_hd_front_end_802025D0` with a (u8, u32) pair per menu
//!   item.
//!
//! The 0x300-byte scratch buffer (`D_hd_front_end_80218430`) is
//! the shared matrix workspace for the intro-logo model; the
//! `f32 0.0` argument to `802022EC` and the (1, 0, 0) / (2, 0, 0)
//! triples are per-part select/setup values, not yet decoded.
//!
//! These functions are intro/menu RENDER helpers. They are not on
//! the boot path: the boot reaches the front-end entry
//! (`func_hd_front_end_801F57B0`) without calling any of them.

/// One remaining E5FA0 function: its VRAM address, its signature
/// as the callers declare it, and where it is called from.
pub struct E5fa0Function {
    pub address: u32,
    pub signature: &'static str,
    pub callers: &'static str,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for E5fa0Function {
    fn clone(&self) -> Self {
        Self {
            address: self.address.clone(),
            signature: self.signature,
            callers: self.callers,
        }
    }
}
impl Copy for E5fa0Function {}
impl core::fmt::Debug for E5fa0Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("E5fa0Function")
            .field("address", &self.address)
            .field("signature", &self.signature)
            .field("callers", &self.callers)
            .finish()
    }
}
impl PartialEq for E5fa0Function {
    fn eq(&self, other: &Self) -> bool {
        self.address == other.address && self.signature == other.signature && self.callers == other.callers
    }
}
impl Eq for E5fa0Function {}

/// The six functions, in address order.
pub const E5FA0_FUNCTIONS: [E5fa0Function; 6] = [
    E5fa0Function {
        address: 0x8020_2100,
        signature: "func_hd_front_end_80202100(s32 model_id, u8** model_ptr, s32* matrices, s32* display_lists)",
        callers: "D8D10.c:132 (model 0x96), CAEA0.c:71",
    },
    E5fa0Function {
        address: 0x8020_21FC,
        signature: "func_hd_front_end_802021FC(u8 (*scratch)[0x300], s32 matrix_a, s32 matrix_b)",
        callers: "D8D10.c:109, D8D10.c:132 area (per-frame matrix interpolation)",
    },
    E5fa0Function {
        address: 0x8020_2270,
        signature: "func_hd_front_end_80202270(u8* model_ptr, s32* matrices, u8 (*scratch)[0x300])",
        callers: "D8D10.c:135 (intro-logo matrix build)",
    },
    E5fa0Function {
        address: 0x8020_22EC,
        signature: "func_hd_front_end_802022EC(u8 (*scratch)[0x300], s32 part, s32 a, s32 b, f32 c, s32 d, s32 e)",
        callers: "D8D10.c:136-137 (parts 1 and 2)",
    },
    E5fa0Function {
        address: 0x8020_2380,
        signature: "func_hd_front_end_80202380(s32 value)",
        callers: "CAEA0.c:170 (menu setup)",
    },
    E5fa0Function {
        address: 0x8020_25D0,
        signature: "func_hd_front_end_802025D0(u8 item, u32 value)",
        callers: "CAEA0.c:355 (per menu item)",
    },
];

