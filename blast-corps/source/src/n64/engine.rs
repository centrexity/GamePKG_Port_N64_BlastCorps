//! In-game engine (Phase 3-4): level loading, chase camera,
//! per-frame display-list execution (level + player vehicle),
//! vehicle physics stepping.
//!
//! The per-frame prefix is `hd.c` 2477: `gSPMatrix(projection,
//! LOAD|PROJECTION)`, `gSPMatrix(projection2, MUL|PROJECTION)`,
//! `gSPMatrix(modelview, LOAD|MODELVIEW)`, with
//! `guPerspective(fov 45, aspect 4/3, near 10, far 20000)`
//! and a `guLookAt` chase camera. The level's master display
//! list (header DL indices 6/7/9) renders the terrain and the
//! level's objects with segment 10 holding the 24 runtime
//! matrices; the engine fills segment 10 with identity (the
//! game's per-frame matrix computation, `hd.c` 2773-3011, is
//! a Phase 4 item), so the terrain renders in world space.
//!
//! The player vehicle is rendered in a second pass: its
//! model/DL are gzip files (like the level files), the DL
//! uses segment 6 for vertices and segment 7 for its 10
//! per-part matrices (offsets 0x480..0x700), and its
//! SETTIMG addresses are bare offsets-table indices (see
//! `f3d::scan_bare_texture_indices`). The engine fills
//! segment 7 with identity and places the vehicle with the
//! base modelview instead (per-part matrices are GLOBAL_ASM-sourced (see `matrices.rs`)).

use crate::n64::blast::table_decode;
use crate::n64::deflate::gzip_decompress;
use crate::n64::gameplay::{Gameplay, SFX_COUNTDOWN_BEEP, SFX_COUNTDOWN_GO};
use crate::n64::leveldata::countdown_banner;
use crate::n64::f3d::{
    scan_bare_texture_indices, F3dInterpreter, TextureEntry, GEO_CULL_BACK, GEO_LOD,
    GEO_SHADE, GEO_SHADING_SMOOTH, GEO_ZBUFFER,
};
use crate::n64::gu::{
    identity, look_at, mtx_cat, mtx_f2l, perspective, rotate_f, translate_f, ASPECT_RATIO,
    LEVEL_FOV, PROJ_FAR, PROJ_NEAR,
};
use crate::n64::level::{LevelData, TerrainTri};
use crate::n64::vehicles::{heading_forward, vehicle_info, VehicleInput, VehicleState};
use crate::render::{draw_text_5x7, fill_rect, FrameBuffer, FB_HEIGHT, FB_WIDTH};
use std::sync::Arc;

/// Vehicle model file layout (grounded from the sideswipe
/// model + DL, 2026-11-30): the decompressed `.raw` file has
/// a 0x4C-byte header of u32s; the vertex array starts at
/// file offset 0x520 (the header's 0x520 entry), and the DL's
/// segment-6 VTX offsets are relative to that base. Verified:
/// all 1158 sideswipe vertices parse with flag 0 at base
/// 0x520, bounding box x[-160,161] y[0,309] z[-362,496].
pub const VEHICLE_VTX_BASE: usize = 0x520;
/// Vehicle DL segments: 6 = model vertices, 7 = per-part
/// matrices.
pub const VEHICLE_VTX_SEG: usize = 6;
pub const VEHICLE_MTX_SEG: usize = 7;
/// Level DL segments: 0 = DL file, 8 = display data,
/// 10 = 24 runtime matrices.
pub const LEVEL_DL_SEG: usize = 0;
pub const LEVEL_DISPLAY_SEG: usize = 8;
pub const LEVEL_MTX_SEG: usize = 10;
/// Which header DL offsets are the master display lists:
/// the level's display is split in three. Index 6 points at
/// _dl 0xA868 (calls 8 sub-DLs, ends with ENDDL at 0xA8F0),
/// index 7 points at _dl 0xA8F8 (calls 7 sub-DLs, ends with
/// ENDDL at 0xA978), and index 9 points at _dl 0xA988
/// (calls 4 sub-DLs, ends with ENDDL at 0xA9F0). All three
/// are executed per frame. (Index 8 points at 0xA980, a
/// stray ENDDL that does nothing; index 3 points at 0xA9F8,
/// past the last ENDDL into zero padding.)
pub const MASTER_DL_INDEX: usize = 6;
pub const MASTER_DL_INDEX_2: usize = 7;
pub const MASTER_DL_INDEX_3: usize = 9;

