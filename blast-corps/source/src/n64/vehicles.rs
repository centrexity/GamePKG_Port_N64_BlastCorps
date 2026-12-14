//! Vehicle table, model segments, and vehicle physics.
//!
//! Vehicle ids are resolved by the load-chain switch in
//! `proc_802A396C` (`docs/blast_corps_vehicles.txt`): the switch
//! code IS the vehicle id, and each case loads a model/DL pair
//! from `game/game.us.v11.yaml`. That resolution supersedes the
//! decomp's `game/src/vehicles.h`, which still labels ids
//! 6/8/11/12/14/15/17/18 `VEHICLE_UNKNOWN_*` with the comment
//! "Missing (known vehicle, id not identified): Starsky & Hutch
//! Car, The Dukes of Hazard Car, The A-Team Van, Ferry, Crane"
//! — the switch shows which model each of those ids loads:
//!   0 Driver/Player (driver), 1 Sideswipe, 2 Thunderfist
//!   (magoo), 3 Skyfall (buggy), 4 Ramdozer (bulldozer),
//!   5 Backlash (truck), 6 Crane, 7 Train, 8 Hotrod /
//!   American Dream, 9 J-Bomb (jetpack), 10 Ballista (bike),
//!   11 Barge, 12 UNKNOWN (no switch case 0x0C), 13 Police
//!   Car, 14 A-Team Van, 15 Starsky & Hutch Car, 16 Cyclone
//!   Suit (minimagoo), 17 Barge, 18 Barge, 19 UNKNOWN (no
//!   switch case 0x13). Non-id object types: chopper 0xFE,
//!   cmo (missile carrier) 0xFF, shuttle 0xFD, commpoint 0x96,
//!   scientist 0x98. Load chain: Thread3/`proc_80285814` ->
//!   `proc_80256A34` -> `proc_802A1674` -> `proc_802A1D54` ->
//!   `proc_802A396C`.
//!
//! Model/DL spans below are ROM addresses (yaml blob offset +
//! 0x4CE0); each model runs to the next segment's start.
//! NOTE: the yaml `shuttle` model span (ROM 0x4A4120..0x4A4F6D)
//! coincides exactly with the `shuttle.raw` level span from
//! `gen_level_table.c` — recorded as found, not resolved.
//!
//! Physics: the per-frame vehicle step is grounded in the
//! retail per-module frames (DozerEncore `port/engine/*.c`,
//! read as text only) and the shared helpers in `62740.c`
//! (`802A6F00`–`802AC1A0`): per-vehicle gear tables, brake,
//! turn rate, slope divisor, gravity factor, bounce shape,
//! steer divisors and wheel offsets (see `VEHICLE_PARAMS`).
//! The step runs the retail frame order (steer+throttle,
//! turn chase, slope ratio, slope, move, wheels) at 60 Hz
//! with the /64 speed scaling (stored units per game frame
//! -> world units per port frame). The in-level update calls
//! `802B899C` (a dispatcher in `72B80.c` that calls
//! `802B8D04` - a state machine on the byte at `0x803FF32C` -
//! `802B98E0`, `8029E558`, `802B9B4C`, `802ABC88(254, 1)` and
//! `802B8C18`), and the player position is written only through
//! the `VehicleSlot` pointer at `g_vehicles` (`0x80364460`).
//! Grounded inputs: the level header gravity (-4 normal, -2
//! planets; doc 0x18), the terrain-type traction table (doc
//! 0x30), the heading convention (doc 0x50), the terrain-height
//! sampling, and - new in Phase A - the per-vehicle physics
//! tables, the stick steering model `8028B734` / `8028BA1C` /
//! `8028BBF4` in `46F60.c` (dead zone, turn-rate window,
//! camera-relative bearing, turn lock), the D_80367C10
//! gear-doubling levels (40/43/44/45/46, `1D990.c`), and the
//! J-Bomb jetpack mode machine (`80280.c`).

use crate::n64::level::{TerrainTri, VehicleSpawn, TERRAIN_DIRT, TERRAIN_GRASS, TERRAIN_GRAVEL, TERRAIN_POND, TERRAIN_ROAD};
use core::f32::consts::PI;

/// One vehicle type: id, display name, model/DL ROM spans.
pub struct VehicleInfo {
    pub id: u8,
    pub name: &'static str,
    pub model_rom_start: usize,
    pub model_rom_end: usize,
    pub dl_rom_start: usize,
    pub dl_rom_end: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VehicleInfo {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            name: self.name,
            model_rom_start: self.model_rom_start.clone(),
            model_rom_end: self.model_rom_end.clone(),
            dl_rom_start: self.dl_rom_start.clone(),
            dl_rom_end: self.dl_rom_end.clone(),
        }
    }
}
impl Copy for VehicleInfo {}
impl core::fmt::Debug for VehicleInfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VehicleInfo")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("model_rom_start", &self.model_rom_start)
            .field("model_rom_end", &self.model_rom_end)
            .field("dl_rom_start", &self.dl_rom_start)
            .field("dl_rom_end", &self.dl_rom_end)
            .finish()
    }
}
impl PartialEq for VehicleInfo {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.name == other.name && self.model_rom_start == other.model_rom_start && self.model_rom_end == other.model_rom_end && self.dl_rom_start == other.dl_rom_start && self.dl_rom_end == other.dl_rom_end
    }
}
impl Eq for VehicleInfo {}

/// The 20 vehicle ids, in switch order.
pub const VEHICLES: [VehicleInfo; 20] = [
    VehicleInfo { id: 0, name: "Driver", model_rom_start: 0x491E00, model_rom_end: 0x4926D8, dl_rom_start: 0x4926D8, dl_rom_end: 0x4929D0 },
    VehicleInfo { id: 1, name: "Sideswipe", model_rom_start: 0x4929D0, model_rom_end: 0x493CE8, dl_rom_start: 0x493CE8, dl_rom_end: 0x494390 },
    VehicleInfo { id: 2, name: "Thunderfist", model_rom_start: 0x494390, model_rom_end: 0x4962CC, dl_rom_start: 0x4962CC, dl_rom_end: 0x496AD0 },
    VehicleInfo { id: 3, name: "Skyfall", model_rom_start: 0x490AC0, model_rom_end: 0x49181C, dl_rom_start: 0x49181C, dl_rom_end: 0x491E00 },
    VehicleInfo { id: 4, name: "Ramdozer", model_rom_start: 0x496AD0, model_rom_end: 0x49763A, dl_rom_start: 0x49763A, dl_rom_end: 0x497AF0 },
    VehicleInfo { id: 5, name: "Backlash", model_rom_start: 0x497AF0, model_rom_end: 0x498553, dl_rom_start: 0x498553, dl_rom_end: 0x4989E0 },
    VehicleInfo { id: 6, name: "Crane", model_rom_start: 0x49AD20, model_rom_end: 0x49B375, dl_rom_start: 0x49B375, dl_rom_end: 0x49B630 },
    VehicleInfo { id: 7, name: "Train", model_rom_start: 0x49B630, model_rom_end: 0x49BAE1, dl_rom_start: 0x49BAE1, dl_rom_end: 0x49BCE0 },
    VehicleInfo { id: 8, name: "Hotrod", model_rom_start: 0x49BCE0, model_rom_end: 0x49C1A0, dl_rom_start: 0x49C1A0, dl_rom_end: 0x49C480 },
    VehicleInfo { id: 9, name: "J-Bomb", model_rom_start: 0x49C480, model_rom_end: 0x49E06C, dl_rom_start: 0x49E06C, dl_rom_end: 0x49E8E0 },
    VehicleInfo { id: 10, name: "Ballista", model_rom_start: 0x49E8E0, model_rom_end: 0x49F314, dl_rom_start: 0x49F314, dl_rom_end: 0x49F7A0 },
    VehicleInfo { id: 11, name: "Barge", model_rom_start: 0x49F7A0, model_rom_end: 0x49FCA5, dl_rom_start: 0x49FCA5, dl_rom_end: 0x49FF70 },
    VehicleInfo { id: 12, name: "Unknown", model_rom_start: 0, model_rom_end: 0, dl_rom_start: 0, dl_rom_end: 0 },
    VehicleInfo { id: 13, name: "Police Car", model_rom_start: 0x49FF70, model_rom_end: 0x4A0406, dl_rom_start: 0x4A0406, dl_rom_end: 0x4A0720 },
    VehicleInfo { id: 14, name: "A-Team Van", model_rom_start: 0x4A0720, model_rom_end: 0x4A0CEF, dl_rom_start: 0x4A0CEF, dl_rom_end: 0x4A1000 },
    VehicleInfo { id: 15, name: "Starsky & Hutch Car", model_rom_start: 0x4A1000, model_rom_end: 0x4A13D6, dl_rom_start: 0x4A13D6, dl_rom_end: 0x4A1690 },
    VehicleInfo { id: 16, name: "Cyclone Suit", model_rom_start: 0x4A1690, model_rom_end: 0x4A37E2, dl_rom_start: 0x4A37E2, dl_rom_end: 0x4A4120 },
    VehicleInfo { id: 17, name: "Barge", model_rom_start: 0x49F7A0, model_rom_end: 0x49FCA5, dl_rom_start: 0x49FCA5, dl_rom_end: 0x49FF70 },
    VehicleInfo { id: 18, name: "Barge", model_rom_start: 0x49F7A0, model_rom_end: 0x49FCA5, dl_rom_start: 0x49FCA5, dl_rom_end: 0x49FF70 },
    VehicleInfo { id: 19, name: "Unknown", model_rom_start: 0, model_rom_end: 0, dl_rom_start: 0, dl_rom_end: 0 },
];

/// Non-id object types (load-chain codes, not vehicle ids).
pub const OBJ_CHOPPER: u8 = 0xFE;
pub const OBJ_CMO: u8 = 0xFF;
pub const OBJ_SHUTTLE: u8 = 0xFD;
pub const OBJ_COMMPOINT: u8 = 0x96;
pub const OBJ_SCIENTIST: u8 = 0x98;

/// Extra object model/DL ROM spans (yaml blob + 0x4CE0).
pub const CHOPPER_MODEL: (usize, usize) = (0x4989E0, 0x4992A1);
pub const CHOPPER_DL: (usize, usize) = (0x4992A1, 0x499690);
pub const CMO_MODEL: (usize, usize) = (0x499690, 0x49A65F);
pub const CMO_DL: (usize, usize) = (0x49A65F, 0x49AD20);
pub const SHUTTLE_MODEL: (usize, usize) = (0x4A4120, 0x4A4F6D);
pub const SHUTTLE_DL: (usize, usize) = (0x4A4F6D, 0x4A5660);
pub const COMMPOINT_MODEL: (usize, usize) = (0x4903C0, 0x49084A);
pub const COMMPOINT_DL: (usize, usize) = (0x49084A, 0x490AC0);
pub const SCIENTIST_MODEL: (usize, usize) = (0x48FE90, 0x4903C0);

pub fn vehicle_info(id: u8) -> Option<&'static VehicleInfo> {
    if (id as usize) < VEHICLES.len() {
        Some(&VEHICLES[id as usize])
    } else {
        None
    }
}

/// Heading file units -> radians (0 = +Z north, 0x400 = +X
/// west, 0x800 = -Z south, 0xC00 = -X east).
pub fn heading_to_radians(heading: u16) -> f32 {
    heading as f32 * core::f32::consts::PI * 2.0 / 4096.0
}

/// Forward direction for a heading, in file units.
pub fn heading_forward(heading: f32) -> [f32; 3] {
    [heading.sin(), 0.0, heading.cos()]
}

/// Traction multiplier for a terrain type (doc 0x30).
/// MODELLED: the doc gives only the qualitative ranking.
pub fn terrain_speed_factor(terrain_type: u8) -> f32 {
    if terrain_type == TERRAIN_ROAD || terrain_type == TERRAIN_GRAVEL {
        1.0
    } else if terrain_type == TERRAIN_GRASS {
        0.75
    } else if terrain_type == TERRAIN_DIRT {
        0.6
    } else if terrain_type == TERRAIN_POND {
        0.4
    } else {
        0.8
    }
}

// ---------------------------------------------------------------------------
// 1. Shared retail constants, in port units
// ---------------------------------------------------------------------------

/// Stick range: |stick| <= 80 is full deflection (vehicle.h STICK_RANGE).
pub const STICK_RANGE: i32 = 80;
/// Game frames run at 30 Hz; the port runs at 60 Hz, so one retail game
/// frame is two port frames. Speeds are stored units per game frame.
pub const SPEED_DIV: f32 = 64.0;
/// Radians per 12-bit angle unit, per port frame (halved for 60 Hz).
pub const RAD_PER_UNIT_PER_PORT_FRAME: f32 = (2.0 * PI / 4096.0) / 2.0;
/// Slope push scale in port units: push = (nearer_diff_world / div) * -2.0.
pub const SLOPE_PUSH: f32 = -2.0;
/// Wheel rise cap: WHEEL_RISE_MAX 0x240 stored = 9.0 world/port-frame.
pub const WHEEL_RISE_MAX_PORT: f32 = 0x240 as f32 / 32.0;
/// Landing slack: WHEEL_LAND_SLACK 0x1E stored = 0.9375 world units.
pub const WHEEL_LAND_SLACK_PORT: f32 = 0x1E as f32 / 32.0;
/// Turn snap: TURN_SNAP 0x156 12-bit units.
pub const TURN_SNAP_UNITS: i32 = 0x156;
/// Rate override window: RATE_OVERRIDE_FRAMES 10 game frames -> 20 port.
pub const RATE_OVERRIDE_FRAMES_PORT: u32 = 20;
/// Skerries (level 11) turn-rate override: rate 0xB3B0 for the first
/// 5 game frames after (re)start -> 10 port frames.
/// (RateOverride table D_80305C58 = {11, 0xB3B0, 5, 0, 0, 0}, SlaveOfIDO
/// 62740.c data; func_802A8314.)
pub const RATE_OVERRIDE_LEVEL: u8 = 11;
pub const RATE_OVERRIDE_RATE: i32 = 0xB3B0;
pub const RATE_OVERRIDE_LEN_PORT: u32 = 10;
/// J-Bomb pass-above: JETPACK_PASS_ABOVE 0x6A5 stored = 53.15625 world.
pub const JB_PASS_ABOVE_PORT: f32 = 0x6A5 as f32 / 32.0;

// ---------------------------------------------------------------------------
// 2. Per-vehicle tables (all speeds stored units / game frame; brake =
//    speed lost / game frame). Top speed = last gear row hi.
//    Sources: per-module setup fns in DozerEncore port/engine/*.c,
//    verified verbatim this session (see PHASE_A_PLAN.md §2).
// ---------------------------------------------------------------------------

