//! Front-end state machine, port of the Thread3 master switch
//! (`game/src/hd_code/hd.c`, the `while (g_nextGameState == 0)`
//! loop and the state-entry switch), the menu driver
//! (`game/src/hd_front_end/E2830.c`, `801FE990`), the fade
//! model (`game/src/hd_code/30430.c`, `80274BF0` / `fadeTo` /
//! `fadeToFast`), the music-track selector (`80261A44`), the
//! global Start/A handler (`hd.c:1612`), and the attract-mode
//! loop.
//!
//! Grounded: every state-entry action implemented here, the
//! driver selection/wait switches, the fade constants and
//! masks, the music-track table for the constant tracks, the
//! attract loop, and the `80299FE8` tutorial levels.
//!
//! Modelled (recorded in PLAN.md):
//! - The level type (`802E8F94[level].unk0`) and level
//!   coordinates (`LevelData`) are not in the C sources, so
//!   `level_type()` returns 2 for every level (a normal
//!   mission level) and the world-view focus flight uses a
//!   fixed 8-frame flight; the area function (`80264BA4`) is
//!   GLOBAL_ASM, so the area is reported as 6 (unknown) and
//!   no area-change re-zoom or music switch fires.
//! - The attract demo is a timed placeholder (600 frames per
//!   demo) — the real demo playback is in-game code (Phase 3).
//! - The name-entry input loop (`801EA93C` / `801EAA7C`) is a
//!   simple confirm/cancel model: A confirms the default name,
//!   B cancels back to player select.
//! - The promotion exit is modelled as A after the 0x91-frame
//!   hold returning to post-level stats.
//! - `801EA278`, `801E8DCC`, `801E8C40`, `801E8EB8`,
//!   `801EC30C`, `801EC288`, `801F8228`, `801EA4B8`,
//!   `801EA6E8`, `801EA108`, `80200714`, `8025D184`,
//!   `802A0700`, `801ECE9C`, `8028B3E0`, `80295E50`,
//!   `8025B9D0`, `801F885C`'s music/sfx side effects and the
//!   stats helpers (`801EE800`, `801EF1E0`, `801F55D8`,
//!   `801ECB18`, `802995F0`) are recorded calls: the port
//!   keeps their state effects (banners, screens, timers)
//!   and records their sfx/music ids, but the 3D/audio work
//!   itself is Phase 3.

use crate::input::{PadState, BUTTON_A, BUTTON_B, BUTTON_START};
use crate::n64::intro::{IntroState, TitleState, INTRO_NINTENDO, INTRO_RARE};
use crate::n64::pak::{MemSave, PakState, PAK_CMD_22, PAK_CMD_DELETE_OTHER, PAK_CMD_EEPROM_PROBE, PAK_CMD_INIT, PAK_CMD_PROBE, PAK_CMD_PUT_SEMAPHORE_INVALID, PAK_CMD_PUT_SEMAPHORE_VALID, PAK_CMD_READ_EEPROM_TIMES, PAK_CMD_READ_LEVEL_TIMES, PAK_CMD_READ_PLAYER_INFO, PAK_CMD_READ_RECORDS, PAK_CMD_WRITE_PLAYER_INFO};
use crate::n64::tables::RANK_NAMES;
use crate::n64::vehicle_select::VehicleSelectState;
use crate::n64::world_view::WorldViewState;
use crate::n64::yoshi::{yoshi_ffs, YoshiState, YOSHI_DEMAND_OFF, YOSHI_DEMAND_SHOW};

/// Menu-driver dispatch mask (`hd.c`: current &
/// `0xC9FD8FE7DBFF8080` → `801FE990`).
pub const MENU_DRIVER_MASK: u64 = 0xC9FD_8FE7_DBFF_8080;
/// Yoshi-wait gate mask (`801FE990`).
pub const YOSHI_WAIT_MASK: u64 = 0x81D9_8365_83B2_8000;
/// Pak-confirm mask (`801FE990` top block).
pub const PAK_CONFIRM_MASK: u64 = 0x800_1000_0000;

/// Stats-screen ids by `yoshiFFS(stats_mode)`
/// (`D_hd_code_802F4868[8]`).
pub const STATS_SCREENS: [u16; 8] = [0x0F, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10];

/// Level type (`802E8F94[level].unk0`), modelled: every level
/// is a normal mission level (type 2). Type 1 is the
/// record-carrying level type; 0x20/0x80 are the other types
/// seen in the decomp. The real table is a data-segment
/// extraction (Phase 3).
pub fn level_type(_level: u8) -> u8 {
    2
}

/// Fade rate constant (`802FA930 = 8.0`, the fade-in rate).
pub const FADE_IN_RATE: f32 = 8.0;
/// `fadeTo` rate numerator (4.25 / duration).
pub const FADE_RATE_NUM: f32 = 4.25;

/// The fade state (`30430.c`).
pub struct FadeState {
    /// Current overlay alpha (0 = clear, 0xFF = black).
    pub alpha: u8,
    /// Fade target state (0 = no fade in progress).
    pub target: u64,
    /// Per-frame alpha rate for the fade-out.
    pub rate: f32,
    /// Fade start counter.
    pub start: u32,
    /// Saved yoshi demand, restored when the fade-in ends.
    pub saved_demand: u16,
    /// The fade counter (retraces).
    pub counter: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for FadeState {
    fn clone(&self) -> Self {
        Self {
            alpha: self.alpha.clone(),
            target: self.target.clone(),
            rate: self.rate.clone(),
            start: self.start.clone(),
            saved_demand: self.saved_demand.clone(),
            counter: self.counter.clone(),
        }
    }
}
impl core::fmt::Debug for FadeState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FadeState")
            .field("alpha", &self.alpha)
            .field("target", &self.target)
            .field("rate", &self.rate)
            .field("start", &self.start)
            .field("saved_demand", &self.saved_demand)
            .field("counter", &self.counter)
            .finish()
    }
}

impl FadeState {
    pub fn new() -> FadeState {
        FadeState {
            alpha: 0,
            target: 0,
            rate: 0.0,
            start: 0,
            saved_demand: 0,
            counter: 0,
        }
    }

