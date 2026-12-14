//! Vehicle selection screen, port of `game/src/hd_front_end/CAEA0.c`
//! (`801E7000` build list, `801E74E8` select, `801E7598` per-frame).
//!
//! Grounded: the availability rule, the 380.0 vehicle spacing,
//! the camera lerp (0.1/frame, zoom starting at 4x the target),
//! the stick/dpad accumulator (0x2EE threshold, ±0xA/±0xB
//! edges, fire on even frames), the +4°/frame spin, the 570
//! cull distance, the sfx byte table (0x1DD0, big-endian bytes
//! 0x1D/0xD0 — the end-of-list sound is 0x1D, the move sound
//! 0xD0, exactly as the C reads them), the title text and its
//! flashing shadow wave, the fill colour 0xFFFCFFFC, and the
//! vehicle scale table (`802FDAC0`, `gfx.c:50`).
//!
//! Modelled (recorded in PLAN.md): the per-level vehicle mask
//! (`LevelData.unk2C`) is not in the C sources, so every vehicle
//! is treated as level-allowed and availability is the unlocked
//! mask only; the vehicle models are E5FA0-driven 3D models, so
//! the port draws a labelled placeholder per vehicle with the
//! exact scale and position; the frame gate uses the frames
//! since entering vehicle select (the decomp's `g_frameCount`
//! is reset per state by `hdPrepareStateTransition`).

use crate::input::{PadState, BUTTON_A, BUTTON_B, BUTTON_DLEFT, BUTTON_DRIGHT, BUTTON_START};
use crate::n64::tables::{VEHICLE_CAM_DIST, VEHICLE_CAM_Y, VEHICLE_NAMES, VEHICLE_SFX};

/// Vehicle scale table (`D_hd_code_802FDAC0[20]`, `gfx.c:50`).
pub const VEHICLE_SCALE: [f32; 20] = [
    2.0, 0.8, 1.4, 0.9, 0.6, 1.2, 0.075, 0.4, 0.9, 1.0, 0.85, 1.0, 1.2, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 0.0,
];

/// Spacing between vehicles on the x axis (`801E7000`).
pub const VEHICLE_SPACING: f32 = 380.0;
/// Cull distance: a vehicle is not rendered when
/// `|camX - vehicleX| >= 570` (`801E7598`).
pub const VEHICLE_CULL_DIST: f32 = 570.0;
/// Stick accumulator threshold (`802153E4` / `802153E6`).
pub const VEHICLE_ACCUM_THRESHOLD: i32 = 0x2EE;
/// Stick deflection thresholds: left `< -0xA`, right `>= 0xB`.
pub const VEHICLE_STICK_LEFT: i16 = -0xA;
pub const VEHICLE_STICK_RIGHT: i16 = 0xB;
/// Frame gate: input is ignored for the first 11 frames
/// (`g_frameCount >= 0xB`).
pub const VEHICLE_INPUT_FRAME: u32 = 0xB;
/// Spin speed of the selected vehicle, degrees per frame.
pub const VEHICLE_SPIN_SPEED: f32 = 4.0;
/// SFX byte pair (`802081A8 = 0x1DD0`): big-endian bytes
/// [0x1D, 0xD0].
pub const VEHICLE_SFX_AT_END: u8 = 0x1D;
pub const VEHICLE_SFX_MOVE: u8 = 0xD0;

/// Title text (`80208040`).
pub const VEHICLE_TITLE: &str = "SELECT VEHICLE!";
/// Title position and size (`drawTextSimple` args).
pub const VEHICLE_TITLE_X: i32 = 0x50;
pub const VEHICLE_TITLE_Y: i32 = 0x18;
pub const VEHICLE_TITLE_SIZE: i32 = 0x15;

