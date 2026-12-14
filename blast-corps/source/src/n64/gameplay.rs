//! Gameplay systems: carrier, demolition, level timer,
//! scoring and medals, RDU collection, lap counting.
//!
//! Grounded in the decomp and the level header docs:
//! - Level objective, medal times and time limit come from
//!   the `LevelData` table (`leveldata.rs`, grounded in the
//!   ROM): the countdown starts at the bronze threshold
//!   `unk30[3]` (`1D990.c:1295`), the medal is `801EF2BC`
//!   (`D26A0.c`), the time unit is frames/6 (`8028604C`).
//! - The carrier settings come from the level header section
//!   0x54 (doc `blast_corps_levels.txt`): speed, start x/z,
//!   heading, and the travel distance that completes the
//!   level. The carrier advances along its heading at its
//!   speed every frame. Whether the retail carrier waits at
//!   undestroyed buildings or fails the level is in GLOBAL_ASM
//!   (`func_hd_code_8026B10C` has no C definition), so the
//!   port rule is: for carrier levels the carrier travels to
//!   the end of its route, then the level completes once every
//!   counted building is destroyed (the path is clear). That
//!   rule is a port choice, marked here, not a retail fact.
//! - Buildings come from header section 0x5C: position, kind,
//!   the C flag, behaviour (1 vertical, 2 circle, 3 horizontal,
//!   4 follow player, 5 rotation 90) and speed. Demolition by
//!   vehicle contact is the documented mechanic (ramming); the
//!   exact retail contact test is GLOBAL_ASM, so the contact
//!   radius below is MODELLED. Building movement (behaviours
//!   1-5) is not animated in this phase: positions are the
//!   header positions. The completion rules are grounded in the
//!   per-frame mission update `80262BF4` (`1D990.c:1293`) and
//!   the objective functions it dispatches:
//!   type 4 `8026303C` (buildingsDestroyed >= unk18),
//!   type 0x20 `80263140` (buildingsDestroyed >= 8036EB92,
//!   the counted total), type 0x80 `80263140` (carrier flag
//!   `803F7806 != 0`, or Shuttle Clear + counted total),
//!   type 8 `80263358` (money >= unk18), types 0x10/0x40
//!   `80262FD0` (rdusFound >= unk18), type 2 `802633E0`
//!   (lap box-crossing, see below). Type 1 has no objective
//!   function in the switch: it ends through the level-end
//!   check (`8026B10C`, GLOBAL_ASM), i.e. the carrier
//!   completing its route; the port rule (carrier arrived +
//!   counted buildings destroyed) stands in for the carrier
//!   being blocked by undestroyed buildings, which lives in
//!   the GLOBAL_ASM carrier update (`802C1AA0`).
//!   The counter finding: for type-4 levels `unk18` equals
//!   the TOTAL building count for 12 of 13 levels (e.g.
//!   Skyfall: unk18 = 4 = all 4 buildings, 0 counted), so
//!   `buildingsDestroyed` must increment per demolished
//!   building, not only per C-flag building - otherwise those
//!   levels could never complete. The C flag therefore does
//!   not gate the counter (the doc claim is not supported by
//!   the thresholds); its exact role is open, and the counted
//!   total is used here only as the 8036EB92 denominator (the
//!   type-0x20 threshold and the HUD fraction).
//!   The per-building dollar value for damage levels is the
//!   model's `unk8` (`Model.unk8`, read from the ROM's model
//!   table — see `n64::assets::model_dollar_value`); the
//!   `money` increment itself is GLOBAL_ASM, so the increment
//!   point (on demolition contact) is behaviour-grounded.
//!   A kind with no table entry falls back to the flat
//!   modelled value (`MONEY_PER_BUILDING`).
//! - RDUs come from header section 0x34 (positions). The
//!   collection radius is MODELLED; the retail pickup test is
//!   GLOBAL_ASM.
//! - Laps use the grounded box-crossing detector from
//!   `func_hd_code_802633E0` (`1D990.c`): the level is split
//!   into 4 boxes by the LevelData `unk2/unk4/unk6/unk8`
//!   boundaries; the vehicle must cross the boxes in the
//!   `unk12[4]` order, then return to the start gate
//!   (`8026394C`: x in `[unkA, unkE)`, z in `[unkC, unk10)`)
//!   to complete a lap. The objective completes at `unk18`
//!   laps (4 for every lap level). See `LapTracker` and
//!   `leveldata::lap_box` / `in_start_gate`.
//! - TNT crates (section 0x38) are parsed (`level.rs`) but not
//!   stepped here: the crate interaction is GLOBAL_ASM and no
//!   behaviour was recovered for it this phase.
//! - AI/traffic: the decomp has no separate AI module. The
//!   moving opposition in a level is the carrier, the train
//!   and the moving buildings (behaviours 1-5), plus the
//!   spline system (`23C20.c`). Those are the behaviour-grounded
//!   AI sources; the train and moving buildings are not
//!   animated yet (see above).