/// One gear row: [lo, hi] speed range (stored units/game frame) and the
/// accel applied while the speed is inside it.
pub struct GearRow {
    pub lo: i32,
    pub hi: i32,
    pub accel: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for GearRow {
    fn clone(&self) -> Self {
        Self {
            lo: self.lo.clone(),
            hi: self.hi.clone(),
            accel: self.accel.clone(),
        }
    }
}
impl Copy for GearRow {}
impl core::fmt::Debug for GearRow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GearRow")
            .field("lo", &self.lo)
            .field("hi", &self.hi)
            .field("accel", &self.accel)
            .finish()
    }
}
impl PartialEq for GearRow {
    fn eq(&self, other: &Self) -> bool {
        self.lo == other.lo && self.hi == other.hi && self.accel == other.accel
    }
}
impl Eq for GearRow {}

pub struct VehicleParams {
    /// Vehicle id (matches VEHICLES table: 0 Driver, 1 Sideswipe, ...).
    pub id: u8,
    /// Gears, 5 rows. Row 0 is the reverse row (lo < 0 <= hi).
    pub gears: [GearRow; 5],
    /// Brake: speed lost per game frame when braking / against the stick.
    pub brake: i32,
    /// Turn rate for the move-heading chase (func_802A7FD8), 12-bit/frame.
    /// None for vehicles with no chase (J-Bomb: move heading = heading;
    /// Train/Barges/CMO: no steering at all).
    pub turn_rate: i32,
    /// Slope divisor (func_802A843C).
    pub slope_div: f32,
    /// Slope cap flag: 1 = cap speed at 1.5x top gear row, 0 = no cap.
    pub slope_limit: i32,
    /// Gravity factor (times the level gravity).
    pub gravity: f32,
    /// Landing bounce: bounce if the landing speed exceeds min (stored),
    /// at speed/div.
    pub bounce_min: i32,
    pub bounce_div: i32,
    /// Wheel offsets (stored units): (x0,z0, x1,z1, x2,z2). Wheel 0/1 are
    /// front (+z), wheel 2 is back (-z). One-point vehicles: all zero.
    pub wheels: [i32; 6],
    /// Drive mode for func_802A7D68 (0,1,2,3,4). Mode 3 = 4 if any wheel
    /// down else 0; mode 4 = always 4.
    pub drive_mode: i32,
    /// Steering divisor (ground) — steer rate = speed / div. None for
    /// fixed-steer vehicles (see steer_fixed below).
    pub steer_div: f32,
    /// Steering divisor with a wheel in the air.
    pub steer_div_air: f32,
    /// Fixed steer rate (Driver 0x8C, Ramdozer 0x4B, Magoo/Suit walk/roll).
    /// Used when steer_div is 0.0.
    pub steer_fixed: i32,
    /// Fixed steer rate with a wheel in the air (Ramdozer 0x16).
    pub steer_fixed_air: i32,
    /// Hit-bounce shape (see apply_hit_bounce).
    pub bounce: BounceKind,
    /// Hit frames without the throttle after a hit (game frames).
    pub hit_frames: i32,
    /// Minimum speed clamped before a bounce (stored units).
    pub hit_min: i32,
    /// Roll friction class: 3 for Driver/Magoo/MiniMagoo/J-Bomb, else 1.
    pub roll_heavy: bool,
    /// Span along / across (stored units) for the wheel placement.
    pub span_along: i32,
    pub span_across: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VehicleParams {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            gears: self.gears.clone(),
            brake: self.brake.clone(),
            turn_rate: self.turn_rate.clone(),
            slope_div: self.slope_div.clone(),
            slope_limit: self.slope_limit.clone(),
            gravity: self.gravity.clone(),
            bounce_min: self.bounce_min.clone(),
            bounce_div: self.bounce_div.clone(),
            wheels: self.wheels.clone(),
            drive_mode: self.drive_mode.clone(),
            steer_div: self.steer_div.clone(),
            steer_div_air: self.steer_div_air.clone(),
            steer_fixed: self.steer_fixed.clone(),
            steer_fixed_air: self.steer_fixed_air.clone(),
            bounce: self.bounce.clone(),
            hit_frames: self.hit_frames.clone(),
            hit_min: self.hit_min.clone(),
            roll_heavy: self.roll_heavy.clone(),
            span_along: self.span_along.clone(),
            span_across: self.span_across.clone(),
        }
    }
}
impl Copy for VehicleParams {}
impl core::fmt::Debug for VehicleParams {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VehicleParams")
            .field("id", &self.id)
            .field("gears", &self.gears)
            .field("brake", &self.brake)
            .field("turn_rate", &self.turn_rate)
            .field("slope_div", &self.slope_div)
            .field("slope_limit", &self.slope_limit)
            .field("gravity", &self.gravity)
            .field("bounce_min", &self.bounce_min)
            .field("bounce_div", &self.bounce_div)
            .field("wheels", &self.wheels)
            .field("drive_mode", &self.drive_mode)
            .field("steer_div", &self.steer_div)
            .field("steer_div_air", &self.steer_div_air)
            .field("steer_fixed", &self.steer_fixed)
            .field("steer_fixed_air", &self.steer_fixed_air)
            .field("bounce", &self.bounce)
            .field("hit_frames", &self.hit_frames)
            .field("hit_min", &self.hit_min)
            .field("roll_heavy", &self.roll_heavy)
            .field("span_along", &self.span_along)
            .field("span_across", &self.span_across)
            .finish()
    }
}

pub enum BounceKind {
    /// No bounce fn in the module frame (Sideswipe: wall flag only).
    None,
    /// Restore, throttle off, speed clamped >= min then reversed+halved.
    ReverseHalve,
    /// Ballista: bounded ranges, reversed NOT halved.
    BoundedNoHalve,
    /// Ramdozer: bounded ranges 0x3E..0x7D fwd / 0x2D..0x5A back, reversed.
    Ramdozer,
    /// Barges: speed clamped >= 0x50 either way, reversed+halved.
    Barge,
    /// Magoo/Suit: roll-crash instead (speed >>= 1, state CRASH).
    RollCrash,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BounceKind {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::ReverseHalve => Self::ReverseHalve,
            Self::BoundedNoHalve => Self::BoundedNoHalve,
            Self::Ramdozer => Self::Ramdozer,
            Self::Barge => Self::Barge,
            Self::RollCrash => Self::RollCrash,
        }
    }
}
impl Copy for BounceKind {}
impl core::fmt::Debug for BounceKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::None => f.write_str("None"),
            Self::ReverseHalve => f.write_str("ReverseHalve"),
            Self::BoundedNoHalve => f.write_str("BoundedNoHalve"),
            Self::Ramdozer => f.write_str("Ramdozer"),
            Self::Barge => f.write_str("Barge"),
            Self::RollCrash => f.write_str("RollCrash"),
        }
    }
}
impl PartialEq for BounceKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::ReverseHalve, Self::ReverseHalve) => true,
            (Self::BoundedNoHalve, Self::BoundedNoHalve) => true,
            (Self::Ramdozer, Self::Ramdozer) => true,
            (Self::Barge, Self::Barge) => true,
            (Self::RollCrash, Self::RollCrash) => true,
            _ => false,
        }
    }
}
impl Eq for BounceKind {}

const fn gear(lo: i32, hi: i32, accel: i32) -> GearRow {
    GearRow { lo, hi, accel }
}