    /// Is a fade in progress? (`areWeFading()`).
    pub fn are_we_fading(&self) -> bool {
        self.target != 0
    }

    /// Is a yoshi demand saved? (`802753F8()`).
    pub fn has_saved_demand(&self) -> bool {
        self.saved_demand != 0
    }

    /// `fadeTo(target, duration)`: asserts no fade is in
    /// progress (the port ignores a request while fading).
    /// Returns true when the music should fade out (the
    /// `80261570(0.0)` call in the C code).
    pub fn fade_to(&mut self, target: u64, duration: f32, current: u64) -> bool {
        if self.target != 0 {
            return false;
        }
        self.target = target;
        self.rate = FADE_RATE_NUM / duration;
        self.start = self.counter;
        !(target & 0x4000_0000_0800_04C2 != 0) && !(current & 0x4000_0000_0004_0000 != 0)
    }

    /// `fadeToFast(target)` = `fadeTo(target, 0.25)`.
    pub fn fade_to_fast(&mut self, target: u64, current: u64) -> bool {
        self.fade_to(target, 0.25, current)
    }

    /// Entry initialisation (`80274BF0` at frameCount == 0).
    /// States in the first mask start faded to black
    /// (alpha 0xFF); states in the second mask save the yoshi
    /// demand (the caller then hides the window with
    /// `yoshiShow(0)`). Returns true when a demand was saved.
    pub fn begin_state(&mut self, current: u64, demand: u16, level: u8) -> bool {
        if current & 0x4055_8001_0004_0000 != 0
            || (current & 0x1801 != 0 && level == 50)
        {
            self.alpha = 0xFF;
        } else {
            self.alpha = 0;
        }
        if current & 0x5180_0100_0400_00 != 0 {
            self.saved_demand = demand;
            self.start = self.counter;
            return true;
        }
        false
    }

    /// One frame of the fade (`80274BF0`). Returns the target
    /// state when a fade-out completes, else 0. `restore` is
    /// called by the caller when the fade-in completes (to
    /// re-show the saved yoshi demand); the port returns the
    /// saved demand here instead.
    pub fn step(&mut self) -> (u64, u16) {
        self.counter += 1;
        if self.target != 0 {
            let elapsed = (self.counter - self.start) as f32;
            let v = elapsed * self.rate;
            if v >= 255.0 {
                self.alpha = 0xFF;
                let target = self.target;
                self.target = 0;
                return (target, 0);
            }
            self.alpha = v as u8;
            return (0, 0);
        }
        if self.alpha != 0 {
            let elapsed = (self.counter - self.start) as f32;
            let v = 255.0 - elapsed * FADE_IN_RATE;
            if v <= 0.0 {
                self.alpha = 0;
                let saved = self.saved_demand;
                self.saved_demand = 0;
                return (0, saved);
            }
            self.alpha = v as u8;
        }
        (0, 0)
    }
}

/// Music-track selector (`80261A44`). Returns the track id to
/// play, or 0 when the track is unchanged. The level tracks come
/// from `music.c` `802E8D8C` (`LEVEL_TUNE`); the fade-only
/// states are reported by `music_fade_out()`. State
/// 0x4000000000000000 is a C no-op (neither a track nor a
/// fade). The 0x4 and 0x100000000000 states force a replay
/// even when the track is unchanged (sp26) — `apply_music`
/// records that in `music_force_replay`.
pub fn music_track_for(state: u64, level: u8, level_is_area3: bool) -> u8 {
    match state {
        0x2 => 0x11,
        0x40 => 0xA,
        0x800 | 0x1000 => 3,
        0x10000 | 0x40000 | 0x100000000 | 0x200000000 | 0x20000 | 0x40000000000000 => 0x21,
        0x8000000 => 0xE,
        0x40000000 => 0xF,
        0x4000 | 0x80 => {
            if level_is_area3 {
                0xC
            } else {
                0x13
            }
        }
        0x20000000 => 0x1D,
        0x10000000000000 => 0x28,
        0x2000 => {
            // Falls through to the 0x4 case when the level
            // type is 1 (`LevelData.unk0`, the table
            // `level_type` field); otherwise it fades.
            if crate::n64::leveldata::level_entry(level)
                .map(|e| e.level_type)
                .unwrap_or(0)
                == 1
            {
                crate::n64::audio::LEVEL_TUNE[level as usize]
            } else {
                0
            }
        }
        0x4 | 0x100000000000 => crate::n64::audio::LEVEL_TUNE[level as usize],
        _ => 0,
    }
}

/// States for which `80261A44` fades the music out instead of
/// selecting a track: 0x80000000, 0x4000000000000,
/// STATE_LEVELS_COMPLETED (0x800000000000), and 0x2000 when
/// the level type is not 1 (it falls through to the level
/// tune when it is 1).
pub fn music_fade_out(state: u64, level: u8) -> bool {
    match state {
        0x80000000 | 0x4000000000000 | 0x800000000000 => true,
        0x2000 => {
            crate::n64::leveldata::level_entry(level)
                .map(|e| e.level_type)
                .unwrap_or(0)
                != 1
        }
        _ => false,
    }
}