use crate::n64::level::{Building, LevelData, Rdu, TerrainTri};
use crate::n64::leveldata::{
    frames_to_tenths, level_entry, medal_for, objective_for, tenths_to_frames, Objective,
};
use crate::n64::vehicles::{heading_forward, heading_to_radians, VehicleState};

/// Demolition contact radius in file units (MODELLED: the
/// retail contact test is GLOBAL_ASM). 70, not 60: the
/// vehicle's minimum turning radius is ~65 (Sideswipe
/// steer div 3.2), so a 60 radius lets the driver orbit a
/// building forever at radius 65 without ever triggering the
/// demolition (Silver Junction 23/25 — the vehicle circled
/// one building for 4200 frames at ~65 units). 70 is just
/// outside the turning circle, so the orbit demolishes.
pub const DEMOLISH_RADIUS: f32 = 70.0;
/// RDU collection radius in file units (MODELLED).
pub const RDU_COLLECT_RADIUS: f32 = 40.0;
/// Money dollars credited per demolished building when no
/// per-kind value is known (fallback only). The real rule is
/// per-model: `Model.unk8` from the ROM's model table (see
/// `n64::assets::model_dollar_value`); `Gameplay` carries the
/// per-kind values for its level in `model_values`. The stat is
/// `g_statsNew.money`, the type-8 completion variable in
/// `80263358`.
pub const MONEY_PER_BUILDING: u32 = 10_000;

/// One building and whether it is destroyed.
pub struct BuildingState {
    pub building: Building,
    pub destroyed: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for BuildingState {
    fn clone(&self) -> Self {
        Self {
            building: self.building.clone(),
            destroyed: self.destroyed.clone(),
        }
    }
}
impl Copy for BuildingState {}
impl core::fmt::Debug for BuildingState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BuildingState")
            .field("building", &self.building)
            .field("destroyed", &self.destroyed)
            .finish()
    }
}

/// One RDU and whether it is collected.
pub struct RduState {
    pub rdu: Rdu,
    pub collected: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for RduState {
    fn clone(&self) -> Self {
        Self {
            rdu: self.rdu.clone(),
            collected: self.collected.clone(),
        }
    }
}
impl Copy for RduState {}
impl core::fmt::Debug for RduState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RduState")
            .field("rdu", &self.rdu)
            .field("collected", &self.collected)
            .finish()
    }
}

/// The missile carrier: position, heading, speed, route length.
pub struct CarrierState {
    pub pos: [f32; 3],
    pub heading: f32,
    pub speed: f32,
    pub distance: f32,
    pub travelled: f32,
    pub arrived: bool,
    pub active: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CarrierState {
    fn clone(&self) -> Self {
        Self {
            pos: self.pos.clone(),
            heading: self.heading.clone(),
            speed: self.speed.clone(),
            distance: self.distance.clone(),
            travelled: self.travelled.clone(),
            arrived: self.arrived.clone(),
            active: self.active.clone(),
        }
    }
}
impl Copy for CarrierState {}
impl core::fmt::Debug for CarrierState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CarrierState")
            .field("pos", &self.pos)
            .field("heading", &self.heading)
            .field("speed", &self.speed)
            .field("distance", &self.distance)
            .field("travelled", &self.travelled)
            .field("arrived", &self.arrived)
            .field("active", &self.active)
            .finish()
    }
}

