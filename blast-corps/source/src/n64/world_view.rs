//! World view / level select, port of `game/src/hd_front_end/DC3D0.c`
//! (`801F8530` setup, `801F885C` change level, `801F8980`
//! per-frame, `801FC5B8` focus interpolation).
//!
//! Grounded: the phase machine (0 zoom-in 6250→925 at -200/frame,
//! 1 ready, 2 zoom-in 925→300 at -50/frame), the stick gate
//! (mag² >= 0x5DD with re-arm below 1500, cooldown 8021AB2C,
//! yoshi idle), the A/Start select (deferred via 8021AB2E while
//! the focus is moving), the B quit path (`fadeToFast` bit 62),
//! the focus state machine (0 ready, 1 setup, 2 interpolate
//! with `t += 0.4/duration`, ready at t > 1), the cooldown
//! recharge (+0x20/frame in phase 1 while ready, capped 0xFF),
//! the angle counter (0xA/frame in phase 0, -0x19 in phase 2,
//! 0xFF in phase 1), the special tutorial levels in `80299FE8`
//! (0x26, 0x37, 0x1C, 0x35, 0x7, 0x13 → bit 44), and the
//! perspective (45°, near 100, far 20000, translate (0,-50,0)).
//!
//! Modelled (recorded in PLAN.md): the level coordinates
//! (`LevelData.unk24/unk28/unk2C`) and the area function
//! (`80264BA4`) are not in the C sources, so the focus-flight
//! duration uses a fixed 8-frame flight (the C computes
//! clamp(distance/32, 3, 15) from the coordinates), the
//! next-level direction uses index order (stick up/right →
//! next level, down/left → previous level) instead of the
//! geographic nearest level, the area is reported as 6
//! (unknown) so no area-change re-zoom or music switch fires,
//! and the default next state after a select is pre-level
//! stats (0x80) — `801ECA50` is GLOBAL_ASM.

use crate::input::{PadState, BUTTON_A, BUTTON_B, BUTTON_START};
use crate::n64::tables::LEVEL_NAMES;

/// Number of levels on the world map.
pub const WORLD_LEVEL_COUNT: u8 = 60;
/// Zoom-in start distance (`8021A918` init).
pub const WORLD_DIST_START: f32 = 6250.0;
/// Ready distance (phase 0 → 1).
pub const WORLD_DIST_READY: f32 = 925.0;
/// Selected distance (phase 2 end).
pub const WORLD_DIST_SELECTED: f32 = 300.0;
/// Phase 0 zoom speed (per frame).
pub const WORLD_ZOOM_SPEED_0: f32 = 200.0;
/// Phase 2 zoom speed (per frame).
pub const WORLD_ZOOM_SPEED_2: f32 = 50.0;
/// Stick magnitude² gate (0x5DD) and re-arm level (1500).
pub const WORLD_STICK_GATE: i32 = 0x5DD;
pub const WORLD_STICK_REARM: i32 = 1500;
/// Focus-flight step numerator (0.4 / duration per frame).
pub const WORLD_FOCUS_STEP: f32 = 0.4;
/// Modelled focus-flight duration in frames (see module header).
pub const WORLD_FOCUS_DURATION: f32 = 8.0;

/// Tutorial levels (`80299FE8`): selecting one of these goes
/// to the tutorial state (bit 44) instead of the level flow.
pub const WORLD_TUTORIAL_LEVELS: [u8; 6] = [0x26, 0x37, 0x1C, 0x35, 0x7, 0x13];

/// Next state after selecting a level (`80299FE8` +
/// `801ECA50`, CCAE0.c:1033): tutorial levels go to bit 44; a
/// finished level goes to pre-level stats (0x80); a level whose
/// type has 0x81 bits goes to 0x800; every other level goes to
/// vehicle select (0x20000000) directly — pre-level stats is
/// only the replay path for finished levels.
pub fn next_state_after_select(level: u8, finished: bool, level_type: u8) -> u64 {
    if WORLD_TUTORIAL_LEVELS.contains(&level) {
        0x100000000000
    } else if finished {
        0x80
    } else if level_type & 0x81 != 0 {
        0x800
    } else {
        0x20000000
    }
}