/// The front-end state machine.
pub struct FrontEnd {
    /// Current game state (`g_currentGameState`).
    pub current: u64,
    /// Next game state (`g_nextGameState`).
    pub next: u64,
    /// Pending next state (`80364AA0`).
    pub pending_next: u64,
    /// Previous game state (`80364A88`).
    pub previous: u64,
    /// Per-state frame counter (`g_frameCount`, reset on entry).
    pub frame_count: u64,
    /// Global frame counter (`D_803156C4`, never reset).
    pub global_frame: u64,
    /// Current player (`playerNumber`).
    pub player_number: u8,
    /// Start player (`g_playerNumberAtStart`).
    pub player_number_at_start: u8,
    /// Saved start player (`80364AE9`).
    pub player_at_start_saved: u8,
    /// Current level (`g_currentLevel`).
    pub current_level: u8,
    /// Current vehicle (`803643D4`).
    pub vehicle: u8,
    /// Yoshi UI engine.
    pub yoshi: YoshiState,
    /// Fade state.
    pub fade: FadeState,
    /// Intro state.
    pub intro: IntroState,
    /// Title state.
    pub title: TitleState,
    /// Vehicle select state.
    pub vehicle_select: VehicleSelectState,
    /// World view state.
    pub world_view: WorldViewState,
    /// Controller Pak state.
    pub pak: PakState<MemSave>,
    /// Current music track (`80364A70`).
    pub music_track: u8,
    /// The selector forced a replay of the current track
    /// (0x4 / 0x100000000000, sp26 in `80261A44`).
    pub music_force_replay: bool,
    /// Music fading out (`80261570(0.0)` requested).
    pub music_fading_out: bool,
    /// EEPROM mode (`D_802E8BF8`): pak vs EEPROM save path.
    pub eeprom_mode: bool,
    /// No-EEPROM flag (`D_8039C541`).
    pub no_eeprom: bool,
    /// EEPROM present (`D_8039C4B4` probe result).
    pub eeprom_present: bool,
    /// Pak init ok (`D_8021AB70`): last pak init result == 0.
    pub pak_ok: bool,
    /// Pak file list non-empty (`801F73FC`, `80218D28`).
    pub file_list_nonempty: bool,
    /// Selected file (`8021AB74`).
    pub file_selection: u16,
    /// Last yoshi selection consumed (`8021AB76`).
    pub last_selection: u16,
    /// Attract index (`802E8BEC`).
    pub attract_index: i32,
    /// Attract flag (`802E8BF0`).
    pub attract_flag: u8,
    /// Attract demo running (`80366A18`).
    pub attract_demo_running: bool,
    /// Attract demo frame counter (modelled demo length).
    pub attract_demo_frame: u32,
    /// Attract demo level (`8025B9D0` result).
    pub attract_demo_level: u8,
    /// World-view initialised (`80365065`).
    pub world_view_init: bool,
    /// Player exists (`80365060[player]`).
    pub player_exists: [bool; 4],
    /// Save pending (`saveIt[player]`).
    pub save_it: [u8; 4],
    /// Stats mode (`80364AA8` = level type).
    pub stats_mode: u32,
    /// Promotion pending (`80364A60`).
    pub promotion_pending: u8,
    /// Promotion timer (`80364A64`).
    pub promotion_timer: u16,
    /// Promotion frame counter (modelled).
    pub promotion_frame: u32,
    /// Return state (`8021A830`).
    pub return_state: u64,
    /// Backdrop arg (`80200714`).
    pub backdrop_arg: u8,
    /// Level load requested (0x2000 entered; Phase 3 consumes).
    pub level_load_requested: bool,
    /// Name-entry buffer (modelled `801EA93C`).
    pub name_buffer: [u8; 8],
    /// Last SFX id asked for (audio is Phase 3).
    pub last_sfx: u8,
    /// Last pak command result (for the driver's top block).
    pub pak_last_result: i32,
    /// Pak sfx 0x73 played for the current pak-confirm state.
    pub pak_sfx_played: bool,
    /// `802154B0` (modelled: 0).
    pub menu_flag_802154b0: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for FrontEnd {
    fn clone(&self) -> Self {
        Self {
            current: self.current.clone(),
            next: self.next.clone(),
            pending_next: self.pending_next.clone(),
            previous: self.previous.clone(),
            frame_count: self.frame_count.clone(),
            global_frame: self.global_frame.clone(),
            player_number: self.player_number.clone(),
            player_number_at_start: self.player_number_at_start.clone(),
            player_at_start_saved: self.player_at_start_saved.clone(),
            current_level: self.current_level.clone(),
            vehicle: self.vehicle.clone(),
            yoshi: self.yoshi.clone(),
            fade: self.fade.clone(),
            intro: self.intro.clone(),
            title: self.title.clone(),
            vehicle_select: self.vehicle_select.clone(),
            world_view: self.world_view.clone(),
            pak: self.pak.clone(),
            music_track: self.music_track.clone(),
            music_force_replay: self.music_force_replay.clone(),
            music_fading_out: self.music_fading_out.clone(),
            eeprom_mode: self.eeprom_mode.clone(),
            no_eeprom: self.no_eeprom.clone(),
            eeprom_present: self.eeprom_present.clone(),
            pak_ok: self.pak_ok.clone(),
            file_list_nonempty: self.file_list_nonempty.clone(),
            file_selection: self.file_selection.clone(),
            last_selection: self.last_selection.clone(),
            attract_index: self.attract_index.clone(),
            attract_flag: self.attract_flag.clone(),
            attract_demo_running: self.attract_demo_running.clone(),
            attract_demo_frame: self.attract_demo_frame.clone(),
            attract_demo_level: self.attract_demo_level.clone(),
            world_view_init: self.world_view_init.clone(),
            player_exists: self.player_exists.clone(),
            save_it: self.save_it.clone(),
            stats_mode: self.stats_mode.clone(),
            promotion_pending: self.promotion_pending.clone(),
            promotion_timer: self.promotion_timer.clone(),
            promotion_frame: self.promotion_frame.clone(),
            return_state: self.return_state.clone(),
            backdrop_arg: self.backdrop_arg.clone(),
            level_load_requested: self.level_load_requested.clone(),
            name_buffer: self.name_buffer.clone(),
            last_sfx: self.last_sfx.clone(),
            pak_last_result: self.pak_last_result.clone(),
            pak_sfx_played: self.pak_sfx_played.clone(),
            menu_flag_802154b0: self.menu_flag_802154b0.clone(),
        }
    }
}
impl core::fmt::Debug for FrontEnd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FrontEnd")
            .field("current", &self.current)
            .field("next", &self.next)
            .field("pending_next", &self.pending_next)
            .field("previous", &self.previous)
            .field("frame_count", &self.frame_count)
            .field("global_frame", &self.global_frame)
            .field("player_number", &self.player_number)
            .field("player_number_at_start", &self.player_number_at_start)
            .field("player_at_start_saved", &self.player_at_start_saved)
            .field("current_level", &self.current_level)
            .field("vehicle", &self.vehicle)
            .field("yoshi", &self.yoshi)
            .field("fade", &self.fade)
            .field("intro", &self.intro)
            .field("title", &self.title)
            .field("vehicle_select", &self.vehicle_select)
            .field("world_view", &self.world_view)
            .field("pak", &self.pak)
            .field("music_track", &self.music_track)
            .field("music_force_replay", &self.music_force_replay)
            .field("music_fading_out", &self.music_fading_out)
            .field("eeprom_mode", &self.eeprom_mode)
            .field("no_eeprom", &self.no_eeprom)
            .field("eeprom_present", &self.eeprom_present)
            .field("pak_ok", &self.pak_ok)
            .field("file_list_nonempty", &self.file_list_nonempty)
            .field("file_selection", &self.file_selection)
            .field("last_selection", &self.last_selection)
            .field("attract_index", &self.attract_index)
            .field("attract_flag", &self.attract_flag)
            .field("attract_demo_running", &self.attract_demo_running)
            .field("attract_demo_frame", &self.attract_demo_frame)
            .field("attract_demo_level", &self.attract_demo_level)
            .field("world_view_init", &self.world_view_init)
            .field("player_exists", &self.player_exists)
            .field("save_it", &self.save_it)
            .field("stats_mode", &self.stats_mode)
            .field("promotion_pending", &self.promotion_pending)
            .field("promotion_timer", &self.promotion_timer)
            .field("promotion_frame", &self.promotion_frame)
            .field("return_state", &self.return_state)
            .field("backdrop_arg", &self.backdrop_arg)
            .field("level_load_requested", &self.level_load_requested)
            .field("name_buffer", &self.name_buffer)
            .field("last_sfx", &self.last_sfx)
            .field("pak_last_result", &self.pak_last_result)
            .field("pak_sfx_played", &self.pak_sfx_played)
            .field("menu_flag_802154b0", &self.menu_flag_802154b0)
            .finish()
    }
}

