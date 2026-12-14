//! Blast Corps -> GamePKG port.
//!
//! Host entry: `game_tick(input: u32, state: u64) -> u64` per the
//! GamePKG native-service contract. The R4300i CPU is timing only;
//! there is no MIPS execution anywhere in this port.
//!
//! Packaged-guest rules: no Cargo dependencies, no direct filesystem /
//! network / process / environment access, and only the host-injected
//! `gamepkg::` bindings.

pub mod input;
pub mod n64;
pub mod render;
pub mod simd;

use input::PadState;
use n64::assets::FrontEndAssets;
use n64::audio::{AudioEngine, MusicDirector, LEVEL_SHUTTLE_ISLAND};
use n64::boot::BootResult;
use n64::frontend::FrontEnd;
use n64::engine::Engine;
use n64::game::GameState;
use n64::gameplay::{
    SFX_CARRIER_ARRIVED, SFX_COMPLETED, SFX_COUNTDOWN_BEEP, SFX_COUNTDOWN_GO, SFX_DEMOLISHED,
    SFX_RDU,
};
use n64::vehicles::VehicleInput;
use render::{FrameBuffer, Stats};

/// Internal render resolution, verified from the decomp VI setup
/// (`OS_VI_NTSC_LAN1`, 320-wide RGBA16 double buffer).
pub const INTERNAL_WIDTH: u32 = 320;
pub const INTERNAL_HEIGHT: u32 = 240;

/// NTSC field rate in Hz. PAL is 50; see `n64::vi`.
pub const NTSC_HZ: u64 = 60;

/// Launch options. In a real package these come from host op 67
/// (`launch_settings`); the dev launcher parses the same options
/// from the command line. Render scale 1-4 in a package, 1-8 in the
/// dev launcher.
pub struct LaunchOptions {
    pub resolution_scale: u8,
    pub fullscreen: bool,
    pub stats: bool,
    pub frames: u64,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for LaunchOptions {
    fn clone(&self) -> Self {
        Self {
            resolution_scale: self.resolution_scale.clone(),
            fullscreen: self.fullscreen.clone(),
            stats: self.stats.clone(),
            frames: self.frames.clone(),
        }
    }
}
impl Copy for LaunchOptions {}
impl core::fmt::Debug for LaunchOptions {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LaunchOptions")
            .field("resolution_scale", &self.resolution_scale)
            .field("fullscreen", &self.fullscreen)
            .field("stats", &self.stats)
            .field("frames", &self.frames)
            .finish()
    }
}
impl PartialEq for LaunchOptions {
    fn eq(&self, other: &Self) -> bool {
        self.resolution_scale == other.resolution_scale && self.fullscreen == other.fullscreen && self.stats == other.stats && self.frames == other.frames
    }
}
impl Eq for LaunchOptions {}

impl LaunchOptions {
    pub fn new() -> LaunchOptions {
        LaunchOptions {
            resolution_scale: 1,
            fullscreen: false,
            stats: false,
            frames: 0,
        }
    }

    /// Clamp the render scale to the range the caller allows.
    /// `max` is 4 in a package (host op 67) and 8 in the dev launcher.
    pub fn clamped_scale(self, max: u8) -> u8 {
        if self.resolution_scale < 1 {
            1
        } else if self.resolution_scale > max {
            max
        } else {
            self.resolution_scale
        }
    }

    /// Output window size for the internal render at this scale.
    pub fn window_size(self, max: u8) -> (u32, u32) {
        let s = self.clamped_scale(max) as u32;
        (INTERNAL_WIDTH * s, INTERNAL_HEIGHT * s)
    }
}

impl Default for LaunchOptions {
    fn default() -> LaunchOptions {
        LaunchOptions::new()
    }
}