/// The world view's runtime state.
pub struct WorldViewState {
    /// Current level (`8021A905`).
    pub level: u8,
    /// Previous level (`8021A904`).
    pub prev_level: u8,
    /// Display level, flips halfway through a flight
    /// (`8021A908`).
    pub display_level: u8,
    /// Next level in the stick direction (`8021A907`, -1 none).
    pub next_level: i16,
    /// Phase (`8021A924`): 0 zoom-in, 1 ready, 2 zoom-to-level.
    pub phase: u8,
    /// Camera distance (`8021A918`).
    pub distance: f32,
    /// Angle counter (`8021AB21`).
    pub angle_counter: i32,
    /// Focus state (`8021A926`): 0 ready, 1 setup, 2 moving.
    pub focus: u8,
    /// Focus interpolation t (`8021A8E8`).
    pub focus_t: f32,
    /// Focus-flight duration (`8021A8C0`).
    pub focus_duration: f32,
    /// Stick-move cooldown (`8021AB2C`).
    pub cooldown: i32,
    /// Stick re-arm flag (`8021A930`).
    pub rearmed: bool,
    /// Deferred select (`8021AB2E`).
    pub deferred: bool,
    /// Banner fade (`8021AB28`).
    pub banner_fade: f32,
    /// Frame at which phase 1 began (`8021AB24`).
    pub phase1_frame: u32,
    /// Frames since entering the world view.
    pub frame: u32,
    /// Fade request (`fadeToFast` target): B quits to the
    /// quit-game state via a fast fade, not an immediate
    /// transition (`801F8980`). The front end consumes this
    /// after `step()` and starts the fade.
    pub fade_to: Option<u64>,
    /// Last SFX id asked for (audio is Phase 3).
    pub last_sfx: u8,
    /// Whether the current level is finished (`LEVEL_FINISHED`)
    /// and its type (`802E8F94[level].unk0`), for
    /// `801ECA50`. Set by the front end via `set_level_info`;
    /// defaults are a fresh level of the modelled type 2.
    pub level_finished: bool,
    pub level_type: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for WorldViewState {
    fn clone(&self) -> Self {
        Self {
            level: self.level.clone(),
            prev_level: self.prev_level.clone(),
            display_level: self.display_level.clone(),
            next_level: self.next_level.clone(),
            phase: self.phase.clone(),
            distance: self.distance.clone(),
            angle_counter: self.angle_counter.clone(),
            focus: self.focus.clone(),
            focus_t: self.focus_t.clone(),
            focus_duration: self.focus_duration.clone(),
            cooldown: self.cooldown.clone(),
            rearmed: self.rearmed.clone(),
            deferred: self.deferred.clone(),
            banner_fade: self.banner_fade.clone(),
            phase1_frame: self.phase1_frame.clone(),
            frame: self.frame.clone(),
            fade_to: self.fade_to.clone(),
            last_sfx: self.last_sfx.clone(),
            level_finished: self.level_finished.clone(),
            level_type: self.level_type.clone(),
        }
    }
}
impl core::fmt::Debug for WorldViewState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WorldViewState")
            .field("level", &self.level)
            .field("prev_level", &self.prev_level)
            .field("display_level", &self.display_level)
            .field("next_level", &self.next_level)
            .field("phase", &self.phase)
            .field("distance", &self.distance)
            .field("angle_counter", &self.angle_counter)
            .field("focus", &self.focus)
            .field("focus_t", &self.focus_t)
            .field("focus_duration", &self.focus_duration)
            .field("cooldown", &self.cooldown)
            .field("rearmed", &self.rearmed)
            .field("deferred", &self.deferred)
            .field("banner_fade", &self.banner_fade)
            .field("phase1_frame", &self.phase1_frame)
            .field("frame", &self.frame)
            .field("fade_to", &self.fade_to)
            .field("last_sfx", &self.last_sfx)
            .field("level_finished", &self.level_finished)
            .field("level_type", &self.level_type)
            .finish()
    }
}