impl FrontEnd {
    pub fn new() -> FrontEnd {
        FrontEnd {
            current: 0x10,
            next: 0x10,
            pending_next: 0,
            previous: 0,
            frame_count: 0,
            global_frame: 0,
            player_number: 0,
            player_number_at_start: 0,
            player_at_start_saved: 0,
            current_level: 0,
            vehicle: 1,
            yoshi: YoshiState::new(),
            fade: FadeState::new(),
            intro: IntroState::initialize(INTRO_NINTENDO),
            title: TitleState::setup(0x10),
            vehicle_select: VehicleSelectState::new(),
            world_view: WorldViewState::new(),
            pak: PakState::new(MemSave::new()),
            music_track: 0,
            music_force_replay: false,
            music_fading_out: false,
            eeprom_mode: false,
            no_eeprom: false,
            eeprom_present: false,
            pak_ok: false,
            file_list_nonempty: false,
            file_selection: 0,
            last_selection: 0,
            attract_index: -1,
            attract_flag: 1,
            attract_demo_running: false,
            attract_demo_frame: 0,
            attract_demo_level: 0,
            world_view_init: false,
            player_exists: [false; 4],
            save_it: [0; 4],
            stats_mode: 1,
            promotion_pending: 0,
            promotion_timer: 0,
            promotion_frame: 0,
            return_state: 0,
            backdrop_arg: 1,
            level_load_requested: false,
            name_buffer: *b"PLAYER1\0",
            last_sfx: 0,
            pak_last_result: 0,
            pak_sfx_played: false,
            menu_flag_802154b0: 0,
        }
    }

    /// Is the current state a front-end state (driven by the
    /// menu driver or the select screens)?
    pub fn is_frontend_state(&self) -> bool {
        self.current & MENU_DRIVER_MASK != 0
            || self.current & 0x4000 != 0
            || self.current & 0x20000000 != 0
            || self.current & 0x30 != 0
            || self.current == 0x2
            || self.current == 0x20000000000000
    }

    /// The level is finished when the player has a result
    /// recorded for it (`LEVEL_FINISHED`, via `unk18`).
    pub fn level_finished(&self, level: u8) -> bool {
        self.pak.players[self.player_number as usize % 4].level_result(level as usize) != 0
    }

    /// Player banner string (`801E8EB8`): `"..... NAME (RANK)...
    /// "` for an existing player, `"... NEW GAME"` for a fresh
    /// one. The rank name comes from `RANK_NAMES[rankLevel]`.
    pub fn player_banner(&self, player: u8) -> String {
        let p = &self.pak.players[player as usize % 4];
        let name = String::from_utf8_lossy(p.name_bytes()).into_owned();
        if self.player_exists[player as usize % 4] {
            let rank = RANK_NAMES[p.rank_level() as usize % RANK_NAMES.len()];
            let mut finished = 0u32;
            let mut l = 0usize;
            while l < 60 {
                if p.level_result(l) != 0 {
                    finished += 1;
                }
                l += 1;
            }
            let guest = if player != self.player_number_at_start {
                "GUEST: "
            } else {
                ""
            };
            format!(
                "..... {}{} ({})... {} LEVELS ${}",
                guest,
                name,
                rank,
                finished,
                p.money()
            )
        } else {
            "... NEW GAME".to_string()
        }
    }

    /// The stats screen id for the current stats mode
    /// (`802F4868[yoshiFFS(stats_mode)]`).
    pub fn stats_screen_id(&self) -> u16 {
        let ffs = yoshi_ffs(self.stats_mode as u64);
        if ffs < 8 {
            STATS_SCREENS[ffs as usize]
        } else {
            STATS_SCREENS[0]
        }
    }

    /// Dispatch one pak command and remember its result.
    pub fn pak_execute(&mut self, cmd: u8, arg1: u8, player: u8) -> i32 {
        let r = self.pak.execute(cmd, arg1, player);
        self.pak_last_result = r;
        r
    }

    /// `801EA278` (modelled): refresh the player names from
    /// the pak after a successful init. The port keeps the
    /// names in the pak players already; this records the call.
    pub fn refresh_player_names(&mut self) {}