/// Per-tick mutable port state. In a real package it lives in
/// the host-injected `gamepkg::GameState` cell (see `game_tick`
/// below); the host's opaque `u64` state word carries only the
/// frame counter. The dev launcher keeps it in a local. Not
/// `Copy`: the front-end state machine (yoshi engine, pak
/// thread state, four 256-byte player records, the 0xE00-byte
/// pak note) and the decoded front-end images live here.
pub struct PortState {
    pub frame: u64,
    pub state: GameState,
    pub stats_visible: bool,
    /// Boot proof, once the ROM has been booted (dev launcher with
    /// `--rom`, or the package path via the host ROM grant).
    /// `None` until then; the skeleton initial state already equals
    /// the post-boot state (Nintendo intro, 0x10).
    pub boot: Option<BootResult>,
    /// The front-end state machine (Thread3, `n64::frontend`).
    pub frontend: FrontEnd,
    /// The front-end images, decompressed from the ROM once at
    /// startup (`None` without a ROM: modelled fallback rendering).
    pub assets: Option<FrontEndAssets>,
    /// The ROM image, kept by the dev launcher so the in-game
    /// engine can load levels and vehicles on level entry. In a
    /// package it is read from the host ROM grant on the first
    /// tick (`read_rom_from_grant`); `None` without a ROM (or
    /// before the grant read succeeds).
    pub rom: Option<Vec<u8>>,
    /// The in-game engine, loaded once on level entry from the
    /// ROM (`None` in the front end, or without a ROM).
    pub engine: Option<Engine>,
    /// The audio engine (sequence player + SFX player + FX +
    /// music director + voice pool), loaded once from the ROM.
    pub audio: AudioEngine,
    /// Host audio stream id (op 130), created on first use.
    pub audio_stream: Option<u64>,
    /// Last music track handed to the director.
    pub last_music_track: u8,
    /// Whether a fade-out has already been sent to the director.
    pub last_music_fading: bool,
    /// Last front-end state seen (for selector side effects).
    pub last_frontend_state: u64,
    /// Frame on which to play the level-finish sound 0x32
    /// (180 frames after the 0x31 at completion).
    pub completion_jingle_frame: Option<u64>,
    /// Last low-time beep value played (seconds remaining).
    pub last_low_time_secs: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for PortState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PortState")
            .field("frame", &self.frame)
            .field("state", &self.state)
            .field("stats_visible", &self.stats_visible)
            .field("boot", &self.boot)
            .field("frontend", &self.frontend)
            .field("assets", &self.assets)
            .field("rom", &self.rom)
            .field("engine", &self.engine)
            .field("audio", &self.audio)
            .field("audio_stream", &self.audio_stream)
            .field("last_music_track", &self.last_music_track)
            .field("last_music_fading", &self.last_music_fading)
            .field("last_frontend_state", &self.last_frontend_state)
            .field("completion_jingle_frame", &self.completion_jingle_frame)
            .field("last_low_time_secs", &self.last_low_time_secs)
            .finish()
    }
}

impl PortState {
    pub fn new() -> PortState {
        PortState {
            frame: 0,
            state: GameState::new(),
            stats_visible: false,
            boot: None,
            frontend: FrontEnd::new(),
            assets: None,
            rom: None,
            engine: None,
            audio: AudioEngine::new(),
            audio_stream: None,
            last_music_track: 0,
            last_music_fading: false,
            last_frontend_state: 0,
            completion_jingle_frame: None,
            last_low_time_secs: u32::MAX,
        }
    }
}



/// In-level SFX for one frame, shared by `audio_tick` (the
/// package path) and the dev `--level` harness: drain the
/// gameplay SFX bitmask (demolition 0xC, RDU 0x3B, carrier
/// arrived 0x64, completed 0x31 then 0x32 after 180 frames),
/// update the engine-loop sound 7 from the vehicle speed,
/// and play the low-time beeps (`0xA3 - seconds_remaining`
/// under 10 seconds). The level-finish jingle is a one-shot
/// SFX: a random sound id from set 2 (`8026205C`,
/// `17E10.c:486` passes it to `sndPlaySfx`), NOT a music
/// tune — the `RANDOM_TUNES` values (0x7A, 0xC3, 0xC2) are
/// bank-1 sound ids, not sequence ids.
pub fn in_level_audio(
    audio: &mut AudioEngine,
    engine: &mut Engine,
    frame: u64,
    level: u8,
    completion_frame: &mut Option<u64>,
    last_low_time_secs: &mut u32,
) {
    let bits = engine.gameplay.take_sfx();
    if bits & SFX_DEMOLISHED != 0 {
        audio.play_sfx(0xC, frame, level);
    }
    if bits & SFX_RDU != 0 {
        audio.play_sfx(0x3B, frame, level);
    }
    if bits & SFX_CARRIER_ARRIVED != 0 {
        audio.play_sfx(0x64, frame, level);
    }
    if bits & SFX_COUNTDOWN_BEEP != 0 {
        audio.play_sfx(0x96, frame, level);
    }
    if bits & SFX_COUNTDOWN_GO != 0 {
        audio.play_sfx(0x99, frame, level);
    }
    if bits & SFX_COMPLETED != 0 {
        audio.play_sfx(0x31, frame, level);
        *completion_frame = Some(frame + 180);
        let jingle = MusicDirector::random_tune(2, frame);
        if jingle != 0 {
            audio.play_sfx(jingle as u16, frame, level);
        }
    }
    let active = engine.vehicle.on_ground && engine.vehicle.speed > 0.1;
    audio.engine_sound_update(active, engine.vehicle.vehicle_type, engine.vehicle.speed, frame, level);
    let remaining = engine
        .gameplay
        .time_limit_frames
        .saturating_sub(engine.gameplay.elapsed_frames);
    let secs = remaining / 60;
    if secs < 10 && secs != *last_low_time_secs {
        *last_low_time_secs = secs;
        audio.play_sfx(0xA3 - secs as u16, frame, level);
    }
    if let Some(at) = *completion_frame {
        if frame >= at {
            *completion_frame = None;
            audio.play_sfx(0x32, frame, level);
        }
    }
}