impl WorldViewState {
    pub fn new() -> WorldViewState {
        WorldViewState {
            level: 0,
            prev_level: 0,
            display_level: 0,
            next_level: -1,
            phase: 0,
            distance: WORLD_DIST_START,
            angle_counter: 0,
            focus: 1,
            focus_t: 0.0,
            focus_duration: WORLD_FOCUS_DURATION,
            cooldown: 0,
            rearmed: false,
            deferred: false,
            banner_fade: 0.0,
            phase1_frame: 0,
            frame: 0,
            fade_to: None,
            last_sfx: 0,
            level_finished: false,
            level_type: 2,
        }
    }

    /// The current level's finished/type info, for `801ECA50`.
    /// The front end sets this when the level changes.
    pub fn set_level_info(&mut self, finished: bool, level_type: u8) {
        self.level_finished = finished;
        self.level_type = level_type;
    }

    /// Setup (`801F8530`): centre on `level`, zoom from 6250.
    pub fn setup(&mut self, level: u8) {
        self.level = level;
        self.prev_level = level;
        self.display_level = level;
        self.next_level = -1;
        self.phase = 0;
        self.distance = WORLD_DIST_START;
        self.angle_counter = 0;
        self.focus = 1;
        self.focus_t = 0.0;
        self.focus_duration = WORLD_FOCUS_DURATION;
        self.cooldown = 0;
        self.rearmed = false;
        self.deferred = false;
        self.banner_fade = 0.0;
        self.phase1_frame = 0;
        self.frame = 0;
        self.last_sfx = 0;
        // `801F885C(level)`: the level's area differs from the
        // initial area 6 in the C code, so the first view always
        // starts in phase 0 at distance 6250 — which is the
        // state set above.
    }

    /// Change level (`801F885C`): the new level becomes current.
    /// The area-change re-zoom is modelled: the port's area is
    /// always 6 (unknown), so a move never re-zooms — the focus
    /// flight carries the camera instead (see the module header).
    pub fn change_level(&mut self, level: u8) {
        self.level = level;
    }