    /// Restore EEPROM times (`80201E80`): returns true when a
    /// fresh name entry is needed (some even level's EEPROM
    /// time read failed), false when the restore is clean.
    pub fn restore_from_eeprom(&mut self) -> bool {
        let mut level = 0u8;
        while level < 0x3C {
            let r = self.pak_execute(PAK_CMD_READ_EEPROM_TIMES, level, self.player_number);
            if r != 0 {
                return true;
            }
            level += 2;
        }
        false
    }

    /// Apply the music selector for a state (`80261A44`).
    pub fn apply_music(&mut self, state: u64) {
        if music_fade_out(state, self.current_level) {
            self.music_fading_out = true;
            self.music_track = 0;
            return;
        }
        let area3 = crate::n64::leveldata::level_area(self.current_level) == 3;
        let track = music_track_for(state, self.current_level, area3);
        if track != 0 {
            self.music_track = track;
            // 0x4 and 0x100000000000 force a replay even
            // when the track is unchanged (sp26).
            if state == 0x4 || state == 0x100000000000 {
                self.music_force_replay = true;
            }
        }
    }
}

impl FrontEnd {
    /// One state-entry action set (the Thread3 master switch).
    /// `next` is the state being entered; `self.current` is
    /// still the state being left. May set `pending_next`
    /// (`80364AA0`) for a chained transition.
    pub fn enter_state(&mut self, next: u64) {
        match next {
            0x10 => {
                // Nintendo intro.
                self.intro = IntroState::initialize(INTRO_NINTENDO);
            }
            0x20 => {
                // Rare intro.
                self.intro = IntroState::initialize(INTRO_RARE);
            }
            0x100000000 => {
                // Main menu: file list + screen 0x8012.
                let (_, nonempty) = self.pak.file_list_lines();
                self.file_list_nonempty = nonempty;
                self.yoshi.show(0x8012);
                self.apply_music(next);
            }
            0x80000000000 => {
                // Pak file screen: title setup, pak init, 0x8011.
                self.title = TitleState::setup(next);
                self.backdrop_arg = 1;
                self.pak_execute(PAK_CMD_INIT, 0, self.player_number);
                self.yoshi.show(0x8011);
            }
            0x10000 => {
                // Player select.
                self.apply_music(next);
                self.title = TitleState::setup(next);
                self.yoshi.show(0x800A);
            }
            0x10000000 => {
                // Pak file list (post-title).
                self.pak_execute(PAK_CMD_INIT, 0, self.player_number);
                self.yoshi.show(0x8011);
            }
            0x20000000000000 => {
                // Title screen: probe the pak, then the EEPROM
                // path or the pak file list.
                self.title = TitleState::setup(next);
                self.backdrop_arg = 1;
                let probe = self.pak_execute(PAK_CMD_PROBE, 0, 0);
                if probe != 0 || self.no_eeprom {
                    self.eeprom_mode = true;
                } else {
                    self.eeprom_mode = false;
                }
                self.no_eeprom = false;
                if !self.eeprom_mode {
                    self.pending_next = 0x10000000;
                } else {
                    self.player_number = 0;
                    self.player_at_start_saved = 0;
                    self.player_number_at_start = 0;
                    let ee = self.pak_execute(PAK_CMD_EEPROM_PROBE, 0, 0);
                    self.eeprom_present = ee == 0;
                    let read = self.pak_execute(
                        PAK_CMD_READ_PLAYER_INFO,
                        0,
                        self.player_number,
                    );
                    let mut need_name = read != 0;
                    if read == 0 {
                        need_name = self.restore_from_eeprom();
                    }
                    if need_name {
                        self.name_buffer = *b"PLAYER1\0";
                        self.pending_next = 0x40000;
                    } else {
                        self.player_exists[self.player_number as usize % 4] = true;
                        self.pending_next = 0x4000;
                    }
                }
            }
            0x4000000000000 => {
                // Team members screen.
                self.backdrop_arg = 4;
                self.yoshi.show(0x8038);
            }
            0x400000000000000 => {
                // Attract mode: reset the loop, go to 0x2.
                self.attract_index = -1;
                self.attract_flag = 1;
                self.world_view_init = false;
                self.pending_next = 0x2;
                self.no_eeprom = false;
                self.attract_demo_running = false;
            }
            0x2 => {
                // Attract demo loop.
                match self.attract_index {
                    1 | 3 | 4 | 6 if self.current == 0x2 => {
                        self.pending_next = 0x1000000000000;
                        self.backdrop_arg = 7;
                        self.yoshi.show(0x8035);
                        self.attract_index += 1;
                    }
                    _ => {
                        self.attract_index += 1;
                        if self.attract_index == 9 {
                            self.attract_index = 0;
                            self.attract_flag = 0;
                        } else {
                            self.attract_flag ^= 1;
                        }
                        self.title = TitleState::setup(0x2);
                        self.attract_demo_level = (self.attract_index as u8) % 60;
                        self.attract_demo_running = true;
                        self.attract_demo_frame = 0;
                    }
                }
            }
            0x4000 => {
                // World view.
                if self.player_number != self.player_number_at_start {
                    self.player_at_start_saved = self.player_number_at_start;
                    self.player_number = self.player_number_at_start;
                }
                if !self.world_view_init {
                    self.world_view_init = true;
                    self.current_level = self.pak.players
                        [self.player_number as usize % 4]
                        .levelno();
                }
                if self.level_finished(self.current_level)
                    && self.current_level > 0x2A
                    && self.current_level < 0x2E
                    && !self.level_finished(self.current_level + 1)
                {
                    self.current_level += 1;
                }
                self.player_number = self.player_number_at_start;
                self.world_view.setup(self.current_level);
                let finished = self.level_finished(self.current_level);
                let ty = level_type(self.current_level);
                self.world_view.set_level_info(finished, ty);
                self.attract_demo_running = false;
            }
            0x800000000000 => {
                // Levels completed.
                self.apply_music(next);
            }
            0x400000000 => {
                // Records screen.
                self.yoshi.show(0x8013);
            }
            0x8000000000000000 => {
                // (bit 55) records/options screen.
                self.backdrop_arg = 1;
                self.title = TitleState::setup(next);
                self.yoshi.show(0x8059);
            }
            0x40000000000 => {
                // Best-times screen.
                self.backdrop_arg = 3;
                self.title = TitleState::setup(next);
                self.return_state = self.current;
                self.yoshi.show(0x8016);
            }
            0x200000000000000 => {
                // Best-times table.
                self.yoshi.show(0x8016);
                self.pending_next = 0x40000000000;
            }
            0x2000 => {
                // Level load: the in-game engine takes over
                // (Phase 3). The port records the request and
                // stays here; the menu flow is complete.
                self.level_load_requested = true;
                self.stats_mode = level_type(self.current_level) as u32;
            }
            0x4 => {
                // Level start (in-game; Phase 3). The music
                // selector runs for the 0x2000-from case.
                if self.previous == 0x2000 {
                    self.apply_music(next);
                }
            }
            0x80 => {
                // Pre-level stats.
                self.stats_mode = level_type(self.current_level) as u32;
                let screen = self.stats_screen_id();
                self.yoshi.show(screen | YOSHI_DEMAND_SHOW);
                // Default selection: unkE + unk10 - 3.
                if let Some(s) = YoshiState::screen_for(screen as u16) {
                    self.yoshi.screen_selection =
                        s.first_item + s.item_count - 3;
                }
                self.backdrop_arg = 1;
                self.promotion_pending = 0;
            }
            0x8000000 => {
                // Post-level stats: save write-through.
                self.save_it[self.player_number as usize % 4] =
                    self.current_level + 1;
                let _ = self.pak_execute(
                    PAK_CMD_WRITE_PLAYER_INFO,
                    0,
                    self.player_number,
                );
                let _ = self.pak_execute(
                    PAK_CMD_PUT_SEMAPHORE_VALID,
                    0,
                    self.player_number,
                );
                self.stats_mode = level_type(self.current_level) as u32;
                let screen = self.stats_screen_id();
                self.yoshi.show(screen | YOSHI_DEMAND_SHOW);
                if let Some(s) = YoshiState::screen_for(screen as u16) {
                    self.yoshi.screen_selection =
                        s.first_item + s.item_count - 3;
                }
                self.backdrop_arg = 1;
                self.promotion_pending = 0;
            }
            0x40 => {
                // In-game pause (Phase 3).
            }
            0x20000000 => {
                // Vehicle selection.
                self.vehicle_select.vehicle = self.vehicle;
                let unlocked = self.pak.players
                    [self.player_number_at_start as usize % 4]
                    .unlocked_vehicles();
                let saved = if self.current == 0x80 {
                    self.pak.players[self.player_number as usize % 4]
                        .level_vehicle(self.current_level as usize)
                } else {
                    self.vehicle
                };
                let ok = self
                    .vehicle_select
                    .build(unlocked, self.previous, self.current, saved);
                if ok {
                    self.backdrop_arg = 2;
                } else {
                    self.pending_next = 0x2000;
                }
            }
            0x40000 => {
                // Enter name.
                let _ = self.pak_execute(
                    PAK_CMD_PUT_SEMAPHORE_INVALID,
                    0,
                    self.player_number,
                );
                self.name_buffer = *b"PLAYER1\0";
                self.yoshi.show(0x800B);
                self.title = TitleState::setup(next);
                self.apply_music(next);
            }
            0x4000000000000000 => {
                // Quit game.
                self.backdrop_arg = 1;
                self.yoshi.show(0x800C);
            }
            0x100000000000000 => {
                // (bit 56) options screen.
                self.yoshi.show(0x8015);
            }
            0x40000000000000 => {
                // Erase save.
                let ee = self.pak_execute(PAK_CMD_EEPROM_PROBE, 0, 0);
                self.eeprom_present = ee == 0;
                if self.eeprom_present {
                    self.title = TitleState::setup(next);
                    self.backdrop_arg = 1;
                    self.yoshi.show(0x800C);
                } else {
                    self.pending_next = 0x10;
                }
            }
            0x1000000000000000 => {
                // Become guest player.
                self.yoshi.show(0x800C);
            }
            0x400000 => {
                // Player management.
                self.yoshi.show(0x800A);
            }
            0x8 => {
                // In-game (Phase 3).
            }
            0x40000000 => {
                // Promotion screen.
                self.backdrop_arg = 3;
                self.promotion_frame = 0;
                self.promotion_timer = 0xDC;
            }
            0x100000000000 => {
                // Tutorial level: the in-game engine takes over
                // (Phase 3). The port records the load request.
                self.level_load_requested = true;
            }
            _ => {}
        }
    }