/// How a level ended.
pub enum LevelOutcome {
    Completed { medal: u8, time_tenths: u16 },
    FailedTimeout,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for LevelOutcome {
    fn clone(&self) -> Self {
        match self {
            Self::Completed { medal, time_tenths } => Self::Completed { medal: medal.clone(), time_tenths: time_tenths.clone() },
            Self::FailedTimeout => Self::FailedTimeout,
        }
    }
}
impl Copy for LevelOutcome {}
impl core::fmt::Debug for LevelOutcome {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Completed { medal, time_tenths } => f.debug_struct("Completed")
                .field("medal", medal)
                .field("time_tenths", time_tenths)
                .finish(),
            Self::FailedTimeout => f.write_str("FailedTimeout"),
        }
    }
}
impl PartialEq for LevelOutcome {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Completed { medal: a_medal, time_tenths: a_time_tenths }, Self::Completed { medal: b_medal, time_tenths: b_time_tenths }) => a_medal == b_medal && a_time_tenths == b_time_tenths,
            (Self::FailedTimeout, Self::FailedTimeout) => true,
            _ => false,
        }
    }
}
impl Eq for LevelOutcome {}

/// Grounded lap tracker: `func_hd_code_802633E0` (`1D990.c`).
/// `lap` is the lap count (`80367B54`): 0 = not started,
/// 1 = first lap in progress. `step` (`80367BF8`) is the
/// box-crossing step (0-4); `prev_box` (`80367BF9`) is the
/// box the vehicle was in last frame; `best_lap_tenths`
/// (`80367BFC`, 0xFFFF = none yet) is the best lap time;
/// `lap_times` (`80367B58`) holds the completed lap times.
/// `lap_start_frame` (`80367BBC`) is the elapsed frame the
/// current lap started at.
pub struct LapTracker {
    pub lap: u32,
    pub step: u8,
    pub prev_box: u8,
    pub best_lap_tenths: u16,
    pub lap_times: Vec<u16>,
    pub lap_start_frame: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for LapTracker {
    fn clone(&self) -> Self {
        Self {
            lap: self.lap.clone(),
            step: self.step.clone(),
            prev_box: self.prev_box.clone(),
            best_lap_tenths: self.best_lap_tenths.clone(),
            lap_times: self.lap_times.clone(),
            lap_start_frame: self.lap_start_frame.clone(),
        }
    }
}
impl core::fmt::Debug for LapTracker {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LapTracker")
            .field("lap", &self.lap)
            .field("step", &self.step)
            .field("prev_box", &self.prev_box)
            .field("best_lap_tenths", &self.best_lap_tenths)
            .field("lap_times", &self.lap_times)
            .field("lap_start_frame", &self.lap_start_frame)
            .finish()
    }
}

impl LapTracker {
    pub fn new() -> LapTracker {
        LapTracker {
            lap: 0,
            step: 0,
            prev_box: 0,
            best_lap_tenths: 0xFFFF,
            lap_times: Vec::new(),
            lap_start_frame: 0,
        }
    }

    /// One frame of lap tracking. Returns true when a lap
    /// completes. `x`/`z` are the vehicle position in file
    /// units; `elapsed_frames` is the gameplay frame count.
    pub fn step(
        &mut self,
        x: i32,
        z: i32,
        entry: &crate::n64::leveldata::LevelDataEntry,
        elapsed_frames: u32,
    ) -> bool {
        if self.lap == 0 {
            if crate::n64::leveldata::in_start_gate(x, z, entry) {
                self.lap = 1;
                self.step = 0;
                self.prev_box = entry.unk12[0];
                self.lap_start_frame = elapsed_frames;
            }
            return false;
        }
        let cur_box = crate::n64::leveldata::lap_box(x, z, entry);
        if self.step == 4 {
            if crate::n64::leveldata::in_start_gate(x, z, entry) {
                let t = frames_to_tenths(elapsed_frames - self.lap_start_frame);
                if t < self.best_lap_tenths {
                    self.best_lap_tenths = t;
                }
                self.lap_times.push(t);
                self.lap += 1;
                self.step = 0;
                self.lap_start_frame = elapsed_frames;
                return true;
            }
        } else if entry.unk12[self.step as usize] == self.prev_box
            && entry.unk12[((self.step + 1) % 4) as usize] == cur_box
        {
            self.step += 1;
        }
        self.prev_box = cur_box;
        false
    }
}