/// Per-frame geometry-mode prefix the game applies before each
/// level display list (`hd.c:2515`, 2544, 2588, 2594, 2747, 2835):
/// `G_ZBUFFER | G_SHADE | G_CULL_BACK | G_LOD | G_SHADING_SMOOTH`.
/// The DL's own SETGEOMETRYMODE/CLEARGEOMETRYMODE commands then
/// modify it. The engine starts each master-DL execution from this
/// base instead of geom_mode 0, so the z-buffer is active (the
/// level DL itself never sets G_ZBUFFER).
pub const LEVEL_GEOM_MODE: u32 =
    GEO_ZBUFFER | GEO_SHADE | GEO_CULL_BACK | GEO_LOD | GEO_SHADING_SMOOTH;
/// Chase camera (file units): 400 behind, 300 above the
/// vehicle; look at the vehicle + 140 up.
pub const CAMERA_BEHIND: f32 = 400.0;
pub const CAMERA_ABOVE: f32 = 300.0;
pub const CAMERA_LOOK_UP: f32 = 140.0;
/// Clear colour for the framebuffer each frame (opaque black;
/// the sky dome geometry covers most of the frame).
pub const CLEAR_RGBA: u32 = 0x000000FF;
/// Pre-level countdown length in frames (`80262840`: `sp34 =
/// (retraceCount - 80367BC0) / 60` seconds; the GO beep fires
/// at second 4, i.e. 240 frames after level load, and play
/// starts the frame after).
pub const COUNTDOWN_FRAMES: u32 = 240;

/// The in-game engine: a loaded level, the player vehicle,
/// and the F3D interpreter that renders them.
pub struct Engine {
    pub level_id: u8,
    pub vehicle_id: u8,
    pub level: LevelData,
    pub terrain: Vec<TerrainTri>,
    pub vehicle: VehicleState,
    pub gameplay: Gameplay,
    pub vehicle_model: Vec<u8>,
    pub vehicle_dl: Vec<u8>,
    /// Shared segment bytes for the per-frame render passes
    /// (built once at load; the passes re-assign cheap Arc
    /// clones instead of re-copying the DL / display data /
    /// matrices every frame).
    pub level_dl_seg: Arc<[u8]>,
    pub level_display_seg: Arc<[u8]>,
    pub level_mtx_seg: Arc<[u8]>,
    pub vehicle_dl_seg: Arc<[u8]>,
    pub vehicle_model_seg: Arc<[u8]>,
    pub vehicle_mtx_seg: Arc<[u8]>,
    pub master_dl: usize,
    pub master_dl_2: usize,
    pub master_dl_3: usize,
    pub f3d: F3dInterpreter,
    pub frame: u64,
    /// Pre-level countdown frames elapsed since load
    /// (`80262840`: 240 frames = 5 seconds, GO at second 4).
    pub countdown_frame: u32,
    /// Last countdown second that raised its SFX (-1: none yet).
    pub countdown_second: i32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for Engine {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Engine")
            .field("level_id", &self.level_id)
            .field("vehicle_id", &self.vehicle_id)
            .field("level", &self.level)
            .field("terrain", &self.terrain)
            .field("vehicle", &self.vehicle)
            .field("gameplay", &self.gameplay)
            .field("vehicle_model", &self.vehicle_model)
            .field("vehicle_dl", &self.vehicle_dl)
            .field("level_dl_seg", &self.level_dl_seg)
            .field("level_display_seg", &self.level_display_seg)
            .field("level_mtx_seg", &self.level_mtx_seg)
            .field("vehicle_dl_seg", &self.vehicle_dl_seg)
            .field("vehicle_model_seg", &self.vehicle_model_seg)
            .field("vehicle_mtx_seg", &self.vehicle_mtx_seg)
            .field("master_dl", &self.master_dl)
            .field("master_dl_2", &self.master_dl_2)
            .field("master_dl_3", &self.master_dl_3)
            .field("f3d", &self.f3d)
            .field("frame", &self.frame)
            .field("countdown_frame", &self.countdown_frame)
            .field("countdown_second", &self.countdown_second)
            .finish()
    }
}