    /// The menu driver (`801FE990`): the yoshi-selection
    /// switch and the yoshi-wait switch. Called once per frame
    /// while the current state is in the driver mask.
    pub fn driver(&mut self, pad: &PadState) {
        // Top: pak-confirm states.
        if self.current & PAK_CONFIRM_MASK != 0 {
            if !self.pak_sfx_played {
                self.last_sfx = 0x73;
                self.pak_sfx_played = true;
            }
            if self.yoshi.is_open() {
                // The pak reply is the last dispatched result;
                // 8021AB70 = !result (1 when the init succeeded).
                self.pak_ok = self.pak_last_result == 0;
                if self.current == 0x10000000 {
                    if self.pak_ok {
                        self.refresh_player_names();
                    }
                    self.next = 0x8000;
                } else {
                    self.next = 0x2000000000;
                }
                self.yoshi.show(YOSHI_DEMAND_OFF);
                return;
            }
        }
        // Enter name (0x40000): the name-entry input lives in
        // the menu driver in the C (801EAA7C), not in the
        // master switch — and 0x40000 is in the driver mask, so
        // the dispatch sends it here. A confirms the default
        // name (write-through: cmd 7 + valid semaphore), B
        // goes back to player select.
        if self.current == 0x40000 {
            if pad.pressed(BUTTON_A) || pad.pressed(BUTTON_START) {
                let _ = self.pak_execute(
                    PAK_CMD_WRITE_PLAYER_INFO,
                    0,
                    self.player_number,
                );
                let _ = self.pak_execute(
                    PAK_CMD_PUT_SEMAPHORE_VALID,
                    0,
                    self.player_number,
                );
                self.player_exists[self.player_number as usize % 4] = true;
                self.next = 0x4000;
            } else if pad.pressed(BUTTON_B) {
                self.next = 0x10000;
            }
        }
        // Yoshi-selection switch.
        if self.yoshi.selection != 0 {
            let selection = self.yoshi.selection;
            match self.current {
                0x10000 => {
                    if selection == 0xFFFF {
                        self.next = 0x8000000000000000;
                    } else if self.yoshi.screen_selection.wrapping_sub(2) < 4 {
                        self.next = 0x02000000;
                    } else if self.menu_flag_802154b0 == 4 {
                        self.pak_ok = false;
                        self.no_eeprom = true;
                        self.next = 0x8000;
                    } else {
                        self.next = 0x800000;
                    }
                }
                0x100000000 => {
                    if selection != 0xFFFF && self.file_list_nonempty {
                        self.file_selection = selection;
                        self.next = 0x4000000000;
                    }
                }
                0x400000 => {
                    if selection == 0xFFFF {
                        self.next = 0x200000;
                    } else {
                        let p = (selection.wrapping_sub(2) as u8) as u8;
                        self.player_number = p;
                        if p < 4 {
                            self.next = 0x100000;
                        } else {
                            self.next = 0x200000;
                        }
                    }
                }
                0x80000 => {
                    if selection == 0xC {
                        // Rename: name-entry setup (modelled).
                        self.name_buffer = *b"PLAYER1\0";
                    }
                    self.next = 0x800000;
                }
                0x8000000000 => {
                    if selection == 0xC {
                        let _ = self.pak_execute(
                            PAK_CMD_DELETE_OTHER,
                            self.file_selection as u8,
                            self.player_number,
                        );
                    }
                    self.next = 0x10000000000;
                }
                0x80 | 0x8000000 => {
                    if selection == 0xFFFF {
                        self.next = 0x4000;
                    } else if let Some(screen) = self.yoshi.current_screen() {
                        let spdc = ((screen.item_count + screen.first_item)
                            as i32
                            - selection as i32)
                            - 1;
                        match spdc {
                            0 => self.next = 0x4000,
                            1 => self.next = 0x40,
                            2 => {
                                if self.stats_mode & 0x81 == 0 {
                                    self.next = 0x20000000;
                                } else {
                                    self.next = 0x2000;
                                }
                            }
                            3 => self.next = 0x40000000000,
                            _ => {}
                        }
                    }
                }
                0x40000000000 => {
                    if selection == 0xFFFF {
                        self.player_number = self.player_at_start_saved;
                    }
                    if self.player_number == self.player_at_start_saved
                        || self.player_number == self.player_number_at_start
                        || selection == 0xFFFF
                    {
                        self.next = self.return_state;
                    } else {
                        self.next = 0x0100000000000000;
                    }
                }
                0x4000000000000 => {
                    self.next = 0x8000000000000;
                }
                0x1000000000000 => {
                    let cur = self.current;
                    self.fade.fade_to_fast(0x20000000000000, cur);
                }
                0x40000000000000 => {
                    if selection == 0xC {
                        self.name_buffer = *b"PLAYER1\0";
                    }
                }
                0x100000000000000 => {}
                0x4000000000000000 => {
                    let cur = self.current;
                    if selection == 0xC {
                        self.fade.fade_to(0x0400000000000000, 0.5, cur);
                    } else {
                        self.fade.fade_to(0x4000, 0.5, cur);
                    }
                }
                _ => {}
            }
            self.last_selection = selection;
            self.yoshi.selection = 0;
        }
        // Yoshi-wait switch.
        if self.current & YOSHI_WAIT_MASK != 0
            && self.yoshi.state == 1
            && !self.fade.has_saved_demand()
            && !self.fade.are_we_fading()
            && self.next == 0
            && self.yoshi.pending == -1
        {
            match self.current {
                0x20000 => self.next = 0x40000,
                0x200000 => self.next = 0x10000,
                0x10000000000 => self.next = 0x100000000,
                0x100000 => {
                    self.next = 0x80000;
                    self.yoshi.show(0x800C);
                }
                0x4000000000 => {
                    self.next = 0x8000000000;
                    self.yoshi.show(0x800C);
                }
                0x800000 => self.next = 0x400000,
                0x2000000 => {
                    self.player_at_start_saved = self.player_number;
                    self.player_number_at_start = self.player_number;
                    if self.player_exists[self.player_number as usize % 4] {
                        let cur = self.current;
                        self.fade.fade_to_fast(0x4000, cur);
                        return;
                    }
                    self.next = 0x20000;
                    return;
                }
                0x8000000000000000 => {
                    let cur = self.current;
                    self.fade.fade_to_fast(0x0400000000000000, cur);
                    return;
                }
                0x1000000 => {
                    let _ = self.pak_execute(
                        PAK_CMD_WRITE_PLAYER_INFO,
                        0,
                        self.player_number,
                    );
                    let _ = self.pak_execute(
                        PAK_CMD_PUT_SEMAPHORE_VALID,
                        0,
                        self.player_number,
                    );
                    let cur = self.current;
                    self.fade.fade_to_fast(0x100000000000, cur);
                    return;
                }
                0x80000000 => {
                    self.next = 0x40000000;
                    return;
                }
                0x8000 => {
                    if self.no_eeprom {
                        let cur = self.current;
                        self.fade.fade_to_fast(0x20000000000000, cur);
                        return;
                    }
                    if self.pak_ok {
                        self.next = 0x10000;
                        return;
                    }
                    self.next = 0x10000000;
                }
                0x2000000000 => {
                    if self.pak_ok {
                        self.next = 0x100000000;
                        return;
                    }
                    self.next = 0x80000000000;
                    return;
                }
                0x100000000 | 0x40000000000000 => {
                    let cur = self.current;
                    self.fade.fade_to(0x10, 0.5, cur);
                    return;
                }
                0x800000000000 => {
                    let cur = self.current;
                    self.fade.fade_to(0x2000000000000, 0.75, cur);
                    self.music_fading_out = true;
                    return;
                }
                0x1000000000000 => {
                    let cur = self.current;
                    self.fade.fade_to(0x2, 0.5, cur);
                    return;
                }
                0x8000000000000 => {
                    self.player_number = self.player_number_at_start;
                    let cur = self.current;
                    self.fade.fade_to(0x4000, 0.6, cur);
                    return;
                }
                0x80000000000000 => {
                    if self.player_number == self.player_at_start_saved
                        || self.player_number == self.player_number_at_start
                    {
                        self.next = self.return_state;
                        return;
                    }
                    self.next = 0x0100000000000000;
                    return;
                }
                0x100000000000000 => {
                    if self.last_selection != 0xC {
                        self.next = 0x0200000000000000;
                        return;
                    }
                    let target = self.return_state;
                    let cur = self.current;
                    self.fade.fade_to_fast(target, cur);
                    return;
                }
                _ => {}
            }
        }
    }