/// Live gameplay state for one level attempt.
pub struct Gameplay {
    pub level: u8,
    pub objective: Objective,
    pub world_progress: u8,
    pub elapsed_frames: u32,
    pub time_limit_frames: u32,
    pub carrier: CarrierState,
    pub buildings: Vec<BuildingState>,
    pub rdus: Vec<RduState>,
    pub buildings_destroyed: u32,
    pub buildings_counted_total: u32,
    pub rdus_found: u32,
    /// Dollars earned (`g_statsNew.money`, the type-8
    /// completion variable in `80263358`).
    pub money: u32,
    /// Per-building-kind dollar values for this level
    /// (`Model.unk8`, from `LevelData::model_values`); a kind
    /// missing here falls back to `MONEY_PER_BUILDING`.
    pub model_values: Vec<(u16, u32)>,
    pub laps: u32,
    pub outcome: Option<LevelOutcome>,
    pub lap: LapTracker,
    /// Pending sound-effect triggers for the audio engine
    /// (`lib.rs` drains this each tick). Bits: DEMOLISHED
    /// (0xC, `4B5E0.c:504`), RDU collected (0x3B,
    /// `2B3F0.c:227`), carrier arrived (0x64,
    /// `4B5E0.c:483`), level completed (0x31 then 0x32,
    /// `17E10.c:531`), countdown beep (0x96) and countdown GO
    /// (0x99, both `80262840`, `1D990.c:1225` — raised by the
    /// engine during the pre-level countdown, since
    /// `Gameplay::step` does not run until the countdown ends).
    pub pending_sfx: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for Gameplay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Gameplay")
            .field("level", &self.level)
            .field("objective", &self.objective)
            .field("world_progress", &self.world_progress)
            .field("elapsed_frames", &self.elapsed_frames)
            .field("time_limit_frames", &self.time_limit_frames)
            .field("carrier", &self.carrier)
            .field("buildings", &self.buildings)
            .field("rdus", &self.rdus)
            .field("buildings_destroyed", &self.buildings_destroyed)
            .field("buildings_counted_total", &self.buildings_counted_total)
            .field("rdus_found", &self.rdus_found)
            .field("money", &self.money)
            .field("model_values", &self.model_values)
            .field("laps", &self.laps)
            .field("outcome", &self.outcome)
            .field("lap", &self.lap)
            .field("pending_sfx", &self.pending_sfx)
            .finish()
    }
}

/// SFX bit: a building was demolished this tick.
pub const SFX_DEMOLISHED: u32 = 1;
/// SFX bit: an RDU was collected this tick.
pub const SFX_RDU: u32 = 2;
/// SFX bit: the carrier arrived this tick.
pub const SFX_CARRIER_ARRIVED: u32 = 4;
/// SFX bit: the level was completed this tick.
pub const SFX_COMPLETED: u32 = 8;
/// SFX bit: pre-level countdown beep (sound 0x96, raised by
/// the engine at countdown seconds 1, 2 and 3, `80262840`).
pub const SFX_COUNTDOWN_BEEP: u32 = 16;
/// SFX bit: pre-level countdown GO (sound 0x99, raised by the
/// engine at countdown second 4, `80262840`).
pub const SFX_COUNTDOWN_GO: u32 = 32;


fn dist_xz(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[2] - b[2];
    (dx * dx + dz * dz).sqrt()
}