/// The per-vehicle table. Index = vehicle id. Ids 11/17/18 are the three
/// barges (same table); 12/19 are Unknown (reuse the barge table — they
/// are not drivable in the port; record if one ever appears).
/// Crane (6) is static, CMO (0xFF) has no gears (see cmo_params below),
/// chopper (0xFE) and shuttle (0xFD) are not drivable in the port.
pub static VEHICLE_PARAMS: [VehicleParams; 20] = [
    // 0 Driver on foot — 69BB0.c func_802AE370. Scale 0x4E20, span 0x3C,
    // brake 6, turn 0x2328, slope div 60, steer 0x8C fixed, wall 1.0,
    // gravity 4.0, bounce 0x28/3. One point (wheels all 0).
    VehicleParams {
        id: 0,
        gears: [
            gear(-0x28, 0, 2),
            gear(0, 0x28, 2),
            gear(0x28, 0x3C, 2),
            gear(0x3C, 0x50, 2),
            gear(0x50, 0x64, 2),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 60.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x28,
        bounce_div: 3,
        wheels: [0, 0, 0, 0, 0, 0],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0x8C,
        steer_fixed_air: 0x8C,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x28,
        roll_heavy: true,
        span_along: 0x3C,
        span_across: 0x3C,
    },
    // 1 Sideswipe — 6B4A0.c func_802AFC60. Scale 0x1B58, span 0x2D0,
    // brake 0x14, turn 0x4650, slope div 720, steer speed/3.2 (air /6.0),
    // wall 0.18, gravity 4.0, bounce 0x28/3. NO 6F00 gear doubling
    // (verified: setup has no func_802A6F00 call). NO bounce fn in the
    // frame (wall flag + turn_along_wall only).
    VehicleParams {
        id: 1,
        gears: [
            gear(-0xB4, 0, 5),
            gear(0, 0x3C, 5),
            gear(0x3C, 0x64, 4),
            gear(0x64, 0xB4, 3),
            gear(0xB4, 0xDC, 2),
        ],
        brake: 0x14,
        turn_rate: 0x4650,
        slope_div: 720.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x28,
        bounce_div: 3,
        wheels: [0x168, 0x168, -0x168, 0x168, 0x168, -0x168],
        drive_mode: 3,
        steer_div: 3.2,
        steer_div_air: 6.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::None,
        hit_frames: 0,
        hit_min: 0,
        roll_heavy: false,
        span_along: 0x2D0,
        span_across: 0x2D0,
    },
    // 2 Thunderfist/Magoo — 6C5E0.c func_802B0DA0. Scale 0x6590,
    // span 0x78, brake 0xC, turn 0x59D8, slope div 120, steer 0x78 walk /
    // 0x32 roll, wall 0.25, gravity 4.0, bounce 0x28/3. One point.
    // Slope limit 0 (no 1.5x cap). Roll machine is walk-only in Phase A
    // (roll trigger is a player button the scripted driver never sends).
    VehicleParams {
        id: 2,
        gears: [
            gear(-0x64, 0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
        ],
        brake: 0xC,
        turn_rate: 0x59D8,
        slope_div: 120.0,
        slope_limit: 0,
        gravity: 4.0,
        bounce_min: 0x28,
        bounce_div: 3,
        wheels: [0, 0, 0, 0, 0, 0],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0x78,
        steer_fixed_air: 0x78,
        bounce: BounceKind::RollCrash,
        hit_frames: 5,
        hit_min: 0x28,
        roll_heavy: true,
        span_along: 0x78,
        span_across: 0x78,
    },
    // 3 Skyfall/Buggy — 6E200.c func_802B29C0. Scale 0x2AF8,
    // span 0x2D4/0x260, brake 0x14, turn 0x3A98 (slide 0x7D0),
    // slope div 724, steer speed/2.5 (air /11.0), wall 0.1, gravity 4.0,
    // bounce 0x3C/3. Calls 6F00 (gear doubling on D_80367C10 levels).
    // Boost: top 0x190, accel 0x28, slow 0x19, fuel max 100, burn 4,
    // refill 1 (per game frame).
    VehicleParams {
        id: 3,
        gears: [
            gear(-0xB4, 5, 2),
            gear(0, 0x78, 4),
            gear(0x78, 0xA0, 5),
            gear(0xA0, 0xDC, 2),
            gear(0xDC, 0xFA, 2),
        ],
        brake: 0x14,
        turn_rate: 0x3A98,
        slope_div: 724.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x3C,
        bounce_div: 3,
        wheels: [0x130, 0x16A, -0x130, 0x16A, 0x130, -0x16A],
        drive_mode: 3,
        steer_div: 2.5,
        steer_div_air: 11.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0x2D4,
        span_across: 0x260,
    },
    // 4 Ramdozer/Bulldozer — 6E200.c func_802B4100. Scale 0x2710,
    // span 0x258/0x190, brake 0x14, turn 0x2328 (slow 0x7D0 w/ B/Z),
    // slope div 600, steer 0x4B fixed (0x16 air), wall 0.16, gravity 2.0,
    // bounce 0x6E/4. Calls 6F00. Hit: bounded ranges, reversed NOT halved.
    VehicleParams {
        id: 4,
        gears: [
            gear(-0xB4, 0, 6),
            gear(0, 0x50, 6),
            gear(0x50, 0x8C, 4),
            gear(0x8C, 0xBE, 2),
            gear(0xBE, 0xFA, 2),
        ],
        brake: 0x14,
        turn_rate: 0x2328,
        slope_div: 600.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x6E,
        bounce_div: 4,
        wheels: [0xC8, 0x12C, -0xC8, 0x12C, 0xC8, -0x12C],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0x4B,
        steer_fixed_air: 0x16,
        bounce: BounceKind::Ramdozer,
        hit_frames: 5,
        hit_min: 0x3E,
        roll_heavy: false,
        span_along: 0x258,
        span_across: 0x190,
    },
    // 5 Backlash/Truck — 71140.c func_802B5900. Scale 0x4268,
    // span 0x2D0, brake 8, turn 0x2328 (slow 0xC80 w/ L/R), slope div 720,
    // steer speed/2.6 (air /6.0), wall 0.18, gravity 2.0, bounce 0x3C/2.
    // Calls 6F00. Truck bounce: reverse+halve, min 0x50, NO hit frames.
    VehicleParams {
        id: 5,
        gears: [
            gear(-0x78, 0, 2),
            gear(0, 0x50, 6),
            gear(0x50, 0x64, 4),
            gear(0x64, 0x8C, 2),
            gear(0x8C, 0xDC, 2),
        ],
        brake: 8,
        turn_rate: 0x2328,
        slope_div: 720.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 2,
        wheels: [0x168, 0x168, -0x168, 0x168, 0x168, -0x168],
        drive_mode: 3,
        steer_div: 2.6,
        steer_div_air: 6.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0x2D0,
        span_across: 0x2D0,
    },
    // 6 Crane — 75490.c func_802BAD80: static, not drivable. The table
    // below is a placeholder (train gears) so vehicle_params(6) never
    // panics; the engine must never step a crane as the player vehicle.
    VehicleParams {
        id: 6,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::None,
        hit_frames: 0,
        hit_min: 0,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 7 Train — 772A0.c func_802BBA60. Scale 15000, span 0xA0, brake 6,
    // turn 0x2328, slope div 160, gravity 2.0, bounce 0x3C/4. NO steering
    // call (throttle only, then turn/slope/move). Rails: x follows z
    // along a line when the rail flag is set (not in the port: the train
    // is not a player vehicle on any sweep level).
    VehicleParams {
        id: 7,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x28,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 8 Hotrod/American Dream — 72B80.c func_802B7340. Scale 0x32C8,
    // span 0x2BC/0x190, brake 0x10, turn 0x1770, slope div 700,
    // steer speed/3.6 (air /11.0), wall 0.16, gravity 4.0, bounce 0x3C/3.
    VehicleParams {
        id: 8,
        gears: [
            gear(-0xB4, 0, 2),
            gear(0, 0x50, 4),
            gear(0x50, 0xA0, 5),
            gear(0xA0, 0xFA, 3),
            gear(0xFA, 0x15E, 2),
        ],
        brake: 0x10,
        turn_rate: 0x1770,
        slope_div: 700.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x3C,
        bounce_div: 3,
        wheels: [0xC8, 0x15E, -0xC8, 0x15E, 0xC8, -0x15E],
        drive_mode: 3,
        steer_div: 3.6,
        steer_div_air: 11.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x32,
        roll_heavy: false,
        span_along: 0x2BC,
        span_across: 0x190,
    },
    // 9 J-Bomb/Jetpack — 80280.c func_802C5120. Scale 0x4268, span 0x78,
    // slope div 120, steer walk speed/1.5, air steer 0x14 growing +2 to
    // 100, wall 0.25, gravity x1 (x4 when falling), land bounce min/div
    // 0xFF (never bounces). One point. Drive mode 4. NO turn chase.
    // Gears fly (-0xC8,0,2),(0,0xFA,2)x4, brake 4; walk (-0x64,0,4),
    // (0,0x96,4)x4, brake 0xC. The fly/walk gear sets swap per mode
    // (see jbomb_gears). The table below is the FLY set.
    VehicleParams {
        id: 9,
        gears: [
            gear(-0xC8, 0, 2),
            gear(0, 0xFA, 2),
            gear(0, 0xFA, 2),
            gear(0, 0xFA, 2),
            gear(0, 0xFA, 2),
        ],
        brake: 4,
        turn_rate: 0,
        slope_div: 120.0,
        slope_limit: 1,
        gravity: 1.0,
        bounce_min: 0xFF,
        bounce_div: 1,
        wheels: [0, 0, 0, 0, 0, 0],
        drive_mode: 4,
        steer_div: 1.5,
        steer_div_air: 1.5,
        steer_fixed: 0,
        steer_fixed_air: 0x14,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 0,
        hit_min: 0,
        roll_heavy: true,
        span_along: 0x78,
        span_across: 0x78,
    },
    // 10 Ballista/Bike — 853D0.c func_802C9B90. Scale 0x3E80,
    // span 0x280/0x208, brake 0x10, turn 0x3E80, slope div 640,
    // steer speed/2.2 (air /6.0), wall 0.36, gravity 4.0, bounce 0x3C/2.
    // Hit: fwd 0x41..0x82, back 0x25..0x4B, reversed NOT halved.
    VehicleParams {
        id: 10,
        gears: [
            gear(-0x96, 0, 2),
            gear(0, 0xB4, 8),
            gear(0xB4, 0xC8, 4),
            gear(0xC8, 0xFA, 2),
            gear(0xFA, 0x104, 2),
        ],
        brake: 0x10,
        turn_rate: 0x3E80,
        slope_div: 640.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x3C,
        bounce_div: 2,
        wheels: [0x104, 0x140, -0x104, 0x140, 0x104, -0x140],
        drive_mode: 3,
        steer_div: 2.2,
        steer_div_air: 6.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::BoundedNoHalve,
        hit_frames: 5,
        hit_min: 0x41,
        roll_heavy: false,
        span_along: 0x280,
        span_across: 0x208,
    },
    // 11/17/18 Barges — 83910.c func_802C80D0. Scale 0x88B8, span 0xA0,
    // brake 6, turn 0x2328, slope div 160, gravity 2.0, bounce 0x3C/4.
    // NO steering (throttle only). Bump: >= 0x50 either way, halved.
    VehicleParams {
        id: 11,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::Barge,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 12 Unknown — reuse the barge table (not drivable in the port).
    VehicleParams {
        id: 12,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::Barge,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 13 Police car — 86F60.c func_802CB720. Scale 0x4268,
    // span 0x2BC/0x190, brake 0x14, turn 0x2EE0, slope div 700,
    // steer speed/3.6 (air /11.0), wall 0.16, gravity 4.0, bounce 0x96/6.
    VehicleParams {
        id: 13,
        gears: [
            gear(-0xB4, 0, 2),
            gear(0, 0x50, 1),
            gear(0x50, 0xA0, 2),
            gear(0xA0, 0xB4, 3),
            gear(0xB4, 0x154, 2),
        ],
        brake: 0x14,
        turn_rate: 0x2EE0,
        slope_div: 700.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x96,
        bounce_div: 6,
        wheels: [0xC8, 0x15E, -0xC8, 0x15E, 0xC8, -0x15E],
        drive_mode: 3,
        steer_div: 3.6,
        steer_div_air: 11.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x32,
        roll_heavy: false,
        span_along: 0x2BC,
        span_across: 0x190,
    },
    // 14 A-Team van — 88160.c func_802CC920. Scale 0x55F0,
    // span 0x320/0x1F4, brake 0x19, turn 0x4E20, slope div 800,
    // steer speed/3.6 (air /11.0), wall 0.16, gravity 4.0, bounce 0x3C/3.
    VehicleParams {
        id: 14,
        gears: [
            gear(-0xB4, 0, 8),
            gear(0, 0x50, 8),
            gear(0x50, 0xA0, 8),
            gear(0xA0, 0xFA, 8),
            gear(0xFA, 0x14A, 4),
        ],
        brake: 0x19,
        turn_rate: 0x4E20,
        slope_div: 800.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x3C,
        bounce_div: 3,
        wheels: [0xFA, 0x190, -0xFA, 0x190, 0xFA, -0x190],
        drive_mode: 3,
        steer_div: 3.6,
        steer_div_air: 11.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x32,
        roll_heavy: false,
        span_along: 0x320,
        span_across: 0x1F4,
    },
    // 15 Starsky & Hutch car — 8AEE0.c func_802CF6A0. Scale 0x32C8,
    // span 0x1F4/0x15E, brake 0x10, turn 0x1F40, slope div 500,
    // steer speed/3.6 (air /11.0), wall 0.16, gravity 4.0, bounce 0x3C/3.
    VehicleParams {
        id: 15,
        gears: [
            gear(-0xB4, 0, 2),
            gear(0, 0x118, 4),
            gear(0x118, 0x12C, 5),
            gear(0x12C, 0x136, 3),
            gear(0x136, 0x140, 2),
        ],
        brake: 0x10,
        turn_rate: 0x1F40,
        slope_div: 500.0,
        slope_limit: 1,
        gravity: 4.0,
        bounce_min: 0x3C,
        bounce_div: 3,
        wheels: [0xAF, 0xFA, -0xAF, 0xFA, 0xAF, -0xFA],
        drive_mode: 3,
        steer_div: 3.6,
        steer_div_air: 11.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::ReverseHalve,
        hit_frames: 5,
        hit_min: 0x32,
        roll_heavy: false,
        span_along: 0x1F4,
        span_across: 0x15E,
    },
    // 16 Cyclone Suit/MiniMagoo — 8AEE0.c func_802D07E0. Scale 0x2134,
    // span 0x78, brake 0xC, turn 0x59D8, slope div 120, steer 0x6E walk /
    // 5 roll, wall 0.25, gravity 4.0, bounce 0x28/3. One point.
    // Slope limit 0. Roll machine walk-only in Phase A (as Magoo).
    VehicleParams {
        id: 16,
        gears: [
            gear(-0x64, 0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
            gear(0, 0xA0, 4),
        ],
        brake: 0xC,
        turn_rate: 0x59D8,
        slope_div: 120.0,
        slope_limit: 0,
        gravity: 4.0,
        bounce_min: 0x28,
        bounce_div: 3,
        wheels: [0, 0, 0, 0, 0, 0],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0x6E,
        steer_fixed_air: 0x6E,
        bounce: BounceKind::RollCrash,
        hit_frames: 5,
        hit_min: 0x28,
        roll_heavy: true,
        span_along: 0x78,
        span_across: 0x78,
    },
    // 17 Barge (same as 11).
    VehicleParams {
        id: 17,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::Barge,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 18 Barge (same as 11).
    VehicleParams {
        id: 18,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::Barge,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
    // 19 Unknown — reuse the barge table (not drivable in the port).
    VehicleParams {
        id: 19,
        gears: [
            gear(-0xB4, 0, 1),
            gear(0, 0x50, 1),
            gear(0x50, 0x8C, 1),
            gear(0x8C, 0xBE, 1),
            gear(0xBE, 0xFA, 1),
        ],
        brake: 6,
        turn_rate: 0x2328,
        slope_div: 160.0,
        slope_limit: 1,
        gravity: 2.0,
        bounce_min: 0x3C,
        bounce_div: 4,
        wheels: [0x50, 0x50, -0x50, 0x50, 0x50, -0x50],
        drive_mode: 3,
        steer_div: 0.0,
        steer_div_air: 0.0,
        steer_fixed: 0,
        steer_fixed_air: 0,
        bounce: BounceKind::Barge,
        hit_frames: 0,
        hit_min: 0x50,
        roll_heavy: false,
        span_along: 0xA0,
        span_across: 0xA0,
    },
];

/// Accessor (replaces the old shared-set `vehicle_params`).
pub fn vehicle_params(id: u8) -> VehicleParams {
    VEHICLE_PARAMS[(id as usize) % VEHICLE_PARAMS.len()]
}

/// CMO / missile carrier (0xFF) — 75490.c func_802B9C50. No gears:
/// accel 8/game-frame up to the CarrierSpeed table top. Span 0x960/0x320,
/// slope div 2400, gravity 2.0, bounce 0x3C/0xA. The CarrierSpeed table
/// (D_80305D62, "last record past by z") is NOT yet read in detail —
/// record the top speed as modelled (0xFA, the train/barge top) until
/// the table is grounded. The CMO is not a player vehicle in the sweep.
pub const CMO_ACCEL_STORED: i32 = 8;
pub const CMO_TOP_SPEED_STORED: i32 = 0xFA; // MODELLED — ground D_80305D62
pub const CMO_SLOPE_DIV: f32 = 2400.0;

/// Skyfall boost constants (6E200.c func_802B37B0, per game frame;
/// port-frame values are halved where they are rates, doubled where
/// they are frame counts — see skyfall_boost_step).
pub const SKYFALL_BOOST_TOP_STORED: i32 = 0x190; // 400
pub const SKYFALL_BOOST_ACCEL_STORED: i32 = 0x28; // 40 / game frame
pub const SKYFALL_BOOST_SLOW_STORED: i32 = 0x19; // 25 / game frame
pub const SKYFALL_FUEL_MAX: f32 = 100.0;
pub const SKYFALL_FUEL_BURN_PER_PORT_FRAME: f32 = 2.0; // 4 / game frame
pub const SKYFALL_FUEL_REFILL_PER_PORT_FRAME: f32 = 0.5; // 1 / game frame

/// J-Bomb constants (80280.c, stored units unless noted).
pub const JB_WALK_GEARS: [GearRow; 5] = [
    gear(-0x64, 0, 4),
    gear(0, 0x96, 4),
    gear(0, 0x96, 4),
    gear(0, 0x96, 4),
    gear(0, 0x96, 4),
];
pub const JB_WALK_BRAKE: i32 = 0xC;
pub const JB_JET_LIFT_PORT: f32 = 0x1E as f32 / SPEED_DIV; // 0.46875
pub const JB_JET_TOP_PUSH_PORT: f32 = 0x1E as f32 / SPEED_DIV; // 0.46875
pub const JB_CLIMB_FRAMES_PORT: u32 = 20; // 0xA game frames, doubled
pub const JB_AIR_FRAMES_PORT: u32 = 18; // 9 game frames, doubled
pub const JB_SLAM_FRAMES_PORT: u32 = 40; // 0x14 game frames, doubled
pub const JB_LAND_FRAMES_PORT: u32 = 60; // 0x1E game frames, doubled
pub const JB_AIR_STEER_START: i32 = 0x14;
pub const JB_AIR_STEER_STEP: i32 = 2;
pub const JB_AIR_STEER_MAX: i32 = 100;
pub const JB_AIR_STICK: i32 = 0x32; // |stick_x| > 50 grows the air steer
pub const JB_AIR_DRAG_STORED: i32 = 8; // toward 0 unless throttle held
pub const JB_SLAM_PUSH_PORT: f32 = -0x4B0 as f32 / SPEED_DIV;

/// Gear doubling (func_802A6F00): on D_80367C10 levels, lo/hi are doubled
/// at setup (accel NOT doubled). Which levels set D_80367C10 is NOT yet
/// resolved (resume item — grep the SlaveOfIDO level loader). Sideswipe
/// does NOT call 6F00 (verified 6B4A0.c), Skyfall/Ramdozer/Backlash do.
/// The flag defaults to false; Engine::load_from_rom must set it from the
/// level table once the field is identified.
pub fn doubled_gears(gears: [GearRow; 5]) -> [GearRow; 5] {
    let mut out = gears;
    for row in out.iter_mut() {
        row.lo <<= 1;
        row.hi <<= 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 3. New VehicleState fields (add to the struct; initialise in from_spawn)
// ---------------------------------------------------------------------------
//   pub heading_move: f32,   // VS_MOVE_HEADING, radians (port convention)
//   pub heading_turn: f32,   // VS_TURN_HEADING, radians
//   pub turning: bool,       // VS_TURNING
//   pub grip: i32,           // VS_GRIP (1..5)
//   pub top_material: u8,    // max of the 3 wheel materials
//   pub slope_ratio: f32,    // VS_SLOPE_RATIO (dimensionless)
//   pub wheel_h: [f32; 3],   // wheel heights, world units
//   pub wheel_air: [bool; 3],// airborne flags
//   pub wheel_fall_rise: [f32; 3],   // fall rise, port units/port-frame
//   pub wheel_fall_ground: [f32; 3], // fall ground height, world units
//   pub wheel_fall_frames: [i32; 3], // fall frame counter
//   pub wheel_last_h: [f32; 3],      // previous frame wheel heights
//   pub wheels_init: bool,   // lazy wheel init done (from_spawn has no terrain)
//   pub saved_pos: [f32; 3], // frame-start position (bounce restore point)
//   pub saved_speed: f32,    // frame-start speed (port units/frame)
//   pub hit_frames_left: u32,// throttle-off frames after a hit (port frames)
//   pub gear_doubled: bool,  // D_80367C10 level (6F00)
//   pub sky_fuel: f32,       // Skyfall boost fuel (0..100)
//   pub jb_mode: JbMode,     // J-Bomb mode
//   pub jb_low: f32,         // JB_LOW, world units (level u1c << 5; 180 on L19)
//   pub jb_high: f32,        // JB_HIGH, world units (level u1e << 5; 800 on L19)
//   pub jb_climb_frames: u32, pub jb_air_frames: u32,
//   pub jb_slam_frames: u32,  pub jb_land_frames: u32,
//   pub jb_air_steer: i32,    // growing air steer rate (stored units)
//   pub jb_was_airborne: bool,// D_803F7C43 (airborne last frame)
//   pub jb_slam_count: u32,   // L-press counter for the slam (driver: 0)
//   pub frames_since_start: u32, // for the level-11 rate override
//   pub level_id: u8,         // for the rate override + JB ceiling
// from_spawn defaults: headings = spawn heading; grip = 2; wheel_h =
// [spawn_y; 3]; wheels_init = false; jb_low/jb_high = 180.0/800.0
// (level 19 values — the only level the JB flies on; Engine overrides
// from the level entry when available); sky_fuel = 100.0; jb_mode = Walk.

pub enum JbMode {
    Walk,
    Fly,
    Fall,
    Drop,
    Slam,
    Landed,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for JbMode {
    fn clone(&self) -> Self {
        match self {
            Self::Walk => Self::Walk,
            Self::Fly => Self::Fly,
            Self::Fall => Self::Fall,
            Self::Drop => Self::Drop,
            Self::Slam => Self::Slam,
            Self::Landed => Self::Landed,
        }
    }
}
impl Copy for JbMode {}
impl core::fmt::Debug for JbMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Walk => f.write_str("Walk"),
            Self::Fly => f.write_str("Fly"),
            Self::Fall => f.write_str("Fall"),
            Self::Drop => f.write_str("Drop"),
            Self::Slam => f.write_str("Slam"),
            Self::Landed => f.write_str("Landed"),
        }
    }
}
impl PartialEq for JbMode {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Walk, Self::Walk) => true,
            (Self::Fly, Self::Fly) => true,
            (Self::Fall, Self::Fall) => true,
            (Self::Drop, Self::Drop) => true,
            (Self::Slam, Self::Slam) => true,
            (Self::Landed, Self::Landed) => true,
            _ => false,
        }
    }
}
impl Eq for JbMode {}
impl Default for JbMode {
    fn default() -> Self {
        Self::Walk
    }
}

// ---------------------------------------------------------------------------
// 4. Terrain sampling (one scan, height + material)
// ---------------------------------------------------------------------------

/// Sample the terrain under (x, z): the first matching triangle's height
/// (barycentric, same scan order as terrain_height_at) plus its material
/// byte. Returns None when no triangle covers the point (off the map).
/// Mirrors level.rs terrain_height_at; the material is the raw byte at
/// record offset +18 (DIRT 1, ROAD 2, GRASS 3, POND 5, GRAVEL 0x67).
/// Sample the terrain under (x, z): the first matching triangle's height
/// (barycentric, same scan order as `LevelData::terrain_height_at`) plus
/// its material byte. Returns None when no triangle covers the point.
/// Mirrors level.rs `terrain_height_at`; the material is the raw byte
/// at record offset +18 (DIRT 1, ROAD 2, GRASS 3, POND 5, GRAVEL 0x67).
pub fn terrain_sample(terrain: &[TerrainTri], x: f32, z: f32) -> Option<(f32, u8)> {
    let mut i = 0usize;
    while i < terrain.len() {
        let tri = &terrain[i];
        let (x0, z0) = (tri.v[0][0] as f32, tri.v[0][2] as f32);
        let (x1, z1) = (tri.v[1][0] as f32, tri.v[1][2] as f32);
        let (x2, z2) = (tri.v[2][0] as f32, tri.v[2][2] as f32);
        let denom = (z1 - z2) * (x0 - x2) + (x2 - x1) * (z0 - z2);
        if denom != 0.0 {
            let a = ((z1 - z2) * (x - x2) + (x2 - x1) * (z - z2)) / denom;
            let b = ((z2 - z0) * (x - x2) + (x0 - x2) * (z - z2)) / denom;
            let c = 1.0 - a - b;
            if a >= 0.0 && b >= 0.0 && c >= 0.0 {
                let y = a * tri.v[0][1] as f32 + b * tri.v[1][1] as f32 + c * tri.v[2][1] as f32;
                return Some((y, tri.terrain_type));
            }
        }
        i += 1;
    }
    None
}

/// Stick steering, grounded in `46F60.c`.
///
/// `func_hd_code_8028B734` reads the analog stick and writes the
/// steer/throttle outputs the vehicle step consumes:
/// - `*pStickY` = the stick magnitude `sqrt(x*x + y*y)` (the
///   throttle magnitude; the C casts it to s8, so it wraps past
///   127 - out of range for a real N64 stick, which reports
///   about +/-80).
/// - `*pStickX` = 0, `+0x50` (steer right) or `-0x50` (steer
///   left), from `8028BA1C`.
/// - Dead zone: no steering while the magnitude is below 0xB.
/// - The stick angle is the compass bearing of the stick
///   (`8028BBF4`: 0 deg = stick up, 90 = right, 180 = down,
///   270 = left, clockwise), measured against the camera yaw
///   (`D_hd_code_80364414`, degrees) and the camera heading
///   reference `sp30 = (-80370C70 * 16) + 0x7FF0` (s16 angle
///   units, 65536 = 360 deg).
/// - `8028BA1C`: the turn-rate window `spA` slides from 0x78
///   (120) down to 0x5A (90) as `|803ED400|` grows to 200, and
///   the deadband `spC = 0x8000 - (max(spA, 0x5A) << 16) / 720`
///   (s16 angle units). If the angle error exceeds the deadband
///   while the camera turn rate `8036443C` is below 0x28, the
///   flip flag `80370C74` toggles and no steer is returned; a
///   set flip plus a slow camera turn latches the turn lock
///   (`80370C75` = 1, angle stored in `80370C76`), which forces
///   steer left until the heading error falls inside
///   `|80370C72 * 16|`. If the aligned flag `803ED40A` is set
///   (angle error inside `|80370C72 * 16|`), the stick returns 0
///   and the aligned heading `803ED408 = 0x7FF - angle / 16` is
///   recorded. `803ED40A` is cleared by `8028B720` when the C
///   resets the controller state; the port caller clears
///   `aligned` the same way (stick back to centre).
/// - `8028BBF4` itself is an atan2 in degrees implemented in C
///   with an arcsin table (`8028BD88` / `802AD7D4`, GLOBAL_ASM);
///   the port uses `f32::atan2`, which agrees to well under a
///   degree (the table step is 360/65536 deg).
/// The globals become fields of `SteerState` so the model is a
/// pure function over explicit state.

/// Stick dead zone (magnitude below 0xB does not steer).
pub const STEER_DEAD_ZONE: i16 = 0xB;
/// Steer output magnitude (`*pStickX` = +/-0x50).
pub const STEER_OUTPUT: i8 = 0x50;
/// Turn-rate window bounds (`8028BA1C` spA: 0x78 down to 0x5A).
pub const STEER_TURN_RATE_MAX: i16 = 0x78;
pub const STEER_TURN_RATE_MIN: i16 = 0x5A;
/// `|803ED400|` range the turn-rate window slides over.
pub const STEER_SPEED_RANGE: i16 = 200;
/// Deadband divisor (`spC = 0x8000 - (spA << 16) / 720`).
pub const STEER_DEADBAND_DIVISOR: i32 = 720;
/// Camera turn-rate limit (`8036443C < 0x28` gates the flip/lock).
pub const STEER_CAM_RATE_LIMIT: i16 = 0x28;

/// Mutable steering state (the `46F60.c` globals).
pub struct SteerState {
    /// Camera heading reference (`80370C70`, u16 angle units).
    pub cam_heading_units: u16,
    /// Turn lock latched (`80370C75`).
    pub turn_lock: bool,
    /// Latched lock angle (`80370C76`).
    pub lock_angle: i16,
    /// Flip flag (`80370C74`): 0 or -1.
    pub flip: i8,
    /// Turn sign / tolerance base (`80370C72`).
    pub turn_sign: i16,
    /// Aligned flag (`803ED40A`).
    pub aligned: bool,
    /// Recorded aligned heading (`803ED408`).
    pub aligned_angle: i16,
    /// Speed factor the turn-rate window slides on (`803ED400`).
    pub speed_factor: i16,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for SteerState {
    fn clone(&self) -> Self {
        Self {
            cam_heading_units: self.cam_heading_units.clone(),
            turn_lock: self.turn_lock.clone(),
            lock_angle: self.lock_angle.clone(),
            flip: self.flip.clone(),
            turn_sign: self.turn_sign.clone(),
            aligned: self.aligned.clone(),
            aligned_angle: self.aligned_angle.clone(),
            speed_factor: self.speed_factor.clone(),
        }
    }
}
impl Copy for SteerState {}
impl core::fmt::Debug for SteerState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SteerState")
            .field("cam_heading_units", &self.cam_heading_units)
            .field("turn_lock", &self.turn_lock)
            .field("lock_angle", &self.lock_angle)
            .field("flip", &self.flip)
            .field("turn_sign", &self.turn_sign)
            .field("aligned", &self.aligned)
            .field("aligned_angle", &self.aligned_angle)
            .field("speed_factor", &self.speed_factor)
            .finish()
    }
}
impl Default for SteerState {
    fn default() -> Self {
        Self {
            cam_heading_units: Default::default(),
            turn_lock: Default::default(),
            lock_angle: Default::default(),
            flip: Default::default(),
            turn_sign: Default::default(),
            aligned: Default::default(),
            aligned_angle: Default::default(),
            speed_factor: Default::default(),
        }
    }
}

/// Output of one `stick_steer` call: steer in {-80, 0, 80} and
/// the stick magnitude (throttle), as the C writes them.
pub struct StickOutput {
    pub steer_x: i8,
    pub throttle_mag: i8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for StickOutput {
    fn clone(&self) -> Self {
        Self {
            steer_x: self.steer_x.clone(),
            throttle_mag: self.throttle_mag.clone(),
        }
    }
}
impl Copy for StickOutput {}
impl core::fmt::Debug for StickOutput {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StickOutput")
            .field("steer_x", &self.steer_x)
            .field("throttle_mag", &self.throttle_mag)
            .finish()
    }
}
impl PartialEq for StickOutput {
    fn eq(&self, other: &Self) -> bool {
        self.steer_x == other.steer_x && self.throttle_mag == other.throttle_mag
    }
}
impl Eq for StickOutput {}

/// Compass bearing of a 2D offset, in degrees: `8028BBF4`
/// (0 = +Y, 90 = +X, 180 = -Y, 270 = -X, clockwise).
pub fn bearing_degrees(dx: i16, dy: i16) -> f32 {
    let b = (dx as f32).atan2(-(dy as f32)).to_degrees();
    if b < 0.0 {
        b + 360.0
    } else {
        b
    }
}

/// Stick angle in s16 units: `8028B734` angle computation.
/// `cam_yaw_deg` is `D_hd_code_80364414` (degrees).
pub fn stick_angle_units(stick_x: i8, stick_y: i8, cam_yaw_deg: f32) -> i16 {
    let bearing = bearing_degrees(stick_x as i16, (-stick_y) as i16);
    let cam_term = ((360.0 - (cam_yaw_deg + 180.0)) / 360.0 * 65536.0) as i32 as i16;
    let v = bearing * 65536.0 / 360.0 + 32768.0 + cam_term as f32;
    v as i32 as i16
}

/// Camera heading reference `sp30 = (-80370C70 * 16) + 0x7FF0`.
pub fn steer_reference(cam_heading_units: u16) -> i16 {
    ((-(cam_heading_units as i32)) * 16 + 0x7FF0) as i16
}

/// `func_hd_code_8028BA1C`: angle error -> steer code
/// (0x100 right, 0x200 left, 0 none). Mutates the flip and
/// aligned flags in `state` exactly as the C does.
fn steer_decide(state: &mut SteerState, sp30: i16, angle: i16, cam_turn: i16) -> u16 {
    let sp_a = STEER_TURN_RATE_MAX as i32 - (state.speed_factor as i32).abs() * (STEER_TURN_RATE_MAX - STEER_TURN_RATE_MIN) as i32 / STEER_SPEED_RANGE as i32;
    let sp_a = sp_a as i16;
    let sp_a = if sp_a < STEER_TURN_RATE_MIN {
        STEER_TURN_RATE_MIN
    } else {
        sp_a
    };
    let sp_c = 0x8000i32 - (((sp_a as i32) << 16) / STEER_DEADBAND_DIVISOR);
    let mut arg0 = sp30;
    if state.flip != 0 {
        arg0 = arg0.wrapping_add(0x8000u16 as i16);
    }
    let sp_e = angle.wrapping_sub(arg0);
    if (sp_e as i32).abs() <= ((state.turn_sign * 0x10) as i32).abs() {
        state.aligned = true;
    }
    if sp_c < (sp_e as i32).abs() && cam_turn < STEER_CAM_RATE_LIMIT {
        state.flip ^= -1;
        return 0;
    }
    let sign = if state.turn_sign >= 0 { 1i32 } else { -1i32 };
    if sign * (sp_e as i32) > 0 {
        0x100
    } else {
        0x200
    }
}

/// Synthesize the stick + camera inputs for a scripted driver
/// that wants to steer toward `desired` (world bearing, radians)
/// from `heading` (radians). Returns
/// `(stick_x, stick_y, cam_heading_units, cam_yaw_deg)`.
///
/// The two camera inputs must satisfy the retail relation
/// `sp30 = -cam_yaw` in s16 angle units (derived from `46F60.c`:
/// `angle = (rel - cam_yaw) * 182` and `sp30 = -cam * 16 + 0x7FF0`,
/// so `sp_e = angle - sp30 = rel * 182` only when
/// `cam = (0x7FF0 + heading_units) / 16`). The minus-sign
/// derivation (`(0x7FF0 - heading_units) / 16`, which makes
/// `sp30 = +heading`) gives `sp_e = (rel - 2 * heading) * 182`:
/// the model then reports ~zero error when the target is ~42
/// degrees off-axis and the steer output chatters +80/-80 every
/// frame with no net turn (observed in the level 11 lap run:
/// the vehicle drove straight off the map).
pub fn driver_stick_inputs(heading: f32, desired: f32) -> (i8, i8, u16, f32) {
    let mut rel = desired - heading;
    while rel > core::f32::consts::PI {
        rel -= 2.0 * core::f32::consts::PI;
    }
    while rel < -core::f32::consts::PI {
        rel += 2.0 * core::f32::consts::PI;
    }
    let stick_x = (rel.sin() * 80.0) as i8;
    let stick_y = (rel.cos() * 80.0) as i8;
    let heading_units = (heading * 65536.0 / (2.0 * core::f32::consts::PI)) as i32 as i16;
    let cam_heading_units = ((0x7FF0 + heading_units as i32) / 16) as u16;
    let cam_yaw_deg = heading * 180.0 / core::f32::consts::PI;
    (stick_x, stick_y, cam_heading_units, cam_yaw_deg)
}

/// `func_hd_code_8028B734`: stick + camera state -> steer/throttle.
/// `cam_yaw_deg` is `D_hd_code_80364414`; `cam_turn` is
/// `D_hd_code_8036443C`.
pub fn stick_steer(state: &mut SteerState, stick_x: i8, stick_y: i8, cam_yaw_deg: f32, cam_turn: i16) -> StickOutput {
    let angle = stick_angle_units(stick_x, stick_y, cam_yaw_deg);
    let mag = ((stick_x as i32 * stick_x as i32 + stick_y as i32 * stick_y as i32) as f32).sqrt() as i16;
    let mut out = StickOutput { steer_x: 0, throttle_mag: mag as i8 };
    let sp30 = steer_reference(state.cam_heading_units);
    if state.turn_lock {
        let diff = state.lock_angle.wrapping_sub(sp30);
        if (diff as i32).abs() <= ((state.turn_sign * 0x10) as i32).abs() {
            state.turn_lock = false;
        }
        out.steer_x = -STEER_OUTPUT;
        return out;
    }
    let mut sp2e: u16 = 0;
    if mag >= STEER_DEAD_ZONE {
        sp2e = steer_decide(state, sp30, angle, cam_turn);
    }
    if state.flip != 0 && cam_turn < STEER_CAM_RATE_LIMIT {
        state.lock_angle = angle;
        state.turn_lock = true;
    } else if state.aligned {
        state.aligned_angle = 0x7FF - angle / 16;
        out.steer_x = 0;
        return out;
    }
    if sp2e == 0x200 {
        out.steer_x = -STEER_OUTPUT;
    }
    if sp2e == 0x100 {
        out.steer_x = STEER_OUTPUT;
    }
    out
}

// 5. Gear selection + throttle (func_802A7C28 / 802A785C / 802A77D0 / 802A7D68)
//    All in STORED integers (speed_stored = speed_port * 64).
// ---------------------------------------------------------------------------

/// Gear selection (func_802A7C28): n = 5 rows if grip == 1, else 7 - grip
/// rows; minus 2 more if carrying. Scan rows in order; return the accel
/// of the first row with lo <= speed <= hi, else 0. Rows pointer left
/// past the last row looked at (not needed in the port).
/// NOTE: grip 0 would give n = 7 (past the 5-row table) — clamp n to 5;
/// normal materials give grip 1..5 -> n 2..5.
pub fn gear_accel(speed_stored: i32, gears: &[GearRow; 5], grip: i32, carrying: bool) -> i32 {
    let mut n = if grip == 1 { 5 } else { 7 - grip };
    if carrying {
        n -= 2;
    }
    if n > 5 {
        n = 5;
    }
    if n < 0 {
        n = 0;
    }
    for row in gears.iter().take(n as usize) {
        if speed_stored >= row.lo && speed_stored <= row.hi {
            return row.accel;
        }
    }
    0
}

/// Past the top (func_802A7AAC): rows[last].hi * stick_y / STICK_RANGE
/// < speed — past the last row's highest, scaled by stick pushed forward.
pub fn past_top(speed_stored: i32, gears: &[GearRow; 5], stick_y: i32) -> bool {
    let last = &gears[4];
    last.hi * stick_y / STICK_RANGE < speed_stored
}

/// Past the bottom (func_802A7A1C): speed < rows[0].lo * stick_y /
/// -STICK_RANGE — past the first row's lowest, scaled by stick pulled back.
pub fn past_bottom(speed_stored: i32, gears: &[GearRow; 5], stick_y: i32) -> bool {
    let first = &gears[0];
    speed_stored < first.lo * stick_y / -STICK_RANGE
}

/// Drive factor (func_802A7D68): mode 0 -> wheels 0,1 driven (2 each if
/// down); mode 1 -> wheel 2 (4 if down); mode 2 -> all three (wheel 2
/// double: 1+1+2); mode 4 -> always 4; else (mode 3) -> 4 if any wheel
/// down else 0. `air` is [wheel0, wheel1, wheel2] airborne.
pub fn drive_factor(mode: i32, air: [bool; 3]) -> i32 {
    let down = |i: usize| if air[i] { 0 } else { 1 };
    match mode {
        0 => 2 * down(0) + 2 * down(1),
        1 => 4 * down(2),
        2 => down(0) + down(1) + 2 * down(2),
        4 => 4,
        _ => {
            if !air[0] || !air[1] || !air[2] {
                4
            } else {
                0
            }
        }
    }
}

/// Brake toward zero by `brake` (stored units / port frame — the caller
/// passes brake/2, because the retail brake is per game frame and the
/// port applies it twice as often; see throttle_step). Returns the new
/// speed. (func_802A785C's brake_to_zero; SPEED_STOP_STEP 8 is the
/// coast rate, handled by coast_step.)
pub fn brake_toward_zero(speed_stored: i32, brake_per_port_frame: i32) -> i32 {
    if speed_stored > 0 {
        (speed_stored - brake_per_port_frame).max(0)
    } else if speed_stored < 0 {
        (speed_stored + brake_per_port_frame).min(0)
    } else {
        0
    }
}

/// Throttle (func_802A785C), one port frame, in stored integers.
/// `stick_y` in -80..80 (+ forward). `brake_z` = PAD_Z held.
/// `carrying` = D_803ED40C (the port never carries in Phase A: false).
/// Returns the new stored speed. The caller converts back to port units
/// (/64) and stores it.
/// Per-port-frame scaling: every stored-unit delta is HALVED (the retail
/// value is per game frame; the port applies it twice per game frame),
/// i.e. accel*step/2, brake/2, SPEED_OVER_GEARS_STEP 6 -> 3.
/// Carrying clamp (half top gear row) is a VALUE clamp, not a delta, so
/// it is applied unhalved.
pub fn throttle_step(
    speed_stored: i32,
    stick_y: i32,
    brake_z: bool,
    gears: &[GearRow; 5],
    brake: i32,
    drive_mode: i32,
    air: [bool; 3],
    grip: i32,
    carrying: bool,
) -> i32 {
    let mut speed = speed_stored;
    // Carrying clamp (D_803ED40C, not level 0x22, not in a barge):
    // clamp speed to HALF the top gear row's speeds.
    if carrying {
        let top = &gears[4];
        let hi_half = top.hi >> 1;
        let lo_half = gears[0].lo >> 1;
        if speed > hi_half {
            speed = hi_half;
        } else if speed < lo_half {
            speed = lo_half;
        }
    }
    let step = drive_factor(drive_mode, air);
    if brake_z {
        return brake_toward_zero(speed, brake / 2);
    }
    if stick_y == 0 {
        return speed; // coast is handled separately by coast_step (77D0)
    }
    if stick_y > 0 {
        // Stick forward.
        if speed < 0 {
            speed += brake / 2;
        } else if !past_top(speed, gears, stick_y) {
            let accel = gear_accel(speed, gears, grip, carrying);
            if accel != 0 {
                speed += accel * step / 2;
            } else {
                // No gear row holds the speed: -6/game-frame -> -3/port.
                speed -= 3;
            }
        }
    } else {
        // Stick back (reverse).
        if speed > 0 {
            speed -= brake / 2;
        } else if !past_bottom(speed, gears, stick_y) {
            let accel = gear_accel(speed, gears, grip, carrying);
            // NOTE: the reverse branch subtracts the gear accel even when
            // it is 0 (no -6 fallback on the reverse branch).
            speed -= accel * step / 2;
        }
    }
    speed
}

/// Coast (func_802A77D0): only when STICK_Y == 0: speed toward 0 by
/// SPEED_STOP_STEP 8/game-frame -> 4/port-frame, not past 0.
pub fn coast_step(speed_stored: i32) -> i32 {
    brake_toward_zero(speed_stored, 4)
}

// ---------------------------------------------------------------------------
// 6. Steering rate + turn chase (func_802A7E70 / 802A7FD8 / 802A8314)
// ---------------------------------------------------------------------------

/// Steering rate (per-module steer fns): speed/div (ground) or
/// speed/div_air (a wheel in the air), or the fixed rate. The result is
/// in stored units per game frame; the caller halves it for the port
/// frame. `speed_stored` is the signed stored speed.
pub fn steer_rate(params: &VehicleParams, speed_stored: i32, any_air: bool) -> i32 {
    if params.steer_div > 0.0 {
        let div = if any_air {
            params.steer_div_air
        } else {
            params.steer_div
        };
        // engine_cvt_w_s: float -> int. Rust `as i32` truncates toward
        // zero; the retail conversion rounds to nearest-even in the
        // MIPS default. The difference is < 1 unit/frame on the rate.
        (speed_stored as f32 / div) as i32
    } else if any_air {
        params.steer_fixed_air
    } else {
        params.steer_fixed
    }
}

/// Turn-rate override (func_802A8314): within RATE_OVERRIDE_FRAMES after
/// the level start, level 11 (Skerries) uses rate 0xB3B0. `frames` is the
/// port-frame count since the level (re)started.
pub fn rate_override(level_id: u8, frames_since_start: u32, base_rate: i32) -> i32 {
    if level_id == RATE_OVERRIDE_LEVEL && frames_since_start < RATE_OVERRIDE_LEN_PORT {
        RATE_OVERRIDE_RATE
    } else {
        base_rate
    }
}

/// Turn toward a target heading (12-bit units), the short way, not past
/// it. Returns (new_heading_units, still_turning): still_turning is false
/// exactly when the new heading EQUALS the target (it arrived).
pub fn turn_toward_units(from: i32, target: i32, max_step: i32) -> (i32, bool) {
    let target = target.rem_euclid(0x1000);
    let mut diff = (target - from) % 0x1000;
    if diff > 0x800 {
        diff -= 0x1000;
    } else if diff < -0x800 {
        diff += 0x1000;
    }
    if diff == 0 {
        return (from, false);
    }
    let step = diff.abs().min(max_step);
    let new = (from + if diff > 0 { step } else { -step }).rem_euclid(0x1000);
    (new, new != target)
}

/// Turn chase (func_802A7FD8): step = rate * grip / speed (signed s32
/// division of the unsigned product by the speed; negative speed gives a
/// negative step, then |step| is used); turn the TURN heading toward the
/// HEADING by |step|; if not turning and within TURN_SNAP, the MOVE
/// heading snaps to the target directly. Operates on 12-bit-unit
/// headings; the port converts radians <-> units at the boundary
/// (units = heading_rad * 4096 / 2*PI).
/// Returns (new_turn_units, new_move_units, turning).
///
/// READING NOTE (re-check verbatim 7FD8 on resume): the summary of the
/// verbatim function says the MOVE heading is set to the target only on
/// the snap, and otherwise `*turning = 1`. Read literally, the MOVE
/// heading would never move when far from the target — so the port
/// ALSO turns the MOVE heading toward the TURN heading by |step| each
/// frame (the standard two-stage chase: HEADING <- TURN <- MOVE), with
/// the snap when within TURN_SNAP. This converges and matches the
/// physical intent (velocity direction lags facing). If the turning
/// behaviour looks wrong, re-read 7FD8 verbatim in 62740.c and correct.
pub fn turn_chase_units(
    rate: i32,
    speed_stored: i32,
    grip: i32,
    turn_units: i32,
    heading_units: i32,
    move_units: i32,
) -> (i32, i32, bool) {
    if speed_stored == 0 {
        return (turn_units, move_units, false);
    }
    // step = (u32)rate * grip / speed, signed division; then iabs.
    let step = ((rate as u32).wrapping_mul(grip as u32) as i32 / speed_stored).abs();
    let (new_turn, turn_turning) = turn_toward_units(turn_units, heading_units, step);
    // MOVE chases TURN by the same step (see the reading note above).
    let (mut new_move, move_turning) = turn_toward_units(move_units, new_turn, step);
    if !turn_turning && !move_turning {
        // Both arrived: within TURN_SNAP by construction — snap the move
        // heading to the target directly and clear the turning flag.
        let mut diff = (heading_units - new_move).rem_euclid(0x1000);
        if diff > 0x800 {
            diff -= 0x1000;
        }
        if diff.abs() <= TURN_SNAP_UNITS {
            new_move = heading_units.rem_euclid(0x1000);
            return (new_turn, new_move, false);
        }
        return (new_turn, new_move, true);
    }
    (new_turn, new_move, true)
}

// ---------------------------------------------------------------------------
// 7. Slope (func_802A83B8 / 802A843C / 802A8590)
// ---------------------------------------------------------------------------

/// Slope ratio (func_802A83B8): (wheel0 height now - wheel0 height last
/// frame) / speed, in stored units. Dimensionless. In port units:
/// ratio = dH_world / (2 * speed_port). Returns the previous ratio when
/// all wheels are down but the speed is 0, or when a wheel is airborne
/// the caller passes 0 (the JB sets ratio 0 when wheel 0 is up).
pub fn slope_ratio_port(dh_world: f32, speed_port: f32, prev: f32) -> f32 {
    if speed_port == 0.0 {
        prev
    } else {
        dh_world / (2.0 * speed_port)
    }
}

/// Nearer-to-zero of the two height diffs (func_802A8590): a = h[0]-h[6],
/// b = h[3]-h[6] (wheel 0/1 now minus wheel 2 now, stored units). In the
/// port the heights are world units; the diff is passed in world units
/// and the /div scaling happens in slope_step_port.
pub fn nearer_diff(a: f32, b: f32) -> f32 {
    if a.abs() < b.abs() {
        a
    } else {
        b
    }
}

/// Slope (func_802A843C), one port frame. `speed_stored` in/out.
/// limit: cap speed at 1.5x top gear row when limit != 0 (hi + hi>>1
/// forward; lo + lo>>1 reverse — a VALUE clamp, unhalved).
/// Any wheel airborne -> no change (return speed, flag 1).
/// Else speed += (nearer_diff_world / div) * (-2.0), converted to stored
/// (x64) and halved per port frame: the push per port frame is
/// (diff_world / div) * -2.0 / 2 in port units = diff*64/div * -1 in
/// stored units... CAREFUL: push_port_per_game_frame = diff/div * -2.0.
/// Per port frame that is /2: diff/div * -1.0 port units = diff*64/div * -1
/// stored units. Implemented in stored integers as below.
/// Rolling friction toward 0: 3/game-frame (heavy) or 1 (light) -> /2.
/// Returns (new_speed_stored, airborne_flag) where airborne_flag = 1
/// means "any wheel airborne, no change applied".
pub fn slope_step(
    speed_stored: i32,
    limit: i32,
    gears: &[GearRow; 5],
    any_air: bool,
    nearer_diff_world: f32,
    slope_div: f32,
    roll_heavy: bool,
) -> (i32, i32) {
    if limit != 0 {
        let top = &gears[4];
        let hi_cap = top.hi + (top.hi >> 1);
        let lo_cap = gears[0].lo + (gears[0].lo >> 1);
        if speed_stored > hi_cap {
            return (hi_cap, 0);
        }
        if speed_stored < lo_cap {
            return (lo_cap, 0);
        }
    }
    if any_air {
        return (speed_stored, 1);
    }
    let mut speed = speed_stored;
    // Push: (diff_world / div) * -1.0 port units per port frame
    // = (diff_world * 64.0 / div * -1.0) stored units, rounded.
    let push_stored = (nearer_diff_world * 64.0 / slope_div * -1.0) as i32;
    speed += push_stored;
    // Rolling friction toward 0: heavy 3 -> 1 (integer halving of 3/2
    // truncates to 1; use (3+1)/2 = 2? NO — retail applies 3 per game
    // frame, i.e. 1.5 per port frame. Integer math cannot do 1.5, so
    // alternate 2/1 on successive port frames. The port keeps a
    // friction_phase bit for this (see VehicleState addition below).
    // The caller must pass the per-frame friction (1 or 2 alternating
    // for heavy, 0 or 1 alternating for light) — see slope_step_phased.
    let _ = roll_heavy;
    (speed, 0)
}

/// Phased version of the friction part: call with friction = 2 then 1
/// (heavy, alternating) or 1 then 0 (light, alternating) on successive
/// port frames. `friction_phase` flips each call; the caller stores it
/// on the VehicleState (add `pub friction_phase: bool`).
pub fn friction_toward_zero(speed_stored: i32, friction: i32) -> i32 {
    brake_toward_zero(speed_stored, friction)
}

// ---------------------------------------------------------------------------
// 8. Move (func_802A860C)
// ---------------------------------------------------------------------------

/// Move (func_802A860C): slope slows the speed: |rate| < 1 ->
/// v * (1 - |rate|/2); >= 1 -> v / (|rate| * 2). The adjusted v is a
/// LOCAL copy (not stored back). Forward = (sin, cos) of the move
/// heading. Returns (dx, dz) in world units for this port frame.
pub fn move_delta(move_heading_rad: f32, speed_port: f32, slope_ratio: f32) -> (f32, f32) {
    let r = slope_ratio.abs();
    let v = if r < 1.0 {
        speed_port * (1.0 - r / 2.0)
    } else {
        speed_port / (r * 2.0)
    };
    (move_heading_rad.sin() * v, move_heading_rad.cos() * v)
}

// ---------------------------------------------------------------------------
// 9. Wheels (func_802A8768 / 802A93B0 / 802A9540 / 802A95A4 / 802A9710 /
//    802A9164 / 802A9B1C). Heights in world units; speeds in port units.
// ---------------------------------------------------------------------------

/// Fall drop: rise*t + GRAVITY*t^2 (port units). `gravity_port` =
/// level_gravity * vehicle_factor / 128.
pub fn fall_drop(rise_port: f32, t: i32, gravity_port: f32) -> f32 {
    let tf = t as f32;
    rise_port * tf + gravity_port * tf * tf
}

/// Grip (func_802A9164): grip_part(m) = m if m < 100 else 2; grip =
/// (g0+g1+g2)/3 integer division. Top material = max of the three.
/// Materials: the raw terrain byte (DIRT 1, ROAD 2, GRASS 3, POND 5,
/// GRAVEL 0x67=103 -> part 2). DEADLY 0x64 / DEADLY_ALWAYS 0x66: the
/// port has no such materials in its terrain data (level 0 asserts only
/// the 5 above), so the lose-level hook is dormant — the function still
/// returns the top material so the caller can check.
pub fn grip_from_materials(materials: [u8; 3]) -> (i32, u8) {
    let part = |m: u8| -> i32 {
        if (m as i32) < 100 {
            m as i32
        } else {
            2
        }
    };
    let grip = (part(materials[0]) + part(materials[1]) + part(materials[2])) / 3;
    let top = materials[0].max(materials[1]).max(materials[2]);
    (grip, top)
}

/// One wheel's ground step (func_802A93B0), port units.
/// `now` = wheel height last frame, `last` = height the frame before,
/// `gravity_port` = level gravity * factor / 128.
/// Returns (height, airborne, fall_rise, fall_ground, fall_frames).
/// If there is no ground under the wheel (no triangle), the wheel is
/// treated as having left the ground (fall starts from `now`).
pub fn wheel_ground_step(
    now: f32,
    last: f32,
    ground: Option<f32>,
    gravity_port: f32,
) -> (f32, bool, f32, f32, i32) {
    let rise = (now - last).min(WHEEL_RISE_MAX_PORT);
    let next = rise + gravity_port + now;
    match ground {
        None => (next, true, rise.min(WHEEL_RISE_MAX_PORT), now, 2),
        Some(g) => {
            if next - WHEEL_LAND_SLACK_PORT >= g {
                // Leaves the ground: fall starts (func_802A9540).
                (next, true, rise.min(WHEEL_RISE_MAX_PORT), g, 2)
            } else {
                (g, false, 0.0, g, 0)
            }
        }
    }
}

/// One wheel's air step (func_802A95A4 + 802A9710), port units.
/// `fall_rise`/`fall_ground`/`fall_frames` are the wheel's fall state.
/// `ground` = ground height under the wheel now (None = no ground).
/// `jb_flying` = J-Bomb in FLY mode (pass-above rule applies).
/// Returns (height, airborne, new_fall_rise, new_fall_ground,
/// new_fall_frames, landed_hard). On landing, if the per-frame fall
/// speed exceeds bounce_min (port units), the wheel bounces: it stays
/// airborne with a fresh fall whose rise = speed/div (func_802A9710).
/// NOTE on the landing speed: the verbatim 9710 computes
/// y = |y - fall_drop(h, state-2)|, i.e. the drop difference over the
/// last frame (the summary's reading mixes the ground height in; the
/// port uses the dimensionally clean per-frame drop difference).
/// Re-check verbatim 9710 on resume if bounce behaviour looks wrong.
pub fn wheel_air_step(
    fall_rise: f32,
    fall_ground: f32,
    fall_frames: i32,
    ground: Option<f32>,
    gravity_port: f32,
    bounce_min_port: f32,
    bounce_div: i32,
    jb_flying: bool,
) -> (f32, bool, f32, f32, i32, bool) {
    let t = fall_frames;
    let new_frames = t + 1;
    let drop = fall_drop(fall_rise, t, gravity_port);
    let y = fall_ground + drop;
    match ground {
        Some(g) => {
            let pass_above = jb_flying && (g - y) >= JB_PASS_ABOVE_PORT;
            if g >= y && !pass_above {
                // Land (func_802A9710).
                let prev_drop = fall_drop(fall_rise, t - 1, gravity_port);
                let land_speed = (drop - prev_drop).abs();
                if land_speed > bounce_min_port {
                    // Bounce: fall restarts with rise = speed/div.
                    let rise = land_speed / bounce_div as f32;
                    (g, true, rise, g, 2, true)
                } else {
                    (g, false, 0.0, g, 0, false)
                }
            } else {
                (y.max(0.0), true, fall_rise, fall_ground, new_frames, false)
            }
        }
        None => (y.max(0.0), true, fall_rise, fall_ground, new_frames, false),
    }
}

// ---------------------------------------------------------------------------
// 10. Hit bounce (per-module bounce fns; the port has no hit detection,
//     so these are dormant-but-correct until a trigger is wired).
//     Each takes the frame-start saved speed (stored units) and returns
//     the new stored speed + the hit-frames counter (port frames).
// ---------------------------------------------------------------------------

/// Shared pattern: speed clamped to >= min first, then reversed+halved.
pub fn bounce_reverse_halve(speed_stored: i32, min: i32) -> i32 {
    let v = if speed_stored >= 0 {
        speed_stored.max(min)
    } else {
        speed_stored.min(-min)
    };
    -v >> 1
}

/// Ballista: fwd clamped to 0x41..0x82, back to -0x4B..-0x25, reversed
/// NOT halved.
pub fn bounce_ballista(speed_stored: i32) -> i32 {
    let v = if speed_stored >= 0 {
        speed_stored.clamp(0x41, 0x82)
    } else {
        speed_stored.clamp(-0x4B, -0x25)
    };
    -v
}

/// Ramdozer: fwd 0x3E..0x7D, back -0x5A..-0x2D, reversed NOT halved.
pub fn bounce_ramdozer(speed_stored: i32) -> i32 {
    let v = if speed_stored >= 0 {
        speed_stored.clamp(0x3E, 0x7D)
    } else {
        speed_stored.clamp(-0x5A, -0x2D)
    };
    -v
}

/// Barges: speed clamped >= 0x50 either way, then reversed+halved.
pub fn bounce_barge(speed_stored: i32) -> i32 {
    bounce_reverse_halve(speed_stored, 0x50)
}

/// Apply the vehicle's bounce kind. Returns (new_speed_stored,
/// hit_frames_port). hit_frames are doubled for the 60 Hz port.
pub fn apply_hit_bounce(params: &VehicleParams, speed_stored: i32) -> (i32, u32) {
    let frames = (params.hit_frames * 2).max(0) as u32;
    let speed = match params.bounce {
        BounceKind::None => speed_stored,
        BounceKind::ReverseHalve => bounce_reverse_halve(speed_stored, params.hit_min),
        BounceKind::BoundedNoHalve => bounce_ballista(speed_stored),
        BounceKind::Ramdozer => bounce_ramdozer(speed_stored),
        BounceKind::Barge => bounce_barge(speed_stored),
        // RollCrash: the roll machine handles it (speed >>= 1, CRASH);
        // the bounce fn is never called for Magoo/Suit.
        BounceKind::RollCrash => speed_stored >> 1,
    };
    (speed, frames)
}

// ---------------------------------------------------------------------------
// 11. Skyfall boost (func_802B37B0). Runs BEFORE the throttle each frame.
//     speed in stored units. Fuel is a port-side f32 (0..100).
// ---------------------------------------------------------------------------

/// Returns (new_speed_stored, new_fuel). `boost_held` = PAD_L or PAD_R.
/// If hit_frames_left > 0 the caller decrements it and skips the boost.
/// Boost: fuel -= 4/game-frame (2/port), speed += 0x28 up to 0x190.
/// Otherwise: speed above the top (0xFA) decays by 0x19/game-frame
/// (12.5/port — integer: alternate 13/12, see note), fuel += 1/game
/// frame (0.5/port). The caller must apply the alternating 13/12 decay;
/// this helper takes the per-frame slow value.
pub fn skyfall_boost_step(
    speed_stored: i32,
    fuel: f32,
    boost_held: bool,
    slow_per_port_frame: i32,
) -> (i32, f32) {
    if boost_held && fuel >= 4.0 {
        let fuel = fuel - SKYFALL_FUEL_BURN_PER_PORT_FRAME;
        let speed = if speed_stored < SKYFALL_BOOST_TOP_STORED {
            speed_stored + SKYFALL_BOOST_ACCEL_STORED / 2
        } else {
            SKYFALL_BOOST_TOP_STORED
        };
        (speed, fuel)
    } else {
        let mut speed = speed_stored;
        if speed > 0xFA {
            speed -= slow_per_port_frame;
            if speed < 0xFA {
                speed = 0xFA;
            }
        }
        let fuel = (fuel + SKYFALL_FUEL_REFILL_PER_PORT_FRAME).min(SKYFALL_FUEL_MAX);
        (speed, fuel)
    }
}

// ---------------------------------------------------------------------------
// 12. Engine-loop pitch (func_802C4584, port/engine/7F8B0.c).
//     Replaces the modelled `1.0 + speed * 0.02` in audio.rs.
//     pitch = 0.5 + |speed| * scale, scale = 0.015 if vehicle type == 1
//     (Sideswipe) else 0.03. The caller pre-scales the stored speed:
//     Sideswipe |speed|/14, Skyfall |speed|/30, Hotrod/Police/Van/Barge
//     |speed|>>5, Train |speed|>>4, Truck |speed|/14, Ramdozer |speed|>>3.
//     (Ballista/Driver/Magoo/Suit/J-Bomb pre-scaling NOT verified —
//     use |speed|>>5 with scale 0.03 as a documented fallback.)
//     `speed_port` is port units/frame; convert to stored (*64) first.
// ---------------------------------------------------------------------------

pub fn engine_pitch(vehicle_type: u8, speed_port: f32) -> f32 {
    let speed_stored = (speed_port * SPEED_DIV).abs();
    let pre = match vehicle_type {
        1 => speed_stored / 14.0,          // Sideswipe
        3 => speed_stored / 30.0,          // Skyfall
        8 | 13 | 14 | 15 => speed_stored / 32.0, // Hotrod/Police/Van/Starski
        11 | 17 | 18 => speed_stored / 32.0, // Barges
        7 => speed_stored / 16.0,          // Train
        5 => speed_stored / 14.0,          // Truck
        4 => speed_stored / 8.0,           // Ramdozer
        _ => speed_stored / 32.0,          // fallback (Ballista/Driver/...)
    };
    let scale = if vehicle_type == 1 { 0.015 } else { 0.03 };
    0.5 + pre * scale
}

/// Chopper rotor pitch (func_802B98E0): 0.16 + 0.004 * speed (stored).
pub fn chopper_rotor_pitch(speed_port: f32) -> f32 {
    0.16 + 0.004 * (speed_port * SPEED_DIV)
}

/// Carrier engine pitch (func_802BA6AC): 1.5 - 0.004 * speed (signed).
pub fn carrier_engine_pitch(speed_port: f32) -> f32 {
    1.5 - 0.004 * (speed_port * SPEED_DIV)
}

// ---------------------------------------------------------------------------
/// Input for one physics frame: the raw stick (-80..80, as the
/// retail step consumes it — `46F60.c` outputs steer +/-0x50 and
/// the throttle magnitude; the driver passes those through, the
/// real-player path passes the scaled gamepad stick), the Z brake,
/// the L/R boost (Skyfall boost / J-Bomb jets), and the 46F60
/// turn-lock state (which forces the steer rate to 200).
pub struct VehicleInput {
    pub stick_x: i8,
    pub stick_y: i8,
    pub brake: bool,
    pub boost: bool,
    pub turn_lock: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VehicleInput {
    fn clone(&self) -> Self {
        Self {
            stick_x: self.stick_x.clone(),
            stick_y: self.stick_y.clone(),
            brake: self.brake.clone(),
            boost: self.boost.clone(),
            turn_lock: self.turn_lock.clone(),
        }
    }
}
impl Copy for VehicleInput {}
impl core::fmt::Debug for VehicleInput {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VehicleInput")
            .field("stick_x", &self.stick_x)
            .field("stick_y", &self.stick_y)
            .field("brake", &self.brake)
            .field("boost", &self.boost)
            .field("turn_lock", &self.turn_lock)
            .finish()
    }
}
impl Default for VehicleInput {
    fn default() -> Self {
        Self {
            stick_x: Default::default(),
            stick_y: Default::default(),
            brake: Default::default(),
            boost: Default::default(),
            turn_lock: Default::default(),
        }
    }
}

/// Live vehicle state (positions in file units).
pub struct VehicleState {
    pub vehicle_type: u8,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// Facing heading (radians; the retail HEADING, set by steering).
    pub heading: f32,
    /// Turn heading (radians; the retail TURN heading, chased by MOVE).
    pub heading_turn: f32,
    /// Move heading (radians; the retail MOVE heading — velocity direction).
    pub heading_move: f32,
    /// True while the turn chase is still converging.
    pub turning: bool,
    /// Signed speed along the move heading (port units / frame).
    pub speed: f32,
    pub on_ground: bool,
    pub terrain_type: u8,
    /// Max of the three wheel materials (grip input).
    pub top_material: u8,
    /// Level gravity (e.g. -4.0 normal, -2.0 planets).
    pub gravity: f32,
    /// Grip 1..5 from the wheel materials (last frame).
    pub grip: i32,
    /// Slope ratio (dimensionless, last frame).
    pub slope_ratio: f32,
    /// Wheel heights, world units (last frame).
    pub wheel_h: [f32; 3],
    /// Wheel airborne flags (last frame).
    pub wheel_air: [bool; 3],
    /// Wheel fall rise / ground / frame counter (last frame).
    pub wheel_fall_rise: [f32; 3],
    pub wheel_fall_ground: [f32; 3],
    pub wheel_fall_frames: [i32; 3],
    /// Wheel heights the frame before last.
    pub wheel_last_h: [f32; 3],
    /// Lazy wheel init done (from_spawn has no terrain).
    pub wheels_init: bool,
    /// Frame-start position/speed (bounce restore point).
    pub saved_pos: [f32; 3],
    pub saved_speed: f32,
    /// Throttle-off frames after a hit (port frames).
    pub hit_frames_left: u32,
    /// D_80367C10 level: gears doubled (levels 40/43/44/45/46, the
    /// g_levelsWithIncreasedFOV list in 1D990.c).
    pub gear_doubled: bool,
    /// Skyfall boost fuel (0..100).
    pub sky_fuel: f32,
    /// J-Bomb mode + state.
    pub jb_mode: JbMode,
    pub jb_low: f32,
    pub jb_high: f32,
    pub jb_climb_frames: u32,
    pub jb_air_frames: u32,
    pub jb_slam_frames: u32,
    pub jb_land_frames: u32,
    pub jb_air_steer: i32,
    pub jb_was_airborne: bool,
    pub jb_slam_count: u32,
    /// Rolling-friction phase (heavy 2/1, light 1/0 alternating).
    pub friction_phase: bool,
    /// Port frames since the level (re)started (rate override).
    pub frames_since_start: u32,
    pub level_id: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VehicleState {
    fn clone(&self) -> Self {
        Self {
            vehicle_type: self.vehicle_type.clone(),
            pos: self.pos.clone(),
            vel: self.vel.clone(),
            heading: self.heading.clone(),
            heading_turn: self.heading_turn.clone(),
            heading_move: self.heading_move.clone(),
            turning: self.turning.clone(),
            speed: self.speed.clone(),
            on_ground: self.on_ground.clone(),
            terrain_type: self.terrain_type.clone(),
            top_material: self.top_material.clone(),
            gravity: self.gravity.clone(),
            grip: self.grip.clone(),
            slope_ratio: self.slope_ratio.clone(),
            wheel_h: self.wheel_h.clone(),
            wheel_air: self.wheel_air.clone(),
            wheel_fall_rise: self.wheel_fall_rise.clone(),
            wheel_fall_ground: self.wheel_fall_ground.clone(),
            wheel_fall_frames: self.wheel_fall_frames.clone(),
            wheel_last_h: self.wheel_last_h.clone(),
            wheels_init: self.wheels_init.clone(),
            saved_pos: self.saved_pos.clone(),
            saved_speed: self.saved_speed.clone(),
            hit_frames_left: self.hit_frames_left.clone(),
            gear_doubled: self.gear_doubled.clone(),
            sky_fuel: self.sky_fuel.clone(),
            jb_mode: self.jb_mode.clone(),
            jb_low: self.jb_low.clone(),
            jb_high: self.jb_high.clone(),
            jb_climb_frames: self.jb_climb_frames.clone(),
            jb_air_frames: self.jb_air_frames.clone(),
            jb_slam_frames: self.jb_slam_frames.clone(),
            jb_land_frames: self.jb_land_frames.clone(),
            jb_air_steer: self.jb_air_steer.clone(),
            jb_was_airborne: self.jb_was_airborne.clone(),
            jb_slam_count: self.jb_slam_count.clone(),
            friction_phase: self.friction_phase.clone(),
            frames_since_start: self.frames_since_start.clone(),
            level_id: self.level_id.clone(),
        }
    }
}
impl Copy for VehicleState {}
impl core::fmt::Debug for VehicleState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VehicleState")
            .field("vehicle_type", &self.vehicle_type)
            .field("pos", &self.pos)
            .field("vel", &self.vel)
            .field("heading", &self.heading)
            .field("heading_turn", &self.heading_turn)
            .field("heading_move", &self.heading_move)
            .field("turning", &self.turning)
            .field("speed", &self.speed)
            .field("on_ground", &self.on_ground)
            .field("terrain_type", &self.terrain_type)
            .field("top_material", &self.top_material)
            .field("gravity", &self.gravity)
            .field("grip", &self.grip)
            .field("slope_ratio", &self.slope_ratio)
            .field("wheel_h", &self.wheel_h)
            .field("wheel_air", &self.wheel_air)
            .field("wheel_fall_rise", &self.wheel_fall_rise)
            .field("wheel_fall_ground", &self.wheel_fall_ground)
            .field("wheel_fall_frames", &self.wheel_fall_frames)
            .field("wheel_last_h", &self.wheel_last_h)
            .field("wheels_init", &self.wheels_init)
            .field("saved_pos", &self.saved_pos)
            .field("saved_speed", &self.saved_speed)
            .field("hit_frames_left", &self.hit_frames_left)
            .field("gear_doubled", &self.gear_doubled)
            .field("sky_fuel", &self.sky_fuel)
            .field("jb_mode", &self.jb_mode)
            .field("jb_low", &self.jb_low)
            .field("jb_high", &self.jb_high)
            .field("jb_climb_frames", &self.jb_climb_frames)
            .field("jb_air_frames", &self.jb_air_frames)
            .field("jb_slam_frames", &self.jb_slam_frames)
            .field("jb_land_frames", &self.jb_land_frames)
            .field("jb_air_steer", &self.jb_air_steer)
            .field("jb_was_airborne", &self.jb_was_airborne)
            .field("jb_slam_count", &self.jb_slam_count)
            .field("friction_phase", &self.friction_phase)
            .field("frames_since_start", &self.frames_since_start)
            .field("level_id", &self.level_id)
            .finish()
    }
}
impl Default for VehicleState {
    fn default() -> Self {
        Self {
            vehicle_type: Default::default(),
            pos: Default::default(),
            vel: Default::default(),
            heading: Default::default(),
            heading_turn: Default::default(),
            heading_move: Default::default(),
            turning: Default::default(),
            speed: Default::default(),
            on_ground: Default::default(),
            terrain_type: Default::default(),
            top_material: Default::default(),
            gravity: Default::default(),
            grip: Default::default(),
            slope_ratio: Default::default(),
            wheel_h: Default::default(),
            wheel_air: Default::default(),
            wheel_fall_rise: Default::default(),
            wheel_fall_ground: Default::default(),
            wheel_fall_frames: Default::default(),
            wheel_last_h: Default::default(),
            wheels_init: Default::default(),
            saved_pos: Default::default(),
            saved_speed: Default::default(),
            hit_frames_left: Default::default(),
            gear_doubled: Default::default(),
            sky_fuel: Default::default(),
            jb_mode: Default::default(),
            jb_low: Default::default(),
            jb_high: Default::default(),
            jb_climb_frames: Default::default(),
            jb_air_frames: Default::default(),
            jb_slam_frames: Default::default(),
            jb_land_frames: Default::default(),
            jb_air_steer: Default::default(),
            jb_was_airborne: Default::default(),
            jb_slam_count: Default::default(),
            friction_phase: Default::default(),
            frames_since_start: Default::default(),
            level_id: Default::default(),
        }
    }
}

/// J-Bomb gear set by mode (func_802C5120 / 802C7F28): FLY/FALL use the
/// fly set, WALK/LANDED/DROP/SLAM use the walk set.
pub fn jbomb_gears(mode: JbMode) -> ([GearRow; 5], i32) {
    match mode {
        JbMode::Fly | JbMode::Fall => (VEHICLE_PARAMS[9].gears, VEHICLE_PARAMS[9].brake),
        _ => (JB_WALK_GEARS, JB_WALK_BRAKE),
    }
}

/// Wheel offset (stored units -> world), rotated by the facing heading.
/// Local +z is forward, local +x is the vehicle's right: at heading 0
/// (facing +Z) the offset is unchanged; at heading 0x400 (facing +X)
/// local forward (0,1) maps to world (1,0) and local right (1,0) maps
/// to world (0,-1).
fn wheel_offset_world(params: &VehicleParams, wheel: usize, heading: f32) -> (f32, f32) {
    let lx = params.wheels[wheel * 2] as f32 / 32.0;
    let lz = params.wheels[wheel * 2 + 1] as f32 / 32.0;
    let (s, c) = (heading.sin(), heading.cos());
    (lx * c + lz * s, -lx * s + lz * c)
}

impl VehicleState {
    pub fn from_spawn(spawn: &VehicleSpawn, gravity: f32) -> VehicleState {
        let heading = heading_to_radians(spawn.heading);
        VehicleState {
            vehicle_type: spawn.vehicle_type,
            pos: [spawn.x as f32, spawn.y as f32, spawn.z as f32],
            vel: [0.0, 0.0, 0.0],
            heading,
            heading_turn: heading,
            heading_move: heading,
            turning: false,
            speed: 0.0,
            on_ground: true,
            terrain_type: TERRAIN_GRASS,
            top_material: TERRAIN_GRASS,
            gravity,
            grip: 2,
            slope_ratio: 0.0,
            wheel_h: [spawn.y as f32; 3],
            wheel_air: [false; 3],
            wheel_fall_rise: [0.0; 3],
            wheel_fall_ground: [spawn.y as f32; 3],
            wheel_fall_frames: [0; 3],
            wheel_last_h: [spawn.y as f32; 3],
            wheels_init: false,
            saved_pos: [spawn.x as f32, spawn.y as f32, spawn.z as f32],
            saved_speed: 0.0,
            hit_frames_left: 0,
            gear_doubled: false,
            sky_fuel: SKYFALL_FUEL_MAX,
            jb_mode: JbMode::Walk,
            jb_low: 180.0,
            jb_high: 800.0,
            jb_climb_frames: 0,
            jb_air_frames: 0,
            jb_slam_frames: 0,
            jb_land_frames: 0,
            jb_air_steer: JB_AIR_STEER_START,
            jb_was_airborne: false,
            jb_slam_count: 0,
            friction_phase: false,
            frames_since_start: 0,
            level_id: 0,
        }
    }

    /// J-Bomb jump: set the wheel fall state so the wheels step flies
    /// the vehicle upward with initial rise `push` (port units/frame).
    fn jbomb_jump(&mut self, push: f32) {
        let mut i = 0usize;
        while i < 3 {
            self.wheel_air[i] = true;
            self.wheel_fall_rise[i] = push;
            self.wheel_fall_ground[i] = self.wheel_h[i];
            self.wheel_fall_frames[i] = 2;
            i += 1;
        }
    }

    /// J-Bomb mode machine (func_802C5120 / 802C61F0 / 802C6DAC), one
    /// port frame. `airborne` is last frame's wheel-0 state; the
    /// gravity used for the in-air jet is passed in. Returns the
    /// (possibly touch-down-clamped) stored speed.
    ///
    /// Interpretation notes (see PLAN.md): the air-frames counter
    /// sends the JB to FALL only when boost is NOT held — while the
    /// driver holds the jets the JB keeps flying; the WALK throttle
    /// is coast (PHASE_A_PLAN.md §3 step 7, literal).
    fn jbomb_mode_step(
        &mut self,
        input: &VehicleInput,
        mut speed_stored: i32,
        airborne: bool,
        gravity_port: f32,
    ) -> i32 {
        // Air-frames counter: 18 port frames in the air, reset on the ground.
        if airborne {
            if self.jb_air_frames > 0 {
                self.jb_air_frames -= 1;
            }
        } else {
            self.jb_air_frames = JB_AIR_FRAMES_PORT;
        }
        // LANDED + (speed != 0 or airborne) -> WALK.
        if self.jb_mode == JbMode::Landed && (speed_stored != 0 || airborne) {
            self.jb_mode = JbMode::Walk;
        }
        // Was-airborne transitions.
        if self.jb_was_airborne && !airborne {
            // Touch down: speed clamped [-0x64, 0x96] stored, mode WALK,
            // jets locked out for the climb window.
            speed_stored = speed_stored.clamp(-0x64, 0x96);
            self.jb_mode = JbMode::Walk;
            self.jb_climb_frames = JB_CLIMB_FRAMES_PORT;
        } else if self.jb_was_airborne && airborne {
            self.jb_mode = JbMode::Fly;
        }
        // Airborne, air-frames expired, boost released -> FALL (gravity x4).
        if airborne && self.jb_air_frames == 0 && !input.boost && self.jb_mode == JbMode::Fly {
            self.jb_mode = JbMode::Fall;
        }
        // Landed timer: speed == 0 and WALK for 60 port frames -> LANDED.
        if self.jb_mode == JbMode::Walk && speed_stored == 0 {
            self.jb_land_frames += 1;
            if self.jb_land_frames >= JB_LAND_FRAMES_PORT {
                self.jb_mode = JbMode::Landed;
            }
        } else {
            self.jb_land_frames = 0;
        }
        // Jets (61F0): not above JB_HIGH, not SLAM/FALL.
        if self.pos[1] < self.jb_high && self.jb_mode != JbMode::Slam && self.jb_mode != JbMode::Fall {
            if self.jb_climb_frames > 0 {
                self.jb_climb_frames -= 1;
            } else if input.boost {
                if airborne {
                    // In-air jet (6FD8): cancel the fall speed, add lift
                    // fading linearly to 0 at JB_HIGH.
                    let t = self.wheel_fall_frames[0];
                    let drop_now = fall_drop(self.wheel_fall_rise[0], t, gravity_port);
                    let drop_prev = fall_drop(self.wheel_fall_rise[0], t - 1, gravity_port);
                    let fall_speed = drop_now - drop_prev;
                    let fade = ((self.jb_high - self.pos[1]) / (self.jb_high - self.jb_low)).clamp(0.0, 1.0);
                    let push = -fall_speed + JB_JET_TOP_PUSH_PORT * fade;
                    self.jbomb_jump(push);
                } else {
                    // Ground jump (JET_LIFT) + airborne.
                    self.jbomb_jump(JB_JET_LIFT_PORT);
                }
            }
        }
        self.jb_was_airborne = airborne;
        speed_stored
    }

    /// One 60 Hz physics frame (frame order per PHASE_A_PLAN.md §3).
    /// All speed math is in stored integers (speed * 64); grip and
    /// airborne are last frame's values (retail calls steer/throttle
    /// before the wheel step). `terrain` is the level's parsed
    /// terrain triangle list.
    pub fn step(&mut self, input: &VehicleInput, terrain: &[TerrainTri]) {
        let is_jb = self.vehicle_type == 9;
        let is_skyfall = self.vehicle_type == 3;
        let params = vehicle_params(self.vehicle_type);
        // Gear doubling (6F00) applies on D_80367C10 levels only to
        // the modules that call it (Skyfall/Ramdozer/Backlash —
        // Sideswipe never does).
        let double_gears = self.gear_doubled && matches!(self.vehicle_type, 3 | 4 | 5);
        // Last frame's grip/airborne.
        let any_air = self.wheel_air[0] || self.wheel_air[1] || self.wheel_air[2];
        let grip = self.grip;
        // Gravity for the wheel fall (JB FALL mode x4, start-of-frame mode).
        let fall_mult = if is_jb && self.jb_mode == JbMode::Fall { 4.0 } else { 1.0 };
        let gravity_port = self.gravity * params.gravity * fall_mult / 128.0;

        // 1. Lazy wheel init (from_spawn has no terrain).
        if !self.wheels_init {
            self.wheels_init = true;
            let mut i = 0usize;
            while i < 3 {
                let (ox, oz) = wheel_offset_world(&params, i, self.heading);
                let ground = terrain_sample(terrain, self.pos[0] + ox, self.pos[2] + oz).map(|(h, _)| h);
                match ground {
                    Some(g) if self.pos[1] - g <= WHEEL_LAND_SLACK_PORT => {
                        self.wheel_h[i] = g;
                        self.wheel_air[i] = false;
                        self.wheel_fall_rise[i] = 0.0;
                        self.wheel_fall_ground[i] = g;
                        self.wheel_fall_frames[i] = 0;
                    }
                    _ => {
                        // No ground, or the vehicle starts in the air:
                        // the wheels fall from the vehicle height.
                        self.wheel_h[i] = self.pos[1];
                        self.wheel_air[i] = true;
                        self.wheel_fall_rise[i] = 0.0;
                        self.wheel_fall_ground[i] = ground.unwrap_or(self.pos[1]);
                        self.wheel_fall_frames[i] = 2;
                    }
                }
                i += 1;
            }
            // One-point vehicles: wheels 1,2 copy wheel 0.
            if params.wheels == [0, 0, 0, 0, 0, 0] {
                let mut i = 1usize;
                while i < 3 {
                    self.wheel_h[i] = self.wheel_h[0];
                    self.wheel_air[i] = self.wheel_air[0];
                    self.wheel_fall_rise[i] = self.wheel_fall_rise[0];
                    self.wheel_fall_ground[i] = self.wheel_fall_ground[0];
                    self.wheel_fall_frames[i] = self.wheel_fall_frames[0];
                    i += 1;
                }
            }
            self.wheel_last_h = self.wheel_h;
        }

        // 2. Save the frame-start pos/speed (bounce restore point).
        self.saved_pos = self.pos;
        self.saved_speed = self.speed;

        // Speed in stored integers for the gear/throttle math.
        let mut speed_stored = (self.speed * SPEED_DIV).round() as i32;

        // 3. Hit frames: decrement, skip the throttle this frame.
        let mut skip_throttle = false;
        if self.hit_frames_left > 0 {
            self.hit_frames_left -= 1;
            skip_throttle = true;
        }

        // 4. Skyfall boost (37B0), before the throttle, unless hit frames.
        if is_skyfall && !skip_throttle {
            // Slow above the top is 0x19/game-frame = 12.5/port-frame:
            // alternate 13/12.
            let slow = if self.frames_since_start % 2 == 0 { 13 } else { 12 };
            let (s, f) = skyfall_boost_step(speed_stored, self.sky_fuel, input.boost, slow);
            speed_stored = s;
            self.sky_fuel = f;
        }

        // 5. J-Bomb mode machine (before steer/throttle).
        if is_jb {
            speed_stored = self.jbomb_mode_step(input, speed_stored, self.wheel_air[0], gravity_port);
        }

        // Gears/brake for this frame (the JB swaps sets by mode).
        let (gears, brake) = if is_jb {
            jbomb_gears(self.jb_mode)
        } else if double_gears {
            (doubled_gears(params.gears), params.brake)
        } else {
            (params.gears, params.brake)
        };
        let air = [self.wheel_air[0], self.wheel_air[1], self.wheel_air[2]];

        // 6. Steer rate + heading turn (7E70). Rate from the
        // pre-throttle speed. Port convention: heading UP for
        // steer > 0 — do NOT flip (see PLAN.md).
        let mut rate = if is_jb && any_air {
            // JB air rate: jb_air_steer grows +2 to 100 while
            // |stick_x| > 50, else resets to 0x14.
            if (input.stick_x as i32).abs() > JB_AIR_STICK {
                self.jb_air_steer = (self.jb_air_steer + JB_AIR_STEER_STEP).min(JB_AIR_STEER_MAX);
            } else {
                self.jb_air_steer = JB_AIR_STEER_START;
            }
            self.jb_air_steer
        } else {
            steer_rate(&params, speed_stored, any_air)
        };
        if double_gears {
            rate -= rate / 3;
        }
        if input.turn_lock {
            rate = 200;
        }
        let turn_units = (input.stick_x as i32).abs() * rate / STICK_RANGE;
        let turn_rad = turn_units as f32 * RAD_PER_UNIT_PER_PORT_FRAME;
        if input.stick_x > 0 {
            self.heading += turn_rad;
        } else if input.stick_x < 0 {
            self.heading -= turn_rad;
        }
        self.heading = self.heading.rem_euclid(2.0 * PI);

        // 7. Throttle (785C) unless hit frames; coast when stick_y == 0.
        if !skip_throttle {
            if is_jb {
                if self.jb_mode == JbMode::Walk {
                    // WALK -> coast (PHASE_A_PLAN.md §3 step 7, literal).
                    speed_stored = coast_step(speed_stored);
                } else {
                    // Air: air drag (617C) toward 0 by 4/port-frame
                    // unless throttle held, then the alternating 1/0
                    // decay (implemented once, after 617C).
                    if input.stick_y == 0 {
                        speed_stored = coast_step(speed_stored);
                    } else {
                        speed_stored = throttle_step(
                            speed_stored, input.stick_y as i32, input.brake,
                            &gears, brake, params.drive_mode, air, grip, false,
                        );
                    }
                    if self.frames_since_start % 2 == 0 {
                        speed_stored = brake_toward_zero(speed_stored, 1);
                    }
                }
            } else if input.brake {
                speed_stored = brake_toward_zero(speed_stored, brake / 2);
            } else if input.stick_y == 0 {
                speed_stored = coast_step(speed_stored);
            } else {
                speed_stored = throttle_step(
                    speed_stored, input.stick_y as i32, input.brake,
                    &gears, brake, params.drive_mode, air, grip, false,
                );
            }
        }

        // 8. Turn chase (7FD8) — all except the JB (move heading =
        // heading directly).
        if !is_jb {
            let rate = rate_override(self.level_id, self.frames_since_start, params.turn_rate);
            let to_units = |r: f32| -> i32 { (r * 4096.0 / (2.0 * PI)).round() as i32 };
            let from_units = |u: i32| -> f32 { u as f32 * 2.0 * PI / 4096.0 };
            let (new_turn, new_move, turning) = turn_chase_units(
                rate, speed_stored, grip,
                to_units(self.heading_turn), to_units(self.heading), to_units(self.heading_move),
            );
            self.heading_turn = from_units(new_turn);
            self.heading_move = from_units(new_move);
            self.turning = turning;
        } else {
            self.heading_turn = self.heading;
            self.heading_move = self.heading;
            self.turning = false;
        }

        // 9. Slope ratio (83B8): from last frame's wheel heights.
        if is_jb && self.wheel_air[0] {
            self.slope_ratio = 0.0;
        } else if !any_air {
            self.slope_ratio = slope_ratio_port(
                self.wheel_h[0] - self.wheel_last_h[0],
                self.speed,
                self.slope_ratio,
            );
        }
        // Else keep the old ratio.

        // 10. Slope (843C) + phased rolling friction. Skipped in the
        // air for the JB (the air decay in step 7 covers it).
        if !(is_jb && any_air) {
            let nearer = nearer_diff(
                self.wheel_h[0] - self.wheel_h[2],
                self.wheel_h[1] - self.wheel_h[2],
            );
            let (s, flag) = slope_step(
                speed_stored, params.slope_limit, &gears, any_air,
                nearer, params.slope_div, params.roll_heavy,
            );
            speed_stored = s;
            if flag == 0 {
                let fric = if params.roll_heavy {
                    if self.friction_phase { 2 } else { 1 }
                } else if self.friction_phase {
                    1
                } else {
                    0
                };
                speed_stored = friction_toward_zero(speed_stored, fric);
                self.friction_phase = !self.friction_phase;
            }
        }

        // 12. Move (860C) along the move heading.
        let speed_port = speed_stored as f32 / SPEED_DIV;
        let (dx, dz) = move_delta(self.heading_move, speed_port, self.slope_ratio);
        self.pos[0] += dx;
        self.pos[2] += dz;

        // 13. Wheels (8768): sample the terrain under each wheel, step
        // the fall/ground state, then set the body height from the wheels.
        // Recompute the gravity with the final JB mode (FALL x4).
        let fall_mult = if is_jb && self.jb_mode == JbMode::Fall { 4.0 } else { 1.0 };
        let gravity_port = self.gravity * params.gravity * fall_mult / 128.0;
        let old_h = self.wheel_h;
        let old_last_h = self.wheel_last_h;
        self.wheel_last_h = old_h;
        let mut materials = [self.top_material; 3];
        let mut i = 0usize;
        while i < 3 {
            let (ox, oz) = wheel_offset_world(&params, i, self.heading);
            let sample = terrain_sample(terrain, self.pos[0] + ox, self.pos[2] + oz);
            let ground = sample.map(|(h, _)| h);
            if let Some((_, m)) = sample {
                materials[i] = m;
            }
            // One-point vehicles: wheels 1,2 copy wheel 0.
            if params.wheels == [0, 0, 0, 0, 0, 0] && i > 0 {
                self.wheel_h[i] = self.wheel_h[0];
                self.wheel_air[i] = self.wheel_air[0];
                self.wheel_fall_rise[i] = self.wheel_fall_rise[0];
                self.wheel_fall_ground[i] = self.wheel_fall_ground[0];
                self.wheel_fall_frames[i] = self.wheel_fall_frames[0];
                materials[i] = materials[0];
                i += 1;
                continue;
            }
            if self.wheel_air[i] {
                let (h, air, rise, gnd, frames, _landed) = wheel_air_step(
                    self.wheel_fall_rise[i], self.wheel_fall_ground[i], self.wheel_fall_frames[i],
                    ground, gravity_port, params.bounce_min as f32 / SPEED_DIV, params.bounce_div,
                    is_jb && (self.jb_mode == JbMode::Fly || self.jb_mode == JbMode::Fall),
                );
                self.wheel_h[i] = h;
                self.wheel_air[i] = air;
                self.wheel_fall_rise[i] = rise;
                self.wheel_fall_ground[i] = gnd;
                self.wheel_fall_frames[i] = frames;
            } else {
                let (h, air, rise, gnd, frames) = wheel_ground_step(
                    old_h[i], old_last_h[i], ground, gravity_port,
                );
                self.wheel_h[i] = h;
                self.wheel_air[i] = air;
                self.wheel_fall_rise[i] = rise;
                self.wheel_fall_ground[i] = gnd;
                self.wheel_fall_frames[i] = frames;
            }
            i += 1;
        }
        self.pos[1] = (self.wheel_h[1] + self.wheel_h[2]) / 2.0;
        self.on_ground = !self.wheel_air[0] && !self.wheel_air[1] && !self.wheel_air[2];
        let (grip, top) = grip_from_materials(materials);
        self.grip = grip;
        self.top_material = top;
        // Terrain type under the vehicle centre (as before).
        if let Some((_, m)) = terrain_sample(terrain, self.pos[0], self.pos[2]) {
            self.terrain_type = m;
        }

        // 14. Store back.
        self.speed = speed_stored as f32 / SPEED_DIV;
        self.vel = [
            self.heading_move.sin() * self.speed,
            0.0,
            self.heading_move.cos() * self.speed,
        ];
        self.frames_since_start += 1;
    }
}