/// One audio tick: wire the front-end music selector and the
/// in-game SFX triggers into the audio engine, mix one field
/// at 22,050 Hz, and submit it to the host audio stream.
///
/// The music selector (`80261A44`, ported in the front end)
/// drives the director: a new track (or a forced replay)
/// starts it via `80261FB0` (full volume, except 0.7 for the
/// SHUTTLE_ISLAND entry at state 0x100000000000); a fade-only
/// state ramps the target volume to 0. The selector's entry
/// side effects (SFX deactivation by flag, slot volumes)
/// run on every front-end state change.
///
/// SFX triggers (`sndPlaySfx`, direct sound ids): the
/// front-end sub-states record `last_sfx` (UI sounds), the
/// gameplay records a bitmask (demolition 0xC, RDU 0x3B,
/// carrier arrived 0x64, completed 0x31 then 0x32 after 180
/// frames), the engine-loop sound 7 follows the vehicle
/// speed (pitch formula MODELLED), and the low-time beeps
/// are `0xA3 - seconds_remaining` under 10 seconds
/// (`1D990.c:1318`). The level-entry and level-finish
/// jingles are one-shot SFX: random sound ids from sets 0
/// and 2 (`8026205C`, passed to `sndPlaySfx`), NOT music
/// tunes and NOT pushed over the level tune.
fn audio_tick(port: &mut PortState) {
    // Load the banks + sequence file once, from the ROM.
    if !port.audio.loaded {
        if let Some(rom) = &port.rom {
            let _ = port.audio.load_from_rom(rom);
        }
    }
    if !port.audio.loaded {
        return;
    }
    let level = port.frontend.current_level;
    port.audio.set_frame_level(port.frame, level);
    // Selector side effects on a front-end state change.
    if port.frontend.current != port.last_frontend_state {
        port.last_frontend_state = port.frontend.current;
        port.audio.apply_selector_side_effects(port.frontend.current);
    }
    // New track (or forced replay) -> start it.
    let track = port.frontend.music_track;
    let replay = port.frontend.music_force_replay;
    port.frontend.music_force_replay = false;
    if track != 0 && (track != port.last_music_track || replay) {
        port.last_music_track = track;
        port.frontend.music_fading_out = false;
        port.last_music_fading = false;
        // 80261FB0 plays the tune at 80367710 (1.0, or
        // 0.7 for the SHUTTLE_ISLAND entry at state
        // 0x100000000000).
        port.audio.director.default_volume =
            if port.frontend.current == 0x100000000000 && level == LEVEL_SHUTTLE_ISLAND {
                0.7
            } else {
                1.0
            };
        if let Some(bytes) = port.audio.seq_bytes_for(track) {
            if let Some(bank0) = port.audio.bank0.clone() {
                port.audio
                    .director
                    .play_tune_direct(track, bytes, &bank0, &mut port.audio.player, &mut port.audio.pool);
            }
        }
    }
    // Fade-only state -> ramp the target volume to 0.
    if port.frontend.music_fading_out && !port.last_music_fading {
        port.last_music_fading = true;
        port.audio.director.set_target_volume(0.0);
    }
    // UI sounds recorded by the front-end sub-states.
    if port.frontend.last_sfx != 0 {
        let id = port.frontend.last_sfx;
        port.frontend.last_sfx = 0;
        port.audio.play_sfx(id as u16, port.frame, level);
    }
    if port.frontend.vehicle_select.last_sfx != 0 {
        let id = port.frontend.vehicle_select.last_sfx;
        port.frontend.vehicle_select.last_sfx = 0;
        port.audio.play_sfx(id as u16, port.frame, level);
    }
    if port.frontend.world_view.last_sfx != 0 {
        let id = port.frontend.world_view.last_sfx;
        port.frontend.world_view.last_sfx = 0;
        port.audio.play_sfx(id as u16, port.frame, level);
    }
    if port.frontend.intro.last_sfx != 0 {
        let id = port.frontend.intro.last_sfx;
        port.frontend.intro.last_sfx = 0;
        port.audio.play_sfx(id as u16, port.frame, level);
    }
    if port.frontend.yoshi.last_sfx != 0 {
        let id = port.frontend.yoshi.last_sfx;
        port.frontend.yoshi.last_sfx = 0;
        port.audio.play_sfx(id as u16, port.frame, level);
    }
    // In-game SFX: gameplay bitmask, engine-loop sound,
    // low-time beeps, completion jingle.
    if let Some(engine) = &mut port.engine {
        in_level_audio(
            &mut port.audio,
            engine,
            port.frame,
            level,
            &mut port.completion_jingle_frame,
            &mut port.last_low_time_secs,
        );
    }
    // Mix one field and submit it to the host stream.
    let pcm = port.audio.tick_frame(port.frame, true);
    if port.audio_stream.is_none() {
        if let Ok(id) = gamepkg::audio_stream_create_with_rate(22050, 1, 4096) {
            let _ = gamepkg::audio_stream_control(id, 1);
            port.audio_stream = Some(id);
        }
    }
    if let Some(id) = port.audio_stream {
        if gamepkg::audio_stream_submit(id, &pcm).is_err() {
            port.audio.stats.underruns += 1;
        }
    }
}

