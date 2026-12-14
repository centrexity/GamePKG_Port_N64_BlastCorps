//! Game state machine, levels, vehicles.
//!
//! Source: `game/src/hd_code/game_states.h` (state bitmask),
//! `game/src/levels.h` (60 levels), `game/src/vehicles.h`
//! (20 vehicle ids). The decomp's Thread3 loop switches on
//! `g_currentGameState` / `g_nextGameState`; the port drives the
//! same machine from `game_tick`, one frame per tick, through
//! `n64::frontend::FrontEnd`. This module keeps the state-bit
//! constants and the name tables (delegating to `tables.rs`).

use crate::n64::tables::{LEVEL_NAMES, VEHICLE_NAMES};

/// Game-state bits, mirroring `game_states.h` exactly.
pub const STATE_NINTENDO_INTRO: u64 = 1 << 4;
pub const STATE_RARE_INTRO: u64 = 1 << 5;
pub const STATE_PRELEVEL_STATS: u64 = 1 << 7;
pub const STATE_IN_LEVEL: u64 = 1 << 11;
pub const STATE_WORLD_VIEW: u64 = 1 << 14;
pub const STATE_ENTER_NAME: u64 = 1 << 18;
pub const STATE_VEHICLE_SELECTION: u64 = 1 << 29;
pub const STATE_POSTLEVEL_STATS: u64 = 1 << 27;
pub const STATE_PROMOTION_SCREEN: u64 = 1 << 30;
pub const STATE_TUTORIAL: u64 = 1 << 44;
pub const STATE_LEVELS_COMPLETED: u64 = 1 << 47;
pub const STATE_ATTRACT_TEAM_MEMBERS: u64 = 1 << 48;

/// Number of levels (`LEVEL_MAX` in `levels.h`).
pub const LEVEL_COUNT: u32 = 60;
/// Number of vehicle ids (`vehicles.h`, 0-19).
pub const VEHICLE_COUNT: u32 = 20;

/// Level ids, mirroring `levels.h`.
pub const LEVEL_SIMIAN_ACRES: u32 = 0;
pub const LEVEL_ANGEL_CITY: u32 = 1;
pub const LEVEL_MOON: u32 = 40;
pub const LEVEL_END_SEQUENCE: u32 = 49;

/// Vehicle ids, mirroring `vehicles.h`. Ids 0, 6, 8, 11, 12, 14,
/// 15, 17, 18, 19 are still `UNKNOWN_*` in the decomp.
pub const VEHICLE_SIDESWIPE: u32 = 1;
pub const VEHICLE_THUNDERFIST: u32 = 2;
pub const VEHICLE_SKYFALL: u32 = 3;
pub const VEHICLE_RAMDOZER: u32 = 4;
pub const VEHICLE_BACKLASH: u32 = 5;
pub const VEHICLE_TRAIN: u32 = 7;
pub const VEHICLE_J_BOMB: u32 = 9;
pub const VEHICLE_BALLISTA: u32 = 10;
pub const VEHICLE_POLICE_CAR: u32 = 13;
pub const VEHICLE_CYCLONE_SUIT: u32 = 16;

/// Level display name, from `levels.h` via `tables::LEVEL_NAMES`.
pub fn level_name(level: u32) -> &'static str {
    if (level as usize) < LEVEL_NAMES.len() {
        LEVEL_NAMES[level as usize]
    } else {
        "Invalid level"
    }
}

/// Vehicle display name, from `vehicles.h` via
/// `tables::VEHICLE_NAMES` (unknown ids stay `UNKNOWN_N`).
pub fn vehicle_name(vehicle: u32) -> &'static str {
    if (vehicle as usize) < VEHICLE_NAMES.len() {
        VEHICLE_NAMES[vehicle as usize]
    } else {
        "Invalid vehicle"
    }
}

/// The port's game-state holder, synced from the front-end state
/// machine each tick (`PortState` in `lib.rs`). Starts at the
/// Nintendo intro, exactly like the retail boot path.
pub struct GameState {
    pub bits: u64,
    pub level: u32,
    pub vehicle: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for GameState {
    fn clone(&self) -> Self {
        Self {
            bits: self.bits.clone(),
            level: self.level.clone(),
            vehicle: self.vehicle.clone(),
        }
    }
}
impl Copy for GameState {}
impl core::fmt::Debug for GameState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GameState")
            .field("bits", &self.bits)
            .field("level", &self.level)
            .field("vehicle", &self.vehicle)
            .finish()
    }
}
impl PartialEq for GameState {
    fn eq(&self, other: &Self) -> bool {
        self.bits == other.bits && self.level == other.level && self.vehicle == other.vehicle
    }
}
impl Eq for GameState {}

impl GameState {
    pub fn new() -> GameState {
        GameState {
            bits: STATE_NINTENDO_INTRO,
            level: LEVEL_SIMIAN_ACRES,
            vehicle: VEHICLE_SIDESWIPE,
        }
    }

    pub fn in_state(&self, state: u64) -> bool {
        self.bits & state != 0
    }

    pub fn set_state(&mut self, state: u64) {
        self.bits = state;
    }
}