fn identity_matrices(count: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut m = 0usize;
    while m < count {
        let id = mtx_f2l(&identity());
        let mut b = 0usize;
        while b < 64 {
            out.push(id[b]);
            b += 1;
        }
        m += 1;
    }
    out
}

impl Engine {
    /// Load a level and the player vehicle out of a ROM
    /// image. The player vehicle spawns at the level's
    /// player spawn (vehicle type 0) with the requested
    /// vehicle id; the other spawns are AI vehicles (not
    /// driven this phase).
    pub fn load_from_rom(rom: &[u8], level_id: u8, vehicle_id: u8) -> Result<Engine, &'static str> {
        let level = LevelData::from_rom(rom, level_id)?;
        let (terrain, _) = level.terrain_triangles()?;
        let spawns = level.vehicle_spawns()?;
        let mut spawn = None;
        let mut i = 0usize;
        while i < spawns.len() {
            if spawns[i].vehicle_type == 0 {
                spawn = Some(spawns[i]);
                break;
            }
            i += 1;
        }
        let spawn = match spawn {
            Some(spawn) => spawn,
            None => *spawns.first().ok_or("level has no vehicle spawns")?,
        };
        let mut vehicle = VehicleState::from_spawn(&spawn, level.header.gravity as f32);
        vehicle.vehicle_type = vehicle_id;
        // Grounded per-level state (Phase A): the J-Bomb ceiling
        // from the level entry (u1c/u1e, world units — 1D990.c
        // D_803F7C10/D_803F7C14 = unk1C/unk1E << 5 stored) and the
        // D_80367C10 gear-doubling flag (the level is in
        // g_levelsWithIncreasedFOV: 40/43/44/45/46).
        vehicle.level_id = level_id;
        if let Some(entry) = crate::n64::leveldata::level_entry(level_id) {
            vehicle.jb_low = entry.u1c as f32;
            vehicle.jb_high = entry.u1e as f32;
        }
        vehicle.gear_doubled = matches!(level_id, 40 | 43 | 44 | 45 | 46);
        let info = vehicle_info(vehicle_id).ok_or("unknown vehicle id")?;
        if info.model_rom_end <= info.model_rom_start || info.dl_rom_end <= info.dl_rom_start {
            return Err("vehicle has no model data");
        }
        if info.model_rom_end > rom.len() || info.dl_rom_end > rom.len() {
            return Err("vehicle ROM span outside image");
        }
        let (vehicle_model, _) = gzip_decompress(&rom[info.model_rom_start..info.model_rom_end])?;
        let (vehicle_dl, _) = gzip_decompress(&rom[info.dl_rom_start..info.dl_rom_end])?;
        if vehicle_model.len() <= VEHICLE_VTX_BASE {
            return Err("vehicle model too short for vertex data");
        }
        let master_dl = level
            .header
            .dl_file_offset(MASTER_DL_INDEX, level.raw.len())
            .ok_or("level has no master display list")?;
        let master_dl_2 = level
            .header
            .dl_file_offset(MASTER_DL_INDEX_2, level.raw.len())
            .ok_or("level has no second master display list")?;
        let master_dl_3 = level
            .header
            .dl_file_offset(MASTER_DL_INDEX_3, level.raw.len())
            .ok_or("level has no third master display list")?;
        let mut f3d = F3dInterpreter::new();
        // Segment bytes are shared (Arc) across frames: the
        // per-frame render passes re-assign cheap Arc clones
        // instead of re-copying the DL / display data / matrices.
        let level_dl_seg: Arc<[u8]> = Arc::from(level.dl.as_slice());
        let level_display_seg: Arc<[u8]> = Arc::from(level.display_data());
        let level_mtx_seg: Arc<[u8]> = Arc::from(identity_matrices(24));
        let vehicle_dl_seg: Arc<[u8]> = Arc::from(vehicle_dl.as_slice());
        let vehicle_model_seg: Arc<[u8]> = Arc::from(&vehicle_model[VEHICLE_VTX_BASE..]);
        let vehicle_mtx_seg: Arc<[u8]> = Arc::from(identity_matrices(32));
        f3d.set_segment(LEVEL_DL_SEG, level_dl_seg.clone());
        f3d.set_segment(LEVEL_DISPLAY_SEG, level_display_seg.clone());
        f3d.set_segment(LEVEL_MTX_SEG, level_mtx_seg.clone());
        // Level textures: bare offsets-table indices in the
        // DL's SETTIMGs, keyed by the raw address value.
        let indices = scan_bare_texture_indices(&level.dl);
        let mut i = 0usize;
        while i < indices.len() {
            let decoded = table_decode(rom, indices[i] as usize)?;
            f3d.registry.push(TextureEntry {
                key: indices[i],
                data: decoded,
            });
            i += 1;
        }
        // Vehicle textures: bare offsets-table indices.
        let vindices = scan_bare_texture_indices(&vehicle_dl);
        let mut i = 0usize;
        while i < vindices.len() {
            let decoded = table_decode(rom, vindices[i] as usize)?;
            f3d.registry.push(TextureEntry {
                key: vindices[i],
                data: decoded,
            });
            i += 1;
        }
        // Gameplay state (carrier, demolition, timer, scoring).
        // Fresh profile: world progress 1 (platinum needs 12).
        let gameplay = Gameplay::new(level_id, &level, &terrain, 1)?;
        let (proj, norm) = perspective(LEVEL_FOV, ASPECT_RATIO, PROJ_NEAR, PROJ_FAR);
        f3d.proj = proj;
        f3d.persp_norm = norm;
        Ok(Engine {
            level_id,
            vehicle_id,
            level,
            terrain,
            vehicle,
            vehicle_model,
            vehicle_dl,
            level_dl_seg,
            level_display_seg,
            level_mtx_seg,
            vehicle_dl_seg,
            vehicle_model_seg,
            vehicle_mtx_seg,
            master_dl,
            master_dl_2,
            master_dl_3,
            f3d,
            gameplay,
            frame: 0,
            countdown_frame: 0,
            countdown_second: -1,
        })
    }

    /// Chase camera eye and look-at point for the vehicle.
    pub fn camera(&self) -> ([f32; 3], [f32; 3]) {
        let forward = heading_forward(self.vehicle.heading);
        let eye = [
            self.vehicle.pos[0] - forward[0] * CAMERA_BEHIND,
            self.vehicle.pos[1] + CAMERA_ABOVE,
            self.vehicle.pos[2] - forward[2] * CAMERA_BEHIND,
        ];
        let at = [
            self.vehicle.pos[0],
            self.vehicle.pos[1] + CAMERA_LOOK_UP,
            self.vehicle.pos[2],
        ];
        (eye, at)
    }

    /// True while the pre-level countdown is running.
    pub fn countdown_active(&self) -> bool {
        self.countdown_frame < COUNTDOWN_FRAMES
    }

    /// Building kind for the type-0x20 banner name: the kind of
    /// the first counted building (0xBD/RAFTS when there is
    /// none — the `8026FA38` no-match default).
    fn countdown_target_kind(&self) -> u16 {
        let mut i = 0usize;
        while i < self.gameplay.buildings.len() {
            if self.gameplay.buildings[i].building.counts == 1 {
                return self.gameplay.buildings[i].building.kind;
            }
            i += 1;
        }
        0xBD
    }

    /// Draw the pre-level objective banner (`yoshiShow(0x8009)`
    /// in `80262840` case 0) while the countdown runs: a dark
    /// band with the two banner lines, centred. Presentation is
    /// modelled (the port's 5x7 font at scale 2); the texts are
    /// grounded (see `leveldata::countdown_banner`).
    fn draw_countdown_banner(&self, fb: &mut FrameBuffer) {
        let (line1, n1, line2, n2) =
            countdown_banner(self.level_id, self.countdown_target_kind());
        let white = 0xFFFFFFFF;
        fill_rect(fb, 0, 96, FB_WIDTH as i32, 50, 0x101010FF);
        if n1 > 0 {
            let w = (n1 as i32) * 12;
            let text = core::str::from_utf8(&line1[..n1]).unwrap_or("");
            draw_text_5x7(fb, text, (FB_WIDTH as i32 - w) / 2, 102, 2, white);
        }
        let w = (n2 as i32) * 12;
        let text = core::str::from_utf8(&line2[..n2]).unwrap_or("");
        draw_text_5x7(fb, text, (FB_WIDTH as i32 - w) / 2, 124, 2, white);
    }

    /// One physics frame for the player vehicle.
    ///
    /// Pre-level countdown (`func_hd_code_80262840`,
    /// `1D990.c:1225`, state 0x2000): the first 240 frames
    /// after level load are the countdown — `sp34 =
    /// (retraceCount - 80367BC0) / 60` seconds, objective
    /// banner at second 0 (the entry jingle is already played
    /// by the caller at load), SFX 0x96 at seconds 1/2/3, SFX
    /// 0x99 (GO) at second 4, play starting the frame after.
    /// During the countdown the vehicle is held and the
    /// gameplay (carrier, timer, demolition) does not advance:
    /// in retail those run in state 4, reached only when
    /// `sp34 == 4`.
    pub fn step(&mut self, input: &VehicleInput) {
        if self.countdown_frame < COUNTDOWN_FRAMES {
            self.countdown_frame += 1;
            let sec = (self.countdown_frame / 60) as i32;
            if sec != self.countdown_second {
                self.countdown_second = sec;
                match sec {
                    1 | 2 | 3 => self.gameplay.raise_sfx(SFX_COUNTDOWN_BEEP),
                    4 => self.gameplay.raise_sfx(SFX_COUNTDOWN_GO),
                    _ => {}
                }
            }
            return;
        }
        self.vehicle.step(input, &self.terrain);
        self.gameplay.step(&self.vehicle);
    }

    /// Render the level (terrain + level objects) into the
    /// interpreter's framebuffer. Clears the framebuffer and
    /// the z-buffer first.
    pub fn render_level_pass(&mut self) {
        let (eye, at) = self.camera();
        let (proj, norm) = perspective(LEVEL_FOV, ASPECT_RATIO, PROJ_NEAR, PROJ_FAR);
        self.f3d.proj = proj;
        self.f3d.persp_norm = norm;
        self.f3d.mv_stack.clear();
        self.f3d.mv = look_at(eye, at);
        self.f3d
            .set_segment(LEVEL_DL_SEG, self.level_dl_seg.clone());
        self.f3d
            .set_segment(LEVEL_DISPLAY_SEG, self.level_display_seg.clone());
        self.f3d
            .set_segment(LEVEL_MTX_SEG, self.level_mtx_seg.clone());
        self.f3d.rast.clear(CLEAR_RGBA);
        self.f3d.geom_mode = LEVEL_GEOM_MODE;
        self.f3d.execute(LEVEL_DL_SEG, self.master_dl);
        // Second and third master DLs (7 + 4 sub-DLs); the
        // modelview is reset to the camera view first, and the
        // per-frame geometry-mode prefix is re-applied.
        self.f3d.mv_stack.clear();
        self.f3d.mv = look_at(eye, at);
        self.f3d.geom_mode = LEVEL_GEOM_MODE;
        self.f3d.execute(LEVEL_DL_SEG, self.master_dl_2);
        self.f3d.mv_stack.clear();
        self.f3d.mv = look_at(eye, at);
        self.f3d.geom_mode = LEVEL_GEOM_MODE;
        self.f3d.execute(LEVEL_DL_SEG, self.master_dl_3);
    }

    /// Render the player vehicle into the interpreter's
    /// framebuffer, on top of the level pass. The base
    /// modelview places the vehicle at its position and
    /// heading; the DL's segment-7 matrices are identity.
    pub fn render_vehicle_pass(&mut self) {
        let (eye, at) = self.camera();
        let view = look_at(eye, at);
        let heading_deg = self.vehicle.heading * 180.0 / core::f32::consts::PI;
        let rot = rotate_f(heading_deg, [0.0, 1.0, 0.0]);
        let trans = translate_f(self.vehicle.pos[0], self.vehicle.pos[1], self.vehicle.pos[2]);
        let model = mtx_cat(&rot, &trans);
        self.f3d.mv_stack.clear();
        self.f3d.mv = mtx_cat(&model, &view);
        self.f3d
            .set_segment(LEVEL_DL_SEG, self.vehicle_dl_seg.clone());
        self.f3d
            .set_segment(VEHICLE_VTX_SEG, self.vehicle_model_seg.clone());
        self.f3d
            .set_segment(VEHICLE_MTX_SEG, self.vehicle_mtx_seg.clone());
        self.f3d.geom_mode = LEVEL_GEOM_MODE;
        // Phase 8L: buffer the vehicle DL and replay it in
        // reverse with the tile mask (see `flush_deferred`).
        // The level pass above draws forward as before.
        self.f3d.defer_draw = true;
        self.f3d.execute(LEVEL_DL_SEG, 0);
        self.f3d.defer_draw = false;
        self.f3d.flush_deferred();
    }

    /// Render one full frame (level + vehicle) into `fb`.
    /// During the pre-level countdown the objective banner is
    /// drawn over the level render (`80262840` case 0).
    pub fn render_frame(&mut self, fb: &mut FrameBuffer) {
        self.render_level_pass();
        self.render_vehicle_pass();
        fb.pixels.copy_from_slice(&self.f3d.rast.fb.pixels);
        if self.countdown_active() {
            self.draw_countdown_banner(fb);
        }
        self.frame += 1;
    }

    /// Render statistics: (triangles emitted, pixels drawn,
    /// distinct colours, unknown opcodes, texture misses).
    pub fn stats(&self) -> (u32, u32, usize, u32, u32) {
        (
            self.f3d.stats.tris_emitted,
            self.f3d.rast.pixels_drawn,
            self.f3d.rast.distinct_colours(),
            self.f3d.stats.unknown_opcodes,
            self.f3d.stats.tex_misses,
        )
    }
}

/// Count the non-black pixels in a rectangle of a
/// framebuffer (used by the `--level` diagnostics and the
/// engine tests to confirm the vehicle is on screen).
pub fn count_nonblack(fb: &FrameBuffer, x0: usize, y0: usize, w: usize, h: usize) -> usize {
    let mut count = 0usize;
    let mut y = y0;
    while y < y0 + h && y < FB_HEIGHT {
        let mut x = x0;
        while x < x0 + w && x < FB_WIDTH {
            if fb.get(x, y) & 0xFFFFFF00 != 0 {
                count += 1;
            }
            x += 1;
        }
        y += 1;
    }
    count
}