/// One game tick: read input, advance the front-end state machine
/// one frame, render into `fb`. Returns the number of frames
/// advanced (always 1; the engine keeps 1 tick == 1 VI field).
pub fn tick(port: &mut PortState, pad: &PadState, fb: &mut FrameBuffer, stats: &mut Stats) -> u64 {
    // Backtick toggles the port-drawn stats overlay (no host API).
    if pad.pressed(input::BUTTON_STATS) {
        port.stats_visible = !port.stats_visible;
    }
    port.frontend.step(pad);
    port.state.bits = port.frontend.current;
    port.state.level = port.frontend.current_level as u32;
    port.state.vehicle = port.frontend.vehicle as u32;
    if port.frontend.is_frontend_state() {
        // Phase 8K: preload the level one tick early. The level
        // load (~7.5 ms) used to land in the same tick as the
        // first game render (~6 ms) — the one reproducible
        // over-10 ms frame (menu f754, ~16 ms). The state
        // machine sets `next = 0x2000` during this tick's
        // dispatch and applies it at the next tick's step(), so
        // when the transition is pending and no engine is
        // loaded yet, do the load here: this tick is a ~0.2 ms
        // menu frame, so load + menu render stays under
        // budget, and the transition tick then only
        // steps+renders the game. Nothing rendered changes
        // (this tick still draws the menu; the next tick still
        // draws the first game frame), the jingle still plays
        // at the transition tick with that tick's frame, and
        // the engine is identical — only the load's tick
        // moves. If the transition arrives without a
        // pending-next window (e.g. the vehicle-select
        // build-failure chain applies 0x2000 in the same
        // step), the else branch below loads as before.
        if port.engine.is_none() && port.frontend.next == 0x2000 {
            if let Some(rom) = &port.rom {
                if let Ok(engine) = Engine::load_from_rom(
                    rom,
                    port.frontend.current_level,
                    port.frontend.vehicle,
                ) {
                    port.engine = Some(engine);
                }
            }
        }
        render::render_frontend_frame(
            fb,
            &port.frontend,
            port.assets.as_ref(),
            port.stats_visible,
            stats,
        );
    } else {
        // In-game states: the engine renders the loaded level
        // and the player vehicle (Phase 3). The engine is loaded
        // once, on entry, from the ROM the dev launcher stored;
        // without a ROM (or if the load fails) the skeleton
        // gradient remains as the fallback.
        if port.engine.is_none() {
            if let Some(rom) = &port.rom {
                if let Ok(engine) = Engine::load_from_rom(
                    rom,
                    port.frontend.current_level,
                    port.frontend.vehicle,
                ) {
                    port.engine = Some(engine);
                    // Level-start objective-banner jingle
                    // (`1D990.c:1271`): a random sound id from
                    // set 0, played once through the SFX
                    // player (the level tune keeps playing
                    // underneath — nothing is pushed).
                    let jingle = MusicDirector::random_tune(0, port.frame);
                    if jingle != 0 {
                        port.audio.play_sfx(
                            jingle as u16,
                            port.frame,
                            port.frontend.current_level,
                        );
                    }
                }
            }
        }
        if let Some(engine) = &mut port.engine {
            let input = VehicleInput {
                // A = gas, B = reverse, stick = steer; L/R = boost
                // (Skyfall boost / J-Bomb jets). No Z button on the
                // GamePKG pad, so the brake flag stays false here.
                stick_x: (input::deadzone(pad.stick_x) as f32 / 32768.0 * 80.0) as i8,
                stick_y: if pad.is_held(input::BUTTON_A) {
                    80
                } else if pad.is_held(input::BUTTON_B) {
                    -80
                } else {
                    0
                },
                brake: false,
                boost: pad.is_held(input::BUTTON_L) || pad.is_held(input::BUTTON_R),
                turn_lock: false,
            };
            engine.step(&input);
            engine.render_frame(fb);
            if port.stats_visible {
                render::draw_stats_bar(fb, port.frame);
            }
        } else {
            render::render_frame(fb, port.frame, port.state.bits, port.stats_visible, stats);
        }
    }
    audio_tick(port);
    port.frame += 1;
    1
}