    /// The global Start/A handler (hd.c:1595-1660).
    pub fn global_input(&mut self, pad: &PadState) {
        if self.fade.are_we_fading()
            || self.yoshi.pending != -1
            || self.next != 0
            || self.yoshi.window == 0
        {
            return;
        }
        if !pad.pressed(BUTTON_START) && !pad.pressed(BUTTON_A) {
            return;
        }
        match self.current {
            0x800 | 0x1000 | 0x1 => {
                // Skip in-level cinematics / start the level.
                if self.current_level != 0x32 || self.previous == 0x4000 {
                    self.next = 0x2000;
                    self.last_sfx = 0x1E;
                }
            }
            0x400 | 0x40 => {
                if self.level_finished(self.current_level)
                    && self.stats_mode != 1
                {
                    self.next = 0x08000000;
                    self.last_sfx = 0x1E;
                } else if self.yoshi.state == 1 {
                    let screen = self.stats_screen_id();
                    self.yoshi.show(screen | YOSHI_DEMAND_SHOW);
                }
            }
            0x2 => {
                // Attract demo: any press returns to the title.
                if self.attract_demo_running {
                    self.last_sfx = 0x1E;
                    self.music_fading_out = true;
                    let cur = self.current;
                    self.fade.fade_to_fast(0x20000000000000, cur);
                }
            }
            0x100000000000 => {
                if self.attract_index != 0 {
                    self.next = 0x400000000000;
                }
            }
            _ => {}
        }
    }