    /// The display name of the current level.
    pub fn level_name(&self) -> &'static str {
        LEVEL_NAMES[self.level as usize]
    }

    /// The display name of the level in the stick direction.
    pub fn next_level_name(&self) -> &'static str {
        if self.next_level < 0 {
            ""
        } else {
            LEVEL_NAMES[self.next_level as usize]
        }
    }

    /// Compute the next level from the stick direction
    /// (modelled: index order — up/right → next level,
    /// down/left → previous level; the C code picks the
    /// geographically nearest level in the stick direction
    /// from the LevelData coordinates).
    pub fn compute_next_level(&mut self, stick_x: i16, stick_y: i16) {
        if stick_x == 0 && stick_y == 0 {
            self.next_level = -1;
            return;
        }
        // The C code uses the stick angle (8028BBF4); the port
        // uses the dominant axis.
        if stick_x.abs() >= stick_y.abs() {
            if stick_x > 0 {
                self.next_level = if self.level >= WORLD_LEVEL_COUNT - 1 {
                    -1
                } else {
                    (self.level + 1) as i16
                };
            } else {
                self.next_level = if self.level == 0 {
                    -1
                } else {
                    (self.level - 1) as i16
                };
            }
        } else if stick_y > 0 {
            self.next_level = if self.level >= WORLD_LEVEL_COUNT - 1 {
                -1
            } else {
                (self.level + 1) as i16
            };
        } else {
            self.next_level = if self.level == 0 {
                -1
            } else {
                (self.level - 1) as i16
            };
        }
    }

    /// One frame of the world view (`801F8980`).
    ///
    /// Returns `Some(next_state)` when the screen exits by
    /// selecting a level (A/Start → `next_state_after_select`
    /// once the phase-2 zoom finishes). B quits to the
    /// quit-game state via a fast fade: that is reported in
    /// `fade_to`, not returned, because the transition only
    /// happens when the fade completes. `fading` is
    /// `areWeFading()`; `yoshi_idle` is `8036BB1C == 1`.
    pub fn step(&mut self, pad: &PadState, fading: bool, yoshi_idle: bool) -> Option<u64> {
        let mut next: Option<u64> = None;
        // A/Start select (or a deferred select).
        if self.deferred
            || (!fading
                && self.phase == 1
                && (pad.pressed(BUTTON_A) || pad.pressed(BUTTON_START)))
        {
            if self.focus == 0 {
                self.last_sfx = 0x1E;
                self.phase = 2;
                self.deferred = false;
                next = None;
            } else {
                self.deferred = true;
            }
        }
        // B quits to the quit-game state (via a fast fade).
        if pad.pressed(BUTTON_B) && !fading && self.phase == 1 {
            self.last_sfx = 0xDE;
            self.fade_to = Some(0x4000000000000000);
        }
        // Stick magnitude and re-arm.
        let mag2 = (pad.stick_x as i32) * (pad.stick_x as i32)
            + (pad.stick_y as i32) * (pad.stick_y as i32);
        if mag2 < WORLD_STICK_REARM {
            self.rearmed = true;
        }
        if pad.stick_x != 0 || pad.stick_y != 0 {
            self.compute_next_level(pad.stick_x, pad.stick_y);
        }
        // Stick move.
        if mag2 >= WORLD_STICK_GATE
            && self.rearmed
            && self.next_level >= 0
            && self.cooldown == 0xFF
            && self.phase == 1
            && yoshi_idle
        {
            self.rearmed = false;
            self.prev_level = self.level;
            let target = self.next_level as u8;
            self.change_level(target);
            self.focus = 1;
            self.banner_fade = 1.0;
            self.last_sfx = 0x3F;
        }
        // Focus state machine (`801FC5B8`).
        match self.focus {
            1 => {
                // Setup: compute the flight. The C code derives
                // the duration from the level coordinates
                // (clamp(distance/32, 3, 15)); the port uses the
                // modelled fixed duration.
                self.focus_duration = WORLD_FOCUS_DURATION;
                self.focus_t = 0.0;
                if self.prev_level != self.level {
                    self.focus = 2;
                } else {
                    self.focus = 0;
                }
            }
            2 => {
                self.focus_t += WORLD_FOCUS_STEP / self.focus_duration;
                if self.focus_t > 1.0 {
                    self.focus = 0;
                    self.focus_t = 1.0;
                }
                // Cooldown mirrors the flight progress:
                // |0.5 - t| * 510 (0xFF at the ends, ~0 mid-flight).
                self.cooldown = ((0.5f32 - self.focus_t).abs() * 510.0) as i32;
                if self.focus_t >= 0.5 {
                    self.display_level = self.level;
                }
            }
            _ => {}
        }
        // Phase machine.
        match self.phase {
            0 => {
                if self.angle_counter + 0xA >= 0x100 {
                    self.angle_counter = -1;
                } else {
                    self.angle_counter += 0xA;
                }
                self.distance -= WORLD_ZOOM_SPEED_0;
                if self.distance <= WORLD_DIST_READY {
                    self.phase = 1;
                    self.distance = WORLD_DIST_READY;
                    self.phase1_frame = self.frame;
                }
            }
            2 => {
                self.distance -= WORLD_ZOOM_SPEED_2;
                if self.angle_counter - 0x19 < 0 {
                    self.angle_counter = 0;
                } else {
                    self.angle_counter -= 0x19;
                }
                if self.cooldown - 0x40 < 0 {
                    self.cooldown = 0;
                } else {
                    self.cooldown -= 0x40;
                }
                if self.distance <= WORLD_DIST_SELECTED {
                    next = Some(next_state_after_select(
                        self.level,
                        self.level_finished,
                        self.level_type,
                    ));
                }
            }
            _ => {
                // Phase 1: angle counter is 0xFF; the cooldown
                // recharges +0x20/frame while the focus is ready.
                self.angle_counter = 0xFF;
                if self.focus == 0 {
                    if self.cooldown + 0x20 >= 0x100 {
                        self.cooldown = 0xFF;
                    } else {
                        self.cooldown += 0x20;
                    }
                }
            }
        }
        self.frame += 1;
        next
    }
}