/// The vehicle select screen's runtime state.
pub struct VehicleSelectState {
    /// Available vehicle ids, in list order (`802153C0`).
    pub available: [u8; 19],
    /// Number of available vehicles (`80211A6A`).
    pub count: usize,
    /// Current selection index (`80211A68`).
    pub index: usize,
    /// Current vehicle id (`803643D4`).
    pub vehicle: u8,
    /// Vehicle id at entry, restored on B (`802153E8`).
    pub entry_vehicle: u8,
    /// Camera x, current (`802153D8`) and target (`802153D4`).
    pub cam_x: f32,
    pub cam_target_x: f32,
    /// Camera zoom, current (`802153E0`) and target (`802153DC`).
    pub cam_zoom: f32,
    pub cam_target_zoom: f32,
    /// Spin angle of the selected vehicle (`802153F0`).
    pub spin_angle: f32,
    /// Left/right stick accumulators (`802153E4` / `802153E6`).
    pub accum_left: i32,
    pub accum_right: i32,
    /// Previous frame's stick x (`80370C2E`).
    pub prev_stick_x: i16,
    /// Frames since entering vehicle select.
    pub frame: u32,
    /// Shadow wave value (`802081B0`) and direction (`802081B4`).
    pub shadow: i32,
    pub shadow_dir: i32,
    /// State entered from (`80364A88`), for the B path.
    pub from_state: u64,
    /// Fade request (`fadeToFast` target): A/Start confirms
    /// into the level load via a fast fade, not an immediate
    /// transition (`801E7598`). The front end consumes this
    /// after `step()` and starts the fade.
    pub fade_to: Option<u64>,
    /// Last SFX id asked for (audio is Phase 3).
    pub last_sfx: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for VehicleSelectState {
    fn clone(&self) -> Self {
        Self {
            available: self.available.clone(),
            count: self.count.clone(),
            index: self.index.clone(),
            vehicle: self.vehicle.clone(),
            entry_vehicle: self.entry_vehicle.clone(),
            cam_x: self.cam_x.clone(),
            cam_target_x: self.cam_target_x.clone(),
            cam_zoom: self.cam_zoom.clone(),
            cam_target_zoom: self.cam_target_zoom.clone(),
            spin_angle: self.spin_angle.clone(),
            accum_left: self.accum_left.clone(),
            accum_right: self.accum_right.clone(),
            prev_stick_x: self.prev_stick_x.clone(),
            frame: self.frame.clone(),
            shadow: self.shadow.clone(),
            shadow_dir: self.shadow_dir.clone(),
            from_state: self.from_state.clone(),
            fade_to: self.fade_to.clone(),
            last_sfx: self.last_sfx.clone(),
        }
    }
}
impl core::fmt::Debug for VehicleSelectState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("VehicleSelectState")
            .field("available", &self.available)
            .field("count", &self.count)
            .field("index", &self.index)
            .field("vehicle", &self.vehicle)
            .field("entry_vehicle", &self.entry_vehicle)
            .field("cam_x", &self.cam_x)
            .field("cam_target_x", &self.cam_target_x)
            .field("cam_zoom", &self.cam_zoom)
            .field("cam_target_zoom", &self.cam_target_zoom)
            .field("spin_angle", &self.spin_angle)
            .field("accum_left", &self.accum_left)
            .field("accum_right", &self.accum_right)
            .field("prev_stick_x", &self.prev_stick_x)
            .field("frame", &self.frame)
            .field("shadow", &self.shadow)
            .field("shadow_dir", &self.shadow_dir)
            .field("from_state", &self.from_state)
            .field("fade_to", &self.fade_to)
            .field("last_sfx", &self.last_sfx)
            .finish()
    }
}

impl VehicleSelectState {
    pub fn new() -> VehicleSelectState {
        VehicleSelectState {
            available: [0u8; 19],
            count: 0,
            index: 0,
            vehicle: 0,
            entry_vehicle: 0,
            cam_x: 0.0,
            cam_target_x: 0.0,
            cam_zoom: 0.0,
            cam_target_zoom: 0.0,
            spin_angle: 0.0,
            accum_left: 0,
            accum_right: 0,
            prev_stick_x: 0,
            frame: 0,
            shadow: 0,
            shadow_dir: 1,
            from_state: 0,
            fade_to: None,
            last_sfx: 0,
        }
    }

    /// Build the available list (`801E7000`).
    ///
    /// A vehicle is available when the start player's unlocked
    /// mask has its bit AND the level allows it. The level mask
    /// (`LevelData.unk2C`) is not in the C sources, so the port
    /// treats every vehicle as level-allowed (modelled). The
    /// second condition (the other player's best-time record)
    /// only applies when the current player is not the start
    /// player; the port's menu always drives the start player,
    /// so it is always true here.
    ///
    /// Returns `count > 1`, exactly like the C function: the
    /// caller skips vehicle select (next = 0x2000) when it
    /// returns false.
    pub fn build(&mut self, unlocked_mask: u32, from_state: u64, current_state: u64, saved_vehicle: u8) -> bool {
        self.from_state = from_state;
        self.frame = 0;
        self.accum_left = 0;
        self.accum_right = 0;
        self.prev_stick_x = 0;
        self.shadow = 0;
        self.shadow_dir = 1;
        self.count = 0;
        let mut v = 0u8;
        while v < 19 {
            if unlocked_mask & (1u32 << v) != 0 {
                self.available[self.count] = v;
                self.count += 1;
            }
            v += 1;
        }
        // Default selection: middle of the list, or the saved
        // vehicle for the stats/in-level states.
        let mut sel = if self.count == 0 { 0 } else { (self.count - 1) / 2 };
        if current_state == 0x80 || current_state == 0x8000000 || current_state == 0x100 || current_state == 0x4 {
            let mut i = 0usize;
            while i < self.count {
                if self.available[i] == saved_vehicle {
                    sel = i;
                }
                i += 1;
            }
        }
        self.entry_vehicle = self.vehicle;
        self.select(sel);
        // Camera starts at the target x and 4x the target zoom.
        self.cam_x = self.cam_target_x;
        self.cam_zoom = self.cam_target_zoom * 4.0;
        self.count > 1
    }

    /// Select list index `i` (`801E74E8`): current vehicle,
    /// camera targets, selection sfx.
    pub fn select(&mut self, i: usize) {
        if self.count == 0 {
            return;
        }
        let i = if i >= self.count { self.count - 1 } else { i };
        self.index = i;
        self.vehicle = self.available[i];
        self.cam_target_x = (i as f32) * VEHICLE_SPACING;
        self.cam_target_zoom = VEHICLE_CAM_DIST[self.vehicle as usize];
        self.last_sfx = VEHICLE_SFX[self.vehicle as usize];
    }