    /// One front-end frame (Thread3, one iteration).
    pub fn step(&mut self, pad: &PadState) {
        // (a) Master-switch chain while a next state is pending.
        while self.next != 0 {
            let n = self.next;
            self.next = 0;
            self.enter_state(n);
            self.previous = self.current;
            self.current = n;
            self.next = self.pending_next;
            self.pending_next = 0;
            self.frame_count = 0;
            let demand = self.yoshi.demand;
            if self.fade.begin_state(n, demand, self.current_level) {
                self.yoshi.show(YOSHI_DEMAND_OFF);
            }
            self.pak_sfx_played = false;
            if self.next == 0 {
                break;
            }
        }
        // (b) Per-frame dispatch.
        if self.next == 0 {
            if self.current & 0x4000 != 0 {
                let selected = self.world_view.step(
                    pad,
                    self.fade.are_we_fading(),
                    self.yoshi.state == 1,
                );
                if self.world_view.level != self.current_level {
                    self.current_level = self.world_view.level;
                    let finished = self.level_finished(self.current_level);
                    let ty = level_type(self.current_level);
                    self.world_view.set_level_info(finished, ty);
                }
                if let Some(n) = selected {
                    // `801ECB18` (CCAE0.c:1044): pak records /
                    // best-times messages on select.
                    if self.level_finished(self.current_level) {
                        if level_type(self.current_level) == 1 {
                            let _ = self.pak_execute(
                                PAK_CMD_READ_RECORDS,
                                self.current_level,
                                self.player_number,
                            );
                        }
                        let _ = self.pak_execute(
                            PAK_CMD_READ_LEVEL_TIMES,
                            self.current_level,
                            self.player_number,
                        );
                    } else {
                        let _ = self.pak_execute(
                            PAK_CMD_22,
                            self.current_level,
                            self.player_number,
                        );
                    }
                    self.next = n;
                }
                if let Some(t) = self.world_view.fade_to.take() {
                    let cur = self.current;
                    self.fade.fade_to_fast(t, cur);
                }
            } else if self.current & MENU_DRIVER_MASK != 0 {
                self.driver(pad);
            } else if self.current & 0x20000000 != 0 {
                if let Some(n) = self.vehicle_select.step(pad, self.fade.are_we_fading()) {
                    self.next = n;
                }
                if let Some(t) = self.vehicle_select.fade_to.take() {
                    let cur = self.current;
                    self.fade.fade_to_fast(t, cur);
                }
            } else if self.current & 0x30 != 0 {
                let (sfx, finished) = self.intro.step();
                if sfx != 0 {
                    self.last_sfx = sfx;
                }
                if finished {
                    self.next = if self.current == 0x10 {
                        0x20
                    } else {
                        0x0400000000000000
                    };
                }
            } else if self.current == 0x2 {
                self.attract_demo_frame += 1;
                if self.attract_demo_frame >= 600 {
                    self.attract_demo_frame = 0;
                    self.next = 0x2;
                }
            } else if self.current & 0x40000000 != 0 {
                // Promotion: A after the hold returns to the
                // post-level stats (modelled).
                self.promotion_frame += 1;
                if self.promotion_frame > 0x91
                    && (pad.pressed(BUTTON_A) || pad.pressed(BUTTON_START))
                {
                    self.next = 0x8000000;
                }
            }
        }
        // (c) Global Start/A handler.
        if self.next == 0 {
            self.global_input(pad);
        }
        // (d) Yoshi engine.
        self.yoshi.step(pad);
        // (e) Title screen.
        self.title.step(self.current, self.yoshi.is_open());
        // (f) Fade.
        let (target, saved) = self.fade.step();
        if target != 0 {
            self.next = target;
        }
        if saved != 0 {
            self.yoshi.show(saved);
        }
        // (g) Frame counters.
        self.frame_count += 1;
        self.global_frame += 1;
    }
}