impl Gameplay {
    /// Build gameplay state for a level from its parsed data.
    /// `world_progress` is the player `unk91` counter (1 on a
    /// fresh profile; platinum needs 12). A level with no
    /// carrier section gets an inactive carrier rather than an
    /// error, so carrier-less levels still load.
    pub fn new(
        level: u8,
        level_data: &LevelData,
        terrain: &[TerrainTri],
        world_progress: u8,
    ) -> Result<Gameplay, &'static str> {
        let entry = level_entry(level).ok_or("unknown level id")?;
        let objective = objective_for(level).ok_or("level has no objective")?;
        let buildings = level_data.buildings()?;
        let rdus = level_data.rdus()?;
        let buildings_counted_total = buildings.iter().filter(|b| b.counts == 1).count() as u32;
        let carrier = match level_data.carrier() {
            Ok(settings) => {
                let y = LevelData::terrain_height_at(terrain, settings.x as f32, settings.z as f32)
                    .unwrap_or(0.0);
                CarrierState {
                    pos: [settings.x as f32, y, settings.z as f32],
                    heading: heading_to_radians(settings.heading),
                    speed: settings.speed as f32,
                    distance: settings.distance as f32,
                    travelled: 0.0,
                    arrived: false,
                    active: settings.speed > 0 && settings.distance > 0,
                }
            }
            Err(_) => CarrierState {
                pos: [0.0, 0.0, 0.0],
                heading: 0.0,
                speed: 0.0,
                distance: 0.0,
                travelled: 0.0,
                arrived: false,
                active: false,
            },
        };
        Ok(Gameplay {
            level,
            objective,
            world_progress,
            elapsed_frames: 0,
            time_limit_frames: tenths_to_frames(entry.medal_times[3]),
            carrier,
            buildings: buildings
                .iter()
                .map(|b| BuildingState { building: *b, destroyed: false })
                .collect(),
            rdus: rdus
                .iter()
                .map(|r| RduState { rdu: *r, collected: false })
                .collect(),
            buildings_destroyed: 0,
            buildings_counted_total,
            rdus_found: 0,
            money: 0,
            model_values: level_data.model_values.clone(),
            laps: 0,
            outcome: None,
            lap: LapTracker::new(),
            pending_sfx: 0,
        })
    }

    /// Dollar value of demolishing one building of model
    /// `kind` (`Model.unk8` for this level; the flat modelled
    /// value when the kind has no entry).
    pub fn model_value(&self, kind: u16) -> u32 {
        for (k, v) in &self.model_values {
            if *k == kind {
                return *v;
            }
        }
        MONEY_PER_BUILDING
    }

    /// Frames left on the countdown (0 once the limit is hit).
    pub fn time_remaining_frames(&self) -> u32 {
        self.time_limit_frames.saturating_sub(self.elapsed_frames)
    }

    /// Elapsed time in tenths of a second (`8028604C`).
    pub fn time_tenths(&self) -> u16 {
        frames_to_tenths(self.elapsed_frames)
    }

    pub fn is_finished(&self) -> bool {
        self.outcome.is_some()
    }

    /// Raise a pending SFX bit (used by the engine's
    /// countdown: the beeps are raised outside `step`, which
    /// does not run during the countdown).
    pub fn raise_sfx(&mut self, bit: u32) {
        self.pending_sfx |= bit;
    }

    /// One 60 Hz gameplay frame: advance the carrier, test
    /// demolition and RDU contact, count laps, then check the
    /// level objective and the countdown.
    /// Drain the pending SFX bits (the audio engine
    /// consumes them once per tick).
    pub fn take_sfx(&mut self) -> u32 {
        let bits = self.pending_sfx;
        self.pending_sfx = 0;
        bits
    }

    pub fn step(&mut self, vehicle: &VehicleState) {
        if self.outcome.is_some() {
            return;
        }
        self.elapsed_frames += 1;
        if self.carrier.active && !self.carrier.arrived {
            let fwd = heading_forward(self.carrier.heading);
            self.carrier.pos[0] += fwd[0] * self.carrier.speed;
            self.carrier.pos[2] += fwd[2] * self.carrier.speed;
            self.carrier.travelled += self.carrier.speed;
            if self.carrier.travelled >= self.carrier.distance {
                self.carrier.arrived = true;
                self.pending_sfx |= SFX_CARRIER_ARRIVED;
            }
        }
        let mut i = 0usize;
        while i < self.buildings.len() {
            if !self.buildings[i].destroyed {
                let b = self.buildings[i].building;
                let d = dist_xz(
                    vehicle.pos,
                    [b.x as f32, b.y as f32, b.z as f32],
                );
                if d < DEMOLISH_RADIUS {
                    self.buildings[i].destroyed = true;
                    // The counter increments per demolished
                    // building (see module docs: the type-4
                    // thresholds require it). The money is the
                    // demolished building's per-model value
                    // (Model.unk8); unknown kinds fall back to
                    // the flat modelled value.
                    self.buildings_destroyed += 1;
                    self.money += self.model_value(b.kind);
                    self.pending_sfx |= SFX_DEMOLISHED;
                }
            }
            i += 1;
        }
        let mut j = 0usize;
        while j < self.rdus.len() {
            if !self.rdus[j].collected {
                let r = self.rdus[j].rdu;
                let d = dist_xz(vehicle.pos, [r.x as f32, r.y as f32, r.z as f32]);
                if d < RDU_COLLECT_RADIUS {
                    self.rdus[j].collected = true;
                    self.rdus_found += 1;
                    self.pending_sfx |= SFX_RDU;
                }
            }
            j += 1;
        }
        if matches!(self.objective, Objective::Laps(_)) {
            if let Some(entry) = level_entry(self.level) {
                if self.lap.step(
                    vehicle.pos[0] as i32,
                    vehicle.pos[2] as i32,
                    entry,
                    self.elapsed_frames,
                ) {
                    self.laps += 1;
                }
            }
        }
        // Completion rules from the objective functions in
        // `80262BF4` (see module docs). The type-1 rule is the
        // port stand-in for the carrier being blocked by
        // undestroyed buildings (GLOBAL_ASM `802C1AA0`): the
        // carrier must have arrived AND the counted buildings
        // must be destroyed. With no carrier (Shuttle Clear,
        // level 50) the counted total alone decides; a level
        // with no carrier and no counted buildings (Shuttle
        // Island, level 38) has no port-modelled completion
        // condition and can only time out.
        let done = match self.objective {
            Objective::ClearCarrierPath | Objective::ClearCarrierPathUnlocked => {
                if self.carrier.active {
                    self.carrier.arrived
                        && self.buildings_destroyed >= self.buildings_counted_total
                } else if self.buildings_counted_total > 0 {
                    self.buildings_destroyed >= self.buildings_counted_total
                } else {
                    // No carrier and no counted buildings:
                    // Shuttle Island (level 38) has 1 building,
                    // 0 counted and no carrier section (all
                    // zeros), so there is nothing to wait for
                    // and no counted set — the only thing to do
                    // is destroy all buildings. This arm is
                    // only reachable for type-0x01 levels with
                    // no carrier and no counted buildings
                    // (level 38 is the only one).
                    !self.buildings.is_empty()
                        && self.buildings_destroyed >= self.buildings.len() as u32
                }
            }
            Objective::DestroyCount(target) => self.buildings_destroyed >= target,
            Objective::DestroyCounted => {
                self.buildings_destroyed >= self.buildings_counted_total
            }
            Objective::Damage(target) => self.money >= target,
            Objective::FindRdus(target) => self.rdus_found >= target,
            Objective::Laps(target) => self.laps >= target,
        };
        if done {
            let time_tenths = self.time_tenths();
            let medal = medal_for(self.level, time_tenths, self.world_progress);
            self.outcome = Some(LevelOutcome::Completed { medal, time_tenths });
            self.pending_sfx |= SFX_COMPLETED;
            return;
        }
        if self.elapsed_frames > self.time_limit_frames {
            self.outcome = Some(LevelOutcome::FailedTimeout);
        }
    }
}