    /// The x position of list index `i` (`80211A70`).
    pub fn vehicle_x(i: usize) -> f32 {
        (i as f32) * VEHICLE_SPACING
    }

    /// The y position of a vehicle (`8020816C`).
    pub fn vehicle_y(vehicle: u8) -> i16 {
        VEHICLE_CAM_Y[vehicle as usize]
    }

    /// The scale of a vehicle (`802FDAC0`).
    pub fn vehicle_scale(vehicle: u8) -> f32 {
        VEHICLE_SCALE[vehicle as usize]
    }

    /// The display name of the currently selected vehicle.
    pub fn selected_name(&self) -> &'static str {
        VEHICLE_NAMES[self.vehicle as usize]
    }

    /// Is list index `i` within the render cull distance?
    pub fn is_visible(&self, i: usize) -> bool {
        (self.cam_x - VehicleSelectState::vehicle_x(i)).abs() < VEHICLE_CULL_DIST
    }

    /// One frame of vehicle select (`801E7598`).
    ///
    /// Returns `Some(next_state)` when the screen exits via B
    /// (immediate: previous state, or world view). A/Start
    /// confirms via a fast fade to the level load (0x2000):
    /// that is reported in `fade_to`, not returned, because the
    /// transition only happens when the fade completes.
    pub fn step(&mut self, pad: &PadState, fading: bool) -> Option<u64> {
        let mut next: Option<u64> = None;
        if self.frame >= VEHICLE_INPUT_FRAME && !fading {
            if pad.pressed(BUTTON_A) || pad.pressed(BUTTON_START) {
                self.last_sfx = 0x1E;
                self.fade_to = Some(0x2000);
            } else if pad.pressed(BUTTON_B) {
                self.last_sfx = 0xDE;
                self.vehicle = self.entry_vehicle;
                if self.from_state == 0x80 || self.from_state == 0x8000000 {
                    next = Some(self.from_state);
                } else {
                    next = Some(0x4000);
                }
            }
        }
        // Stick left/right accumulation.
        if pad.stick_x < VEHICLE_STICK_LEFT && !fading {
            if self.prev_stick_x < VEHICLE_STICK_LEFT {
                if self.index > 0 {
                    self.accum_left -= pad.stick_x as i32;
                }
            } else {
                self.accum_left = VEHICLE_ACCUM_THRESHOLD;
            }
        }
        if pad.pressed(BUTTON_DLEFT) && !fading {
            self.accum_left = VEHICLE_ACCUM_THRESHOLD;
        }
        if pad.stick_x >= VEHICLE_STICK_RIGHT && !fading {
            if self.prev_stick_x >= VEHICLE_STICK_RIGHT {
                if self.index + 1 < self.count {
                    self.accum_right += pad.stick_x as i32;
                }
            } else {
                self.accum_right = VEHICLE_ACCUM_THRESHOLD;
            }
        }
        if pad.pressed(BUTTON_DRIGHT) && !fading {
            self.accum_right = VEHICLE_ACCUM_THRESHOLD;
        }
        // Fire on even frames (`8035805C == 0`).
        if self.frame % 2 == 0 {
            if self.accum_left >= VEHICLE_ACCUM_THRESHOLD {
                self.last_sfx = if self.index == 0 {
                    VEHICLE_SFX_AT_END
                } else {
                    VEHICLE_SFX_MOVE
                };
                if self.index != 0 {
                    self.select(self.index - 1);
                }
                self.accum_left -= VEHICLE_ACCUM_THRESHOLD;
            }
            if self.accum_right >= VEHICLE_ACCUM_THRESHOLD {
                self.last_sfx = if self.index + 1 == self.count {
                    VEHICLE_SFX_AT_END
                } else {
                    VEHICLE_SFX_MOVE
                };
                if self.index + 1 != self.count {
                    self.select(self.index + 1);
                }
                self.accum_right -= VEHICLE_ACCUM_THRESHOLD;
            }
        }
        // Camera lerp (0.1/frame toward the targets).
        self.cam_x += (self.cam_target_x - self.cam_x) * 0.1;
        self.cam_zoom += (self.cam_target_zoom - self.cam_zoom) * 0.1;
        // Selected vehicle spins +4°/frame.
        self.spin_angle = (self.spin_angle + VEHICLE_SPIN_SPEED) % 360.0;
        // Flashing title shadow wave (every 20th frame window).
        if ((self.frame % 20) * 0x3C) / 60 < 0x10 {
            self.shadow += self.shadow_dir * 0x1E;
            if self.shadow >= 0x100 {
                self.shadow -= 0x3C;
                self.shadow_dir = -self.shadow_dir;
            }
            if self.shadow < 0 {
                self.shadow += 0x3C;
                self.shadow_dir = -self.shadow_dir;
            }
        }
        self.prev_stick_x = pad.stick_x;
        self.frame += 1;
        next
    }
}