/// Host ROM-grant seam (op 19 `file_rom_view`): ask the host how
/// many bytes of the ROM view are available at `start` for
/// `length`. The host returns `Result<u64, i32>`; an error means
/// no bytes are available (0), matching the dev shim, where
/// there is no host grant. Only called through the `game_tick`
/// seam in this file, never from packaged game modules.
pub fn host_rom_view_len(grant: u64, start: u64, length: u64) -> u64 {
    gamepkg::file_rom_view(grant, start, length).unwrap_or(0)
}

/// Host ROM grant kind, from the `grants()` list (client.rs:
/// assets=1, saves=2, ROM=3, disposable cache=4, previous
/// save=5, game data=6).
const GRANT_KIND_ROM: u32 = 3;

/// Largest ROM the package will read from a grant (64 MiB).
/// The real ROM is 8 MiB; the cap only bounds the allocation
/// against a bogus host length.
const ROM_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// Bytes per host read. The host caps one message at 16 MiB
/// (protocol.rs `MAX_MESSAGE`); 1 MiB chunks stay well under it.
const ROM_READ_CHUNK: u64 = 1024 * 1024;

/// Read the granted ROM (manifest `[[roms]]` id
/// `blastcorps_usa`) into memory through the host grant API —
/// the package equivalent of the dev launcher reading the ROM
/// file:
///
/// * `grants()` lists the session grants; the ROM grant is the
///   kind-3 entry. The manifest declares exactly one ROM, so
///   the first kind-3 grant is it.
/// * `file_size(grant)` is the ROM length — the host answers a
///   grant id directly for size (filesystem.rs `size` falls
///   through to the granted ROM file).
/// * `file_rom_view(grant, 0, len)` opens a read-only view over
///   the whole ROM; `scoped_file_read` (the game_tick rename of
///   `file_read`) reads it in chunks and `scoped_file_close`
///   releases the view.
///
/// Returns `None` when no ROM grant is present or any host call
/// fails, leaving `port.rom` unset: the package keeps its
/// no-ROM behaviour (modelled front end, skeleton gradient
/// in-game) instead of failing the tick. Called from
/// `game_tick` while `port.rom` is `None`, so a grant that
/// arrives late is picked up on a later tick.
pub fn read_rom_from_grant() -> Option<Vec<u8>> {
    let grants = gamepkg::grants().ok()?;
    let grant = grants.iter().find(|g| g.kind == GRANT_KIND_ROM)?;
    let len = gamepkg::file_size(grant.id).ok()?;
    if len == 0 || len > ROM_MAX_BYTES {
        return None;
    }
    let view = gamepkg::file_rom_view(grant.id, 0, len).ok()?;
    let mut rom = vec![0u8; len as usize];
    let mut offset = 0u64;
    while offset < len {
        let end = (offset + ROM_READ_CHUNK).min(len) as usize;
        let n = gamepkg::scoped_file_read(view, offset, &mut rom[offset as usize..end]).ok()?;
        if n == 0 {
            let _ = gamepkg::scoped_file_close(view);
            return None;
        }
        offset += n as u64;
    }
    let _ = gamepkg::scoped_file_close(view);
    Some(rom)
}

