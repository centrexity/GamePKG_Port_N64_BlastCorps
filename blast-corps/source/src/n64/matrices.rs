//! Per-frame runtime matrices the game computes in `hd.c`.
//!
//! Two compositions are fully grounded in decomp C and implemented
//! here as pure functions:
//!
//! 1. Shadow matrices — `func_hd_code_8024E4F4` (`hd.c:2722`). One
//!    matrix per active shadow, written to
//!    `FrameContext.unk2C0[i]` (the shadow display list then
//!    `gSPMatrix`s it in). Composition (row-vector convention,
//!    `guMtxCatF(a, b) = a * b`):
//!    `yaw * pitch * roll * translate`, where yaw is the shadow
//!    `unk101E` angle (negated, around Y), pitch is `unk101C`
//!    (around X), roll is `unk1020` (around Z), and the translation
//!    is the shadow position `unk1004/1008/100C >> 5`. Angles are
//!    s16 units of `360/4096` degrees. When the shadow belongs to
//!    the current vehicle and `D_hd_code_803ED40D == 0x65`, an
//!    extra Y rotation (`D_hd_code_80364440`, same units) is
//!    pre-multiplied. The shadow quad vertices are
//!    `(+/-unk1018, +/-unk101A)` (the "2D x/y" half-extents) with
//!    colour `(0xA, 0xA, 0xA, 0x8C)`; the chopper shadow
//!    (`8024F520`) uses the same composition with a single Y align.
//!
//! 2. Squash/tilt matrices — `func_hd_code_802502EC` (`hd.c:3011`).
//!    `unk1500 = T(-p) * S(s) * R_y(angle) * T(p)` about the
//!    vehicle position `p` (`D_hd_code_803643E0/E4/E8 >> 5`),
//!    with uniform scale `s = D_hd_code_80364ABC` and yaw
//!    `angle = D_hd_code_80364AB4` (degrees, passed raw to
//!    `guAlignF`); `unk1540` is the same composition about the
//!    shadow position. `8024FC2C` loads `unk1500` as the modelview
//!    for the current vehicle when `803643D6 != 0` and the type
//!    matches.
//!
//! NOT recovered (documented, not implemented):
//! - Segment-10 level matrices: the level display list has 24
//!   `G_MTX` commands referencing segment 10 at offsets 0, 64,
//!   ... 384 — 7 matrices. The master frame builder
//!   (`8024C414`) points segment 0x0A at `D_hd_code_803F7820`
//!   (frame 0) or `803F7824` (frame 1); those buffers are written
//!   by GLOBAL_ASM code (the pointers are declared in
//!   `77E20.c:71-72`), so their per-frame contents are not
//!   recoverable from C. The engine keeps segment 10 as identity.
//! - Segment-7 vehicle per-part matrices: `VehicleSlot.unk4`
//!   (even frames) / `unk8` (odd frames) are `Mtx**` arrays the
//!   vehicle display list consumes per part (`8024FC2C`); they are
//!   also filled by GLOBAL_ASM. The engine keeps segment 7 as
//!   identity and renders each vehicle as a rigid body.

use crate::n64::gu;

/// s16 angle units (1 unit = 360/4096 degrees) -> degrees.
pub fn angle_units_to_degrees(units: i16) -> f32 {
    units as f32 * 360.0 / 4096.0
}

/// Shadow matrix: `8024E4F4` (`hd.c:2722`).
/// `pos` is the shadow position in world units (already >> 5);
/// `yaw_units`/`pitch_units`/`roll_units` are the `unk101E` /
/// `unk101C` / `unk1020` s16 angles; `extra_yaw_deg` is the
/// `80364440` Y rotation (degrees) applied only for the current
/// vehicle shadow when `803ED40D == 0x65` (pass `None` otherwise).
pub fn shadow_matrix(
    pos: [f32; 3],
    yaw_units: i16,
    pitch_units: i16,
    roll_units: i16,
    extra_yaw_deg: Option<f32>,
) -> [[f32; 4]; 4] {
    let mut m = gu::rotate_f(-angle_units_to_degrees(yaw_units), [0.0, 1.0, 0.0]);
    if let Some(extra) = extra_yaw_deg {
        m = gu::mtx_cat(&gu::rotate_f(extra, [0.0, 1.0, 0.0]), &m);
    }
    let pitch = gu::rotate_f(angle_units_to_degrees(pitch_units), [1.0, 0.0, 0.0]);
    m = gu::mtx_cat(&m, &pitch);
    let roll = gu::rotate_f(angle_units_to_degrees(roll_units), [0.0, 0.0, 1.0]);
    m = gu::mtx_cat(&m, &roll);
    let translate = gu::translate_f(pos[0], pos[1], pos[2]);
    gu::mtx_cat(&m, &translate)
}

/// Squash/tilt matrix: `802502EC` (`hd.c:3011`).
/// `about` is the point the scale + yaw are applied about
/// (vehicle position, or the shadow position for `unk1540`);
/// `scale` is the uniform `80364ABC` factor; `yaw_deg` is the
/// `80364AB4` yaw in degrees.
pub fn squash_matrix(about: [f32; 3], scale: f32, yaw_deg: f32) -> [[f32; 4]; 4] {
    let back = gu::translate_f(-about[0], -about[1], -about[2]);
    let s = gu::scale_f(scale, scale, scale);
    let mut m = gu::mtx_cat(&back, &s);
    let r = gu::rotate_f(yaw_deg, [0.0, 1.0, 0.0]);
    m = gu::mtx_cat(&m, &r);
    let fwd = gu::translate_f(about[0], about[1], about[2]);
    gu::mtx_cat(&m, &fwd)
}