/// Per-tick state held across host ticks in the
/// `gamepkg::GameState` cell: the port state, the framebuffer,
/// the stats, and the reused RGBA scratch for present().
pub struct TickState {
    pub port: PortState,
    pub fb: FrameBuffer,
    pub stats: Stats,
    pub present_rgba: Vec<u8>,
}

impl TickState {
    pub fn new(first_frame: u64) -> TickState {
        let mut port = PortState::new();
        port.frame = first_frame;
        let mut present_rgba = Vec::new();
        present_rgba.resize(render::PRESENT_RGBA_LEN, 0);
        TickState {
            port,
            fb: FrameBuffer::new(),
            stats: Stats::new(),
            present_rgba,
        }
    }

    /// Present the current framebuffer to the host (package
    /// path only; the dev launcher is headless and never calls
    /// this). One draw_image of the 320x240 image over the
    /// host's 640x480 logical canvas, nearest-neighbour; the
    /// host submits the queued draws after game_tick returns.
    /// The conversion reuses the scratch buffer, so this
    /// allocates nothing per tick. (TM2 recipe's 51d16e0
    /// draw_image pattern.)
    pub fn present(&mut self) {
        render::framebuffer_to_rgba(&self.fb.pixels, &mut self.present_rgba);
        let _ = gamepkg::draw_image(
            0.0,
            0.0,
            640.0,
            480.0,
            render::PRESENT_WIDTH,
            render::PRESENT_HEIGHT,
            &self.present_rgba,
        );
    }
}

/// Host entry (GamePKG native-service contract). `input` is the
/// host action-button mask; `state` is the opaque port state word
/// the host hands back each tick. Returns the updated state word
/// (the frame counter).
///
/// The per-tick state lives in the host-injected game_state.rs
/// cell (gamepkg::GameState), created on the first tick and
/// seeded with the incoming state word as the frame counter:
/// the front-end state machine, the framebuffer and the stats
/// persist across ticks, and the framebuffer is presented to the
/// host each tick via one tick2d draw_image. The dev launcher
/// never calls this; it keeps its own PortState in a local. If
/// the cell is already borrowed (re-entrant tick, which the host
/// never does), the tick is skipped and the state word is
/// returned unchanged.
///
/// (Earlier this was a stateless shim that rebuilt PortState,
/// the framebuffer and the stats on every call, restarted the
/// front end each tick, and dropped the framebuffer — a real
/// package presented only black.)
static TICK_STATE: gamepkg::GameState<Option<TickState>> = gamepkg::GameState::new(None);

pub fn game_tick(input: u32, state: u64) -> u64 {
    let mut guard = match TICK_STATE.try_lock() {
        Some(g) => g,
        None => return state,
    };
    if guard.is_none() {
        *guard = Some(TickState::new(state));
    }
    let ts = match guard.as_mut() {
        Some(t) => t,
        None => return state,
    };
    // First tick (and any later tick until it succeeds): pull the
    // ROM in through the host grant so levels can load — the same
    // bytes the dev launcher reads from disk. No grant, or a
    // failed read, leaves `port.rom` unset and the tick runs
    // exactly as before.
    if ts.port.rom.is_none() {
        ts.port.rom = read_rom_from_grant();
    }
    let pad = PadState::from_host_mask(input);
    tick(&mut ts.port, &pad, &mut ts.fb, &mut ts.stats);
    ts.present();
    ts.port.frame
}

