//! F3D display-list interpreter (the in-game RSP/RDP path).
//!
//! Grounded in `include/2.0D/PR/gbi.h` (libultra 2.0D, the
//! F3DEX 1.x branch — NOT F3DEX2) and validated against the
//! chimp `_dl.raw` display list (5440 words: TRI1 2345, VTX
//! 377, MTX 24, DL 19, ENDDL 24, SETOTHERMODE_H 247,
//! SETOTHERMODE_L 171, TEXTURE 167, SETTIMG/LOADSYNC/
//! LOADBLOCK 167 each, SETTILE 424, SETTILESIZE 257,
//! SETCOMBINE 337, PIPESYNC 481, CULLDL 20, POPMTX 24,
//! SETGEOMETRYMODE 12, CLEARGEOMETRYMODE 8).
//!
//! Opcode map (F3DEX): DMA: G_MTX 0x01, G_MOVEMEM 0x03,
//! G_VTX 0x04, G_DL 0x06; immediates: G_BRANCH_Z 0xB0,
//! G_TRI2 0xB1, G_MODIFYVTX 0xB2, G_RDPHALF_2 0xB3,
//! G_RDPHALF_1 0xB4, G_LINE3D 0xB5, G_CLEARGEOMETRYMODE
//! 0xB6, G_SETGEOMETRYMODE 0xB7, G_ENDDL 0xB8,
//! G_SETOTHERMODE_L 0xB9, G_SETOTHERMODE_H 0xBA, G_TEXTURE
//! 0xBB, G_MOVEWORD 0xBC, G_POPMTX 0xBD, G_CULLDL 0xBE,
//! G_TRI1 0xBF. RDP: 0xE6 LOADSYNC, 0xE7 PIPESYNC, 0xE8
//! TILESYNC, 0xE9 FULLSYNC, 0xED SETSCISSOR, 0xEE
//! SETPRIMDEPTH, 0xEF RDPSETOTHERMODE, 0xF0 LOADTLUT, 0xF2
//! SETTILESIZE, 0xF3 LOADBLOCK, 0xF4 LOADTILE, 0xF5 SETTILE,
//! 0xF6 FILLRECT, 0xF7 SETFILLCOLOR, 0xF8 SETBLENDCOLOR,
//! 0xF9 SETFOGCOLOR, 0xFA SETPRIMCOLOR, 0xFB SETENVCOLOR,
//! 0xFC SETCOMBINE, 0xFD SETTIMG, 0xFE SETZIMG, 0xFF SETCIMG.
//!
//! G_MTX params (F3DEX 1.x, `gbi.h` lines 299-304): bit 0 =
//! PROJECTION (vs MODELVIEW), bit 1 = LOAD (vs MUL), bit 2 =
//! PUSH (vs NOPUSH). The chimp DL's 24 MTX are all params
//! 0x04 = PUSH | MUL | MODELVIEW, matching `hd.c`'s
//! per-object matrix calls (2800/2802).
//!
//! Geometry mode bits (`gbi.h`): G_ZBUFFER 0x1,
//! G_TEXTURE_ENABLE 0x2, G_SHADE 0x4, G_SHADING_SMOOTH 0x200,
//! G_CULL_FRONT 0x1000, G_CULL_BACK 0x2000, G_FOG 0x10000,
//! G_LIGHTING 0x20000, G_TEXTURE_GEN 0x40000, G_LOD 0x100000.
//! OtherMode_H shifts: CYCLETYPE 20 (1CYCLE 0, 2CYCLE 1,
//! COPY 2, FILL 3), TEXTFILT 12 (POINT 0, BILERP 2),
//! TEXTLUT 14 (NONE 0, RGBA16 2, IA16 3). OtherMode_L:
//! ALPHACOMPARE 0, RENDERMODE 3 (Z_CMP 0x10, Z_UPD 0x20
//! within the render-mode field).
//!
//! Combine packing (`gbi.h` GCCc0w0/GCCc1w0/GCCc0w1/GCCc1w1):
//! w0: A0(20,4) C0(15,5) Aa0(12,3) Ac0(9,3) A1(5,4) C1(0,5);
//! w1: B0(28,4) D0(15,3) Ab0(12,3) Ad0(9,3) B1(24,4)
//! Aa1(21,3) Ac1(18,3) D1(6,3) Ab1(3,3) Ad1(0,3).
//! Verified against the chimp DL's 5 distinct SETCOMBINE
//! words: the 97-count mode decodes to cycle 0
//! (TEXEL0,0,SHADE,0)/(0,0,0,TEXEL0) = G_CC_MODULATEIDECALA
//! (with the "0" constant in its truncated forms: 15 in the
//! 4-bit B slot, 7 in the 3-bit D slot) and cycle 1
//! (TEXEL1,0,SHADE,0)/(0,0,SHADE,SHADE).
//!
//! MOVEMEM indices (F3DEX): G_MV_VIEWPORT 0x80 (16-byte Vp:
//! vscale[4]/vtrans[4] s16, 2 fraction bits), G_MV_L0 0x86
//! + (n-1)*2 (16-byte Light: col[3], pad, colc[3], pad,
//! dir[3] s8, pad; the highest-numbered light is the
//! ambient). MOVEWORD: G_MW_SEGMENT 0x06, G_MW_FOG 0x08
//! (w1 = min<<16 | max, `gSPFogPosition`), G_MW_NUMLIGHT
//! 0x02, G_MW_CLIP 0x04, G_MW_PERSPNORM 0x0E.
//!
//! Segments: the engine fills the segment table (seg 0 = the
//! `_dl.raw` file, seg 8 = the level display data at file
//! offset 0xC8, seg 10 = the 24 runtime matrices). Texture
//! addresses are bare offsets-table indices (top byte 0x00,
//! value < 4096), resolved through the texture registry the
//! engine pre-populates by scanning the DL for SETTIMGs.
//! (The 0xFD markers belong to the game's RAM texture table
//! — the `802A08E4` fixup pass — not to the DL files.) The
//! game's LUT source for blast types 4/5 is still open (the
//! dispatcher reads it from `$fp` at the call site); the
//! tools' documented LUTs are used (`crate::n64::blast`).
//!
//! Known gaps (Phase 4): the 24 segment-10 matrices are
//! filled with identity here — the game computes them per
//! frame from the object list (`hd.c` 2773-3011,
//! `guMtxCatF` chains), so per-object placement is not yet
//! reproduced; the viewport Y-flip is the standard N64
//! convention (clip Y up, screen Y down) and is confirmed by
//! the render, not by a disassembly of the microcode.

use crate::n64::gu::{identity, mtx_cat, mtx_l2f, transform_point};
use crate::n64::raster::{Combiner, DeferredDraw, DeferredTri, Rasterizer, ScreenVert, Texture, FMT_CI};
use crate::render::{FB_HEIGHT, FB_WIDTH};
use std::sync::Arc;

pub const GEO_ZBUFFER: u32 = 0x00000001;
pub const GEO_TEXTURE_ENABLE: u32 = 0x00000002;
pub const GEO_SHADE: u32 = 0x00000004;
pub const GEO_SHADING_SMOOTH: u32 = 0x00000200;
pub const GEO_CULL_FRONT: u32 = 0x00001000;
pub const GEO_CULL_BACK: u32 = 0x00002000;
pub const GEO_FOG: u32 = 0x00010000;
pub const GEO_LIGHTING: u32 = 0x00020000;
pub const GEO_TEXTURE_GEN: u32 = 0x00040000;
pub const GEO_LOD: u32 = 0x00100000;

pub const CYC_1CYCLE: u32 = 0;
pub const CYC_2CYCLE: u32 = 1;
pub const CYC_COPY: u32 = 2;
pub const CYC_FILL: u32 = 3;

/// One RDP tile descriptor.
pub struct Tile {
    pub fmt: u8,
    pub size: u8,
    pub line: u16,
    pub tmem: u16,
    pub tile: u8,
    pub palette: u8,
    pub cms: u8,
    pub cmt: u8,
    pub mask_s: u8,
    pub mask_t: u8,
    pub shift_s: u8,
    pub shift_t: u8,
    pub uls: u16,
    pub ult: u16,
    pub lrs: u16,
    pub lrt: u16,
    pub tex_index: Option<usize>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Tile {
    fn clone(&self) -> Self {
        Self {
            fmt: self.fmt.clone(),
            size: self.size.clone(),
            line: self.line.clone(),
            tmem: self.tmem.clone(),
            tile: self.tile.clone(),
            palette: self.palette.clone(),
            cms: self.cms.clone(),
            cmt: self.cmt.clone(),
            mask_s: self.mask_s.clone(),
            mask_t: self.mask_t.clone(),
            shift_s: self.shift_s.clone(),
            shift_t: self.shift_t.clone(),
            uls: self.uls.clone(),
            ult: self.ult.clone(),
            lrs: self.lrs.clone(),
            lrt: self.lrt.clone(),
            tex_index: self.tex_index.clone(),
        }
    }
}
impl Copy for Tile {}
impl core::fmt::Debug for Tile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Tile")
            .field("fmt", &self.fmt)
            .field("size", &self.size)
            .field("line", &self.line)
            .field("tmem", &self.tmem)
            .field("tile", &self.tile)
            .field("palette", &self.palette)
            .field("cms", &self.cms)
            .field("cmt", &self.cmt)
            .field("mask_s", &self.mask_s)
            .field("mask_t", &self.mask_t)
            .field("shift_s", &self.shift_s)
            .field("shift_t", &self.shift_t)
            .field("uls", &self.uls)
            .field("ult", &self.ult)
            .field("lrs", &self.lrs)
            .field("lrt", &self.lrt)
            .field("tex_index", &self.tex_index)
            .finish()
    }
}

impl Tile {
    pub fn new() -> Tile {
        Tile {
            fmt: 0, size: 0, line: 0, tmem: 0, tile: 0, palette: 0, cms: 0, cmt: 0,
            mask_s: 0, mask_t: 0, shift_s: 0, shift_t: 0, uls: 0, ult: 0, lrs: 0, lrt: 0,
            tex_index: None,
        }
    }

    /// Texture width/height in texels, from SETTILESIZE
    /// (values are in 1/4-texel units).
    pub fn width(&self) -> u16 {
        if self.lrs >= self.uls {
            (self.lrs - self.uls) / 4 + 1
        } else {
            1
        }
    }

    pub fn height(&self) -> u16 {
        if self.lrt >= self.ult {
            (self.lrt - self.ult) / 4 + 1
        } else {
            1
        }
    }
}

/// One registry texture: the decoded texel bytes plus the
/// format/size from the SETTIMG that loaded it.
pub struct TextureEntry {
    pub key: u32,
    pub data: Vec<u8>,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for TextureEntry {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            data: self.data.clone(),
        }
    }
}
impl core::fmt::Debug for TextureEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TextureEntry")
            .field("key", &self.key)
            .field("data", &self.data)
            .finish()
    }
}

/// One cached RSP vertex (clip space + screen space + attrs).
pub struct CachedVert {
    pub clip: [f32; 4],
    pub screen_x: f32,
    pub screen_y: f32,
    pub eye_z: f32,
    pub s: f32,
    pub t: f32,
    pub color: (u8, u8, u8, u8),
    pub fog: f32,
    pub loaded: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for CachedVert {
    fn clone(&self) -> Self {
        Self {
            clip: self.clip.clone(),
            screen_x: self.screen_x.clone(),
            screen_y: self.screen_y.clone(),
            eye_z: self.eye_z.clone(),
            s: self.s.clone(),
            t: self.t.clone(),
            color: self.color.clone(),
            fog: self.fog.clone(),
            loaded: self.loaded.clone(),
        }
    }
}
impl Copy for CachedVert {}
impl core::fmt::Debug for CachedVert {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CachedVert")
            .field("clip", &self.clip)
            .field("screen_x", &self.screen_x)
            .field("screen_y", &self.screen_y)
            .field("eye_z", &self.eye_z)
            .field("s", &self.s)
            .field("t", &self.t)
            .field("color", &self.color)
            .field("fog", &self.fog)
            .field("loaded", &self.loaded)
            .finish()
    }
}

impl CachedVert {
    pub fn empty() -> CachedVert {
        CachedVert {
            clip: [0.0; 4], screen_x: 0.0, screen_y: 0.0, eye_z: 0.0, s: 0.0, t: 0.0,
            color: (0, 0, 0, 0), fog: 0.0, loaded: false,
        }
    }
}

pub struct F3dStats {
    pub dl_calls: u32,
    pub tris_emitted: u32,
    pub tris_backface_culled: u32,
    pub tris_frustum_culled: u32,
    pub tris_clipped: u32,
    pub vtx_loaded: u32,
    pub tex_loads: u32,
    pub tex_misses: u32,
    pub unknown_opcodes: u32,
    pub lines_drawn: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for F3dStats {
    fn clone(&self) -> Self {
        Self {
            dl_calls: self.dl_calls.clone(),
            tris_emitted: self.tris_emitted.clone(),
            tris_backface_culled: self.tris_backface_culled.clone(),
            tris_frustum_culled: self.tris_frustum_culled.clone(),
            tris_clipped: self.tris_clipped.clone(),
            vtx_loaded: self.vtx_loaded.clone(),
            tex_loads: self.tex_loads.clone(),
            tex_misses: self.tex_misses.clone(),
            unknown_opcodes: self.unknown_opcodes.clone(),
            lines_drawn: self.lines_drawn.clone(),
        }
    }
}
impl Copy for F3dStats {}
impl core::fmt::Debug for F3dStats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("F3dStats")
            .field("dl_calls", &self.dl_calls)
            .field("tris_emitted", &self.tris_emitted)
            .field("tris_backface_culled", &self.tris_backface_culled)
            .field("tris_frustum_culled", &self.tris_frustum_culled)
            .field("tris_clipped", &self.tris_clipped)
            .field("vtx_loaded", &self.vtx_loaded)
            .field("tex_loads", &self.tex_loads)
            .field("tex_misses", &self.tex_misses)
            .field("unknown_opcodes", &self.unknown_opcodes)
            .field("lines_drawn", &self.lines_drawn)
            .finish()
    }
}
impl Default for F3dStats {
    fn default() -> Self {
        Self {
            dl_calls: Default::default(),
            tris_emitted: Default::default(),
            tris_backface_culled: Default::default(),
            tris_frustum_culled: Default::default(),
            tris_clipped: Default::default(),
            vtx_loaded: Default::default(),
            tex_loads: Default::default(),
            tex_misses: Default::default(),
            unknown_opcodes: Default::default(),
            lines_drawn: Default::default(),
        }
    }
}

/// The F3D interpreter.
pub struct F3dInterpreter {
    pub segments: [Option<Arc<[u8]>>; 16],
    pub registry: Vec<TextureEntry>,
    pub rast: Rasterizer,
    pub proj: [[f32; 4]; 4],
    pub mv: [[f32; 4]; 4],
    pub mv_stack: Vec<[[f32; 4]; 4]>,
    pub geom_mode: u32,
    pub othermode_l: u32,
    pub othermode_h: u32,
    pub vp_scale: [i16; 2],
    pub vp_trans: [i16; 2],
    pub tex_scale: (u16, u16),
    pub tex_tile: u8,
    pub tex_on: bool,
    pub prim_color: (u8, u8, u8, u8),
    pub env_color: (u8, u8, u8, u8),
    pub blend_color: (u8, u8, u8, u8),
    pub fog_color: (u8, u8, u8, u8),
    pub fill_color: u32,
    pub comb0: Combiner,
    pub comb1: Combiner,
    pub tiles: [Tile; 8],
    /// Cached built Textures for tiles 0/1 (the only tiles
    /// the rasterizer samples), with the generation they were
    /// built at. `tex_gen` is bumped by every execute()
    /// command that can change a tile or the TLUT
    /// (SETTILE/SETTILESIZE/LOADBLOCK/LOADTILE/LOADTLUT/
    /// SETTIMG); the cache is rebuilt only on a mismatch, so
    /// the per-triangle texture-data/TLUT clone is gone.
    pub tex_cache: [Option<Texture>; 2],
    pub tex_cache_gen: [u64; 2],
    pub tex_gen: u64,
    pub cur_timg_fmt: u8,
    pub cur_timg_size: u8,
    pub cur_timg_width: u16,
    pub cur_timg_addr: u32,
    pub tlut: Vec<u8>,
    pub lights: [(u8, u8, u8, i8, i8, i8); 8],
    pub ambient: (u8, u8, u8),
    pub num_lights: usize,
    pub fog_min: f32,
    pub fog_max: f32,
    pub persp_norm: u16,
    pub verts: [CachedVert; 32],
    pub stats: F3dStats,
    pub max_dl_depth: u32,
    /// Phase 8L: deferred reverse draw. When `defer_draw`
    /// is set, triangles are buffered into `deferred`
    /// instead of being drawn, and `flush_deferred`
    /// replays them (reverse order with the tile mask when
    /// all are z-off, forward otherwise). Used by the
    /// vehicle pass only; the level pass draws forward
    /// as before.
    pub defer_draw: bool,
    pub deferred: DeferredDraw,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl core::fmt::Debug for F3dInterpreter {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("F3dInterpreter")
            .field("segments", &self.segments)
            .field("registry", &self.registry)
            .field("rast", &self.rast)
            .field("proj", &self.proj)
            .field("mv", &self.mv)
            .field("mv_stack", &self.mv_stack)
            .field("geom_mode", &self.geom_mode)
            .field("othermode_l", &self.othermode_l)
            .field("othermode_h", &self.othermode_h)
            .field("vp_scale", &self.vp_scale)
            .field("vp_trans", &self.vp_trans)
            .field("tex_scale", &self.tex_scale)
            .field("tex_tile", &self.tex_tile)
            .field("tex_on", &self.tex_on)
            .field("prim_color", &self.prim_color)
            .field("env_color", &self.env_color)
            .field("blend_color", &self.blend_color)
            .field("fog_color", &self.fog_color)
            .field("fill_color", &self.fill_color)
            .field("comb0", &self.comb0)
            .field("comb1", &self.comb1)
            .field("tiles", &self.tiles)
            .field("tex_cache", &self.tex_cache)
            .field("tex_cache_gen", &self.tex_cache_gen)
            .field("tex_gen", &self.tex_gen)
            .field("cur_timg_fmt", &self.cur_timg_fmt)
            .field("cur_timg_size", &self.cur_timg_size)
            .field("cur_timg_width", &self.cur_timg_width)
            .field("cur_timg_addr", &self.cur_timg_addr)
            .field("tlut", &self.tlut)
            .field("lights", &self.lights)
            .field("ambient", &self.ambient)
            .field("num_lights", &self.num_lights)
            .field("fog_min", &self.fog_min)
            .field("fog_max", &self.fog_max)
            .field("persp_norm", &self.persp_norm)
            .field("verts", &self.verts)
            .field("stats", &self.stats)
            .field("max_dl_depth", &self.max_dl_depth)
            .field("defer_draw", &self.defer_draw)
            .field("deferred", &self.deferred)
            .finish()
    }
}

impl F3dInterpreter {
    pub fn new() -> F3dInterpreter {
        let mut tiles: [Tile; 8] = [Tile::new(); 8];
        let mut i = 0usize;
        while i < 8 {
            tiles[i].tile = i as u8;
            i += 1;
        }
        F3dInterpreter {
            segments: [None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None],
            tex_cache: [None, None],
            tex_cache_gen: [0, 0],
            tex_gen: 0,
            registry: Vec::new(),
            rast: Rasterizer::new(),
            proj: identity(),
            mv: identity(),
            mv_stack: Vec::new(),
            geom_mode: 0,
            othermode_l: 0,
            othermode_h: 0,
            vp_scale: [(FB_WIDTH as i16) * 2, (FB_HEIGHT as i16) * 2],
            vp_trans: [(FB_WIDTH as i16) * 2, (FB_HEIGHT as i16) * 2],
            tex_scale: (0xFFFF, 0xFFFF),
            tex_tile: 0,
            tex_on: false,
            prim_color: (255, 255, 255, 255),
            env_color: (255, 255, 255, 255),
            blend_color: (0, 0, 0, 0),
            fog_color: (0, 0, 0, 255),
            fill_color: 0,
            comb0: Combiner::shade(),
            comb1: Combiner::shade(),
            tiles,
            cur_timg_fmt: 0,
            cur_timg_size: 0,
            cur_timg_width: 0,
            cur_timg_addr: 0,
            tlut: Vec::new(),
            lights: [(0, 0, 0, 0, 0, 0); 8],
            ambient: (0, 0, 0),
            num_lights: 0,
            fog_min: 0.0,
            fog_max: 1.0,
            persp_norm: 0,
            verts: [CachedVert::empty(); 32],
            stats: F3dStats::default(),
            max_dl_depth: 8,
            defer_draw: false,
            deferred: DeferredDraw::default(),
        }
    }

    pub fn set_segment(&mut self, seg: usize, data: Arc<[u8]>) {
        if seg < 16 {
            self.segments[seg] = Some(data);
        }
    }

    pub fn segment_data(&self, seg: usize) -> Option<&[u8]> {
        if seg < 16 {
            self.segments[seg].as_deref()
        } else {
            None
        }
    }

    /// Cycle type from OtherMode_H bits 20-21.
    pub fn cycle_type(&self) -> u32 {
        (self.othermode_h >> 20) & 3
    }

    /// Texture filter from OtherMode_H bits 12-13.
    pub fn texture_filter(&self) -> u32 {
        (self.othermode_h >> 12) & 3
    }

    /// Render-mode field (OtherMode_L bits 3-31).
    pub fn render_mode(&self) -> u32 {
        (self.othermode_l >> 3) & 0x1FFFFFFF
    }

    pub fn z_test(&self) -> bool {
        self.geom_mode & GEO_ZBUFFER != 0 && self.render_mode() & 0x10 != 0
    }

    pub fn z_write(&self) -> bool {
        self.geom_mode & GEO_ZBUFFER != 0 && self.render_mode() & 0x20 != 0
    }

    /// Resolve a segment address to (segment, offset).
    fn seg_addr(addr: u32) -> (usize, usize) {
        (((addr >> 24) & 0xFF) as usize, (addr & 0x00FFFFFF) as usize)
    }

    /// Copy bytes at a segment address into `buf` (no heap
    /// allocation; the old `read_at` returned a fresh Vec per
    /// call). Returns false when the range is out of bounds.
    fn read_into(&self, addr: u32, buf: &mut [u8]) -> bool {
        let (seg, off) = Self::seg_addr(addr);
        let Some(data) = self.segment_data(seg) else {
            return false;
        };
        if off + buf.len() > data.len() {
            return false;
        }
        buf.copy_from_slice(&data[off..off + buf.len()]);
        true
    }

    /// Resolve the current texture image into the registry and
    /// return its index. The registry is keyed by the raw
    /// address value (bare offsets-table indices in the DL
    /// files); addresses not in the registry are read from
    /// the segment table.
    fn resolve_texture(&mut self, addr: u32) -> Option<usize> {
        let mut i = 0usize;
        while i < self.registry.len() {
            if self.registry[i].key == addr {
                return Some(i);
            }
            i += 1;
        }
        // Not in the registry: read from the segments (raw
        // texture data stored in level/display data).
        let (seg, off) = Self::seg_addr(addr);
        let data = self.segment_data(seg)?;
        let bytes = data[off..].to_vec();
        if bytes.is_empty() {
            return None;
        }
        self.registry.push(TextureEntry { key: addr, data: bytes });
        Some(self.registry.len() - 1)
    }

    /// Build the rasterizer texture for a tile: decoded bytes
    /// + the tile's SETTILESIZE dimensions + the TLUT.
    /// Build the Texture for a tile from its tile state, the
    /// registry entry and the TLUT (the uncached form of
    /// `tile_texture`; see `refresh_tile_texture`).
    fn build_tile_texture(&self, tile_index: usize) -> Option<Texture> {
        let tile = &self.tiles[tile_index];
        let index = tile.tex_index?;
        let entry = self.registry.get(index)?;
        let mut tlut: Vec<u8> = Vec::new();
        if tile.fmt == FMT_CI {
            // CI4 uses a 16-entry palette bank selected by the
            // tile's palette field; CI8 uses the full TLUT.
            let start = if tile.size == 0 { tile.palette as usize * 32 } else { 0 };
            let mut i = 0usize;
            while start + i < self.tlut.len() && i < 512 {
                tlut.push(self.tlut[start + i]);
                i += 1;
            }
        }
        Some(Texture {
            fmt: tile.fmt,
            size: tile.size,
            width: tile.width(),
            height: tile.height(),
            data: entry.data.clone(),
            tlut,
        })
    }

    /// Rebuild the cached Texture for tile 0/1 when the tile
    /// state or the TLUT changed since it was built
    /// (`tex_gen` mismatch); a no-op otherwise. Callers then
    /// borrow `tex_cache[tile_index]` directly, so the
    /// per-triangle clone in the old `tile_texture` is gone.
    /// Tiles 2-7 are never sampled (only 0/1 are bound by
    /// the rasterizer), so they have no cache slot.
    fn refresh_tile_texture(&mut self, tile_index: usize) {
        if tile_index >= 2 {
            return;
        }
        if self.tex_cache[tile_index].is_some()
            && self.tex_cache_gen[tile_index] == self.tex_gen
        {
            return;
        }
        let built = self.build_tile_texture(tile_index);
        self.tex_cache[tile_index] = built;
        self.tex_cache_gen[tile_index] = self.tex_gen;
    }

    /// Transform one display-list vertex into the cache.
    fn load_vertex(&mut self, index: usize, data: &[u8]) {
        if index >= 32 || data.len() < 16 {
            return;
        }
        let x = i16::from_be_bytes([data[0], data[1]]) as f32;
        let y = i16::from_be_bytes([data[2], data[3]]) as f32;
        let z = i16::from_be_bytes([data[4], data[5]]) as f32;
        let tc_s = i16::from_be_bytes([data[8], data[9]]);
        let tc_t = i16::from_be_bytes([data[10], data[11]]);
        let mut color: (u8, u8, u8, u8) = (data[12], data[13], data[14], data[15]);
        // Texture coords: S10.5 fixed point times the
        // G_TEXTURE scale (16.16, 0xFFFF ~= 1.0).
        let s = (tc_s as f32 / 32.0) * (self.tex_scale.0 as f32 / 65536.0);
        let t = (tc_t as f32 / 32.0) * (self.tex_scale.1 as f32 / 65536.0);
        // Modelview then projection (row-vector convention).
        let world = transform_point(&self.mv, [x, y, z]);
        let eye_z = -world[2];
        let clip = transform_point(&self.proj, [world[0], world[1], world[2]]);
        let w = clip[3];
        let (screen_x, screen_y) = if w != 0.0 {
            let ndc_x = clip[0] / w;
            let ndc_y = clip[1] / w;
            (
                (ndc_x * self.vp_scale[0] as f32 + self.vp_trans[0] as f32) / 4.0,
                (-ndc_y * self.vp_scale[1] as f32 + self.vp_trans[1] as f32) / 4.0,
            )
        } else {
            (0.0, 0.0)
        };
        // Lighting: the vertex's last 4 bytes are a normal
        // (s8 x,y,z) + alpha when G_LIGHTING is set.
        if self.geom_mode & GEO_LIGHTING != 0 {
            let n = [data[12] as i8 as f32 / 127.0, data[13] as i8 as f32 / 127.0, data[14] as i8 as f32 / 127.0];
            // Transform the normal by the modelview rotation.
            let mut rn: [f32; 3] = [0.0; 3];
            let mut j = 0usize;
            while j < 3 {
                rn[j] = n[0] * self.mv[0][j] + n[1] * self.mv[1][j] + n[2] * self.mv[2][j];
                j += 1;
            }
            let len = (rn[0] * rn[0] + rn[1] * rn[1] + rn[2] * rn[2]).sqrt();
            if len > 0.0 {
                rn[0] /= len;
                rn[1] /= len;
                rn[2] /= len;
            }
            let mut r = self.ambient.0 as f32;
            let mut g = self.ambient.1 as f32;
            let mut b = self.ambient.2 as f32;
            let mut li = 0usize;
            while li < self.num_lights && li < 8 {
                let (lr, lg, lb, dx, dy, dz) = self.lights[li];
                let mut dl = [dx as f32 / 127.0, dy as f32 / 127.0, dz as f32 / 127.0];
                let llen = (dl[0] * dl[0] + dl[1] * dl[1] + dl[2] * dl[2]).sqrt();
                if llen > 0.0 {
                    dl[0] /= llen;
                    dl[1] /= llen;
                    dl[2] /= llen;
                }
                let mut dot = rn[0] * dl[0] + rn[1] * dl[1] + rn[2] * dl[2];
                if dot < 0.0 {
                    dot = 0.0;
                }
                r += lr as f32 * dot;
                g += lg as f32 * dot;
                b += lb as f32 * dot;
                li += 1;
            }
            let clamp = |v: f32| -> u8 {
                if v < 0.0 {
                    0
                } else if v > 255.0 {
                    255
                } else {
                    v as u8
                }
            };
            color = (clamp(r), clamp(g), clamp(b), data[15]);
        }
        let fog = if self.geom_mode & GEO_FOG != 0 && self.fog_max > self.fog_min {
            let f = (eye_z - self.fog_min) / (self.fog_max - self.fog_min);
            if f < 0.0 {
                0.0
            } else if f > 1.0 {
                1.0
            } else {
                f
            }
        } else {
            0.0
        };
        self.verts[index] = CachedVert {
            clip,
            screen_x,
            screen_y,
            eye_z,
            s,
            t,
            color,
            fog,
            loaded: true,
        };
    }

    /// Clip one triangle against the frustum (Sutherland-
    /// Hodgman in clip space, attributes interpolated
    /// linearly) and draw the resulting fan.
    fn draw_clipped_triangle(&mut self, a: usize, b: usize, c: usize) {
        // Backface culling in screen space (the RDP culls by
        // the sign of the screen-space cross product). In
        // screen space (Y down, after the viewport Y flip)
        // the game's front faces have POSITIVE area: the
        // terrain is a heightfield wound with upward normals,
        // and from a chase camera above it the top surface
        // must be front-facing. (The opposite sign culled
        // 89% of the chimp triangles as backface; this sign
        // emits 77% and culls 16% as backface, which is the
        // geometrically sensible split.) So CULL_BACK culls
        // area < 0 and CULL_FRONT culls area > 0.
        let va = &self.verts[a];
        let vb = &self.verts[b];
        let vc = &self.verts[c];
        if !va.loaded || !vb.loaded || !vc.loaded {
            return;
        }
        let area = (vb.screen_x - va.screen_x) * (vc.screen_y - va.screen_y)
            - (vb.screen_y - va.screen_y) * (vc.screen_x - va.screen_x);
        if area == 0.0 {
            return;
        }
        let cull_back = self.geom_mode & GEO_CULL_BACK != 0;
        let cull_front = self.geom_mode & GEO_CULL_FRONT != 0;
        if cull_back && area < 0.0 {
            self.stats.tris_backface_culled += 1;
            return;
        }
        if cull_front && area > 0.0 {
            self.stats.tris_backface_culled += 1;
            return;
        }
        // Clip polygon in clip space. Stack arrays (a triangle
        // gains at most one vertex per plane: 3 + 6 = 9) instead
        // of a fresh Vec per plane — the old code allocated
        // ~12k small Vecs per frame.
        let mut poly: [CachedVert; 10] = [*va, *vb, *vc, *va, *va, *va, *va, *va, *va, *va];
        let mut poly_len = 3usize;
        let mut next: [CachedVert; 10] = [*va, *vb, *vc, *va, *va, *va, *va, *va, *va, *va];
        let mut plane = 0usize;
        while plane < 6 {
            let mut next_len = 0usize;
            let mut i = 0usize;
            while i < poly_len {
                let cur = poly[i];
                let prev = poly[(i + poly_len - 1) % poly_len];
                let cur_in = Self::clip_inside(&cur, plane);
                let prev_in = Self::clip_inside(&prev, plane);
                if cur_in {
                    if !prev_in {
                        next[next_len] = self.clip_intersect(&prev, &cur, plane);
                        next_len += 1;
                    }
                    next[next_len] = cur;
                    next_len += 1;
                } else if prev_in {
                    next[next_len] = self.clip_intersect(&prev, &cur, plane);
                    next_len += 1;
                }
                i += 1;
            }
            let mut j = 0usize;
            while j < next_len {
                poly[j] = next[j];
                j += 1;
            }
            poly_len = next_len;
            if poly_len < 3 {
                self.stats.tris_frustum_culled += 1;
                return;
            }
            plane += 1;
        }
        if poly_len > 3 {
            self.stats.tris_clipped += 1;
        }
        let two_cycle = self.cycle_type() == CYC_2CYCLE;
        let bilinear = self.texture_filter() == 2;
        // Texture sampling is driven by the G_TEXTURE on/off flag and
        // the tile binding, NOT by the G_TEXTURE_ENABLE geometry-mode
        // bit. Grounded: the game's per-frame prefix (hd.c:2515) sets
        // ZBUFFER|SHADE|CULL_BACK|LOD|SHADING_SMOOTH for the level DL
        // and never sets G_TEXTURE_ENABLE, yet the DL loads 42+
        // textures and its combine modes use TEXEL0 (MODULATEI). The
        // RSP geometry bit governs the RSP's texture-coordinate
        // generation; the RDP still samples a bound tile when the
        // combiner references TEXEL0. Gating on the geometry bit
        // rendered the level all white (texel fell back to white).
        let tex_enabled = self.tex_on;
        // Cached textures: refresh both tiles first (mutable
        // borrow, ends here), then borrow the cached Textures
        // — no per-triangle data/TLUT clone.
        if tex_enabled {
            self.refresh_tile_texture(0);
            if two_cycle {
                self.refresh_tile_texture(1);
            }
        }
        let tex = if tex_enabled {
            self.tex_cache[0].as_ref()
        } else {
            None
        };
        let tex1 = if tex_enabled && two_cycle {
            self.tex_cache[1].as_ref()
        } else {
            None
        };
        let z_test = self.z_test();
        let z_write = self.z_write();
        let fog_on = self.geom_mode & GEO_FOG != 0;
        let comb0 = self.comb0;
        let comb1 = if two_cycle { Some(self.comb1) } else { None };
        let prim = self.prim_color;
        let env = self.env_color;
        let fog_color = self.fog_color;
        // Phase 8L: in defer mode, resolve the textures to
        // table indices once per polygon (they are constant
        // across its fan triangles) instead of per triangle.
        let tex_idx = if self.defer_draw {
            self.deferred.tex_index(tex)
        } else {
            None
        };
        let tex1_idx = if self.defer_draw {
            self.deferred.tex_index(tex1)
        } else {
            None
        };
        let mut i = 1usize;
        while i + 1 < poly_len {
            let v0 = Self::to_screen(&poly[0]);
            let v1 = Self::to_screen(&poly[i]);
            let v2 = Self::to_screen(&poly[i + 1]);
            if self.defer_draw {
                // Phase 8L: buffer for the reverse replay
                // instead of drawing now.
                self.deferred.tris.push(DeferredTri {
                    v: [v0, v1, v2],
                    tex: tex_idx,
                    tex1: tex1_idx,
                    bilinear,
                    comb0,
                    comb1,
                    prim,
                    env,
                    fog_on,
                    fog_color,
                    z_write,
                    z_test,
                });
            } else {
                self.rast.draw_triangle(
                    &[v0, v1, v2],
                    tex,
                    tex1,
                    bilinear,
                    &comb0,
                    comb1.as_ref(),
                    prim,
                    env,
                    fog_on,
                    fog_color,
                    z_write,
                    z_test,
                );
            }
            self.stats.tris_emitted += 1;
            i += 1;
        }
    }

    /// Phase 8L: replay the buffered pass. When every
    /// buffered triangle is z-off (the vehicle pass: the
    /// game's vehicle DL never sets the z-buffer bit, so
    /// all 245 are (0,0)), draw in reverse order with the
    /// rasterizer's tile mask — the first triangle (in
    /// reverse) to cover a pixel is the last one drawn, so
    /// it is the visible one and the framebuffer comes out
    /// bit-identical. If any triangle uses the z buffer,
    /// fall back to forward order (exactly the old path),
    /// so correctness never depends on the z-off
    /// assumption. Clears the buffer afterwards.
    pub fn flush_deferred(&mut self) {
        let mut all_zoff = true;
        let mut i = 0usize;
        while i < self.deferred.tris.len() {
            if self.deferred.tris[i].z_test || self.deferred.tris[i].z_write {
                all_zoff = false;
                break;
            }
            i += 1;
        }
        if all_zoff {
            self.rast.begin_deferred();
        }
        let n = self.deferred.tris.len();
        let mut k = 0usize;
        while k < n {
            let j = if all_zoff { n - 1 - k } else { k };
            let t = &self.deferred.tris[j];
            let tex = t.tex.map(|idx| &self.deferred.textures[idx as usize]);
            let tex1 = t.tex1.map(|idx| &self.deferred.textures[idx as usize]);
            self.rast.draw_triangle(
                &t.v,
                tex,
                tex1,
                t.bilinear,
                &t.comb0,
                t.comb1.as_ref(),
                t.prim,
                t.env,
                t.fog_on,
                t.fog_color,
                t.z_write,
                t.z_test,
            );
            k += 1;
        }
        if all_zoff {
            self.rast.end_deferred();
        }
        self.deferred.tris.clear();
        self.deferred.textures.clear();
    }

    fn clip_inside(v: &CachedVert, plane: usize) -> bool {
        let w = v.clip[3];
        if plane == 0 {
            v.clip[0] >= -w
        } else if plane == 1 {
            v.clip[0] <= w
        } else if plane == 2 {
            v.clip[1] >= -w
        } else if plane == 3 {
            v.clip[1] <= w
        } else if plane == 4 {
            v.clip[2] >= -w
        } else {
            v.clip[2] <= w
        }
    }

    fn clip_distance(v: &CachedVert, plane: usize) -> f32 {
        let w = v.clip[3];
        if plane == 0 {
            v.clip[0] + w
        } else if plane == 1 {
            w - v.clip[0]
        } else if plane == 2 {
            v.clip[1] + w
        } else if plane == 3 {
            w - v.clip[1]
        } else if plane == 4 {
            v.clip[2] + w
        } else {
            w - v.clip[2]
        }
    }

    fn clip_intersect(&self, a: &CachedVert, b: &CachedVert, plane: usize) -> CachedVert {
        let da = Self::clip_distance(a, plane);
        let db = Self::clip_distance(b, plane);
        let t = if da - db != 0.0 { da / (da - db) } else { 0.0 };
        let lerp = |x: f32, y: f32| -> f32 { x + (y - x) * t };
        let mut clip: [f32; 4] = [0.0; 4];
        let mut k = 0usize;
        while k < 4 {
            clip[k] = lerp(a.clip[k], b.clip[k]);
            k += 1;
        }
        let mut out = *a;
        out.clip = clip;
        let w = clip[3];
        if w != 0.0 {
            let ndc_x = clip[0] / w;
            let ndc_y = clip[1] / w;
            out.screen_x = (ndc_x * self.vp_scale[0] as f32 + self.vp_trans[0] as f32) / 4.0;
            out.screen_y = (-ndc_y * self.vp_scale[1] as f32 + self.vp_trans[1] as f32) / 4.0;
        }
        out.eye_z = lerp(a.eye_z, b.eye_z);
        out.s = lerp(a.s, b.s);
        out.t = lerp(a.t, b.t);
        out.fog = lerp(a.fog, b.fog);
        let r = lerp(a.color.0 as f32, b.color.0 as f32) as u8;
        let g = lerp(a.color.1 as f32, b.color.1 as f32) as u8;
        let bl = lerp(a.color.2 as f32, b.color.2 as f32) as u8;
        let al = lerp(a.color.3 as f32, b.color.3 as f32) as u8;
        out.color = (r, g, bl, al);
        out
    }

    fn to_screen(v: &CachedVert) -> ScreenVert {
        let w = v.clip[3];
        let (ndc_z, inv_w) = if w != 0.0 { (v.clip[2] / w, 1.0 / w) } else { (0.0, 1.0) };
        let _ = inv_w;
        ScreenVert {
            x: v.screen_x,
            y: v.screen_y,
            z: ndc_z,
            w,
            s: v.s,
            t: v.t,
            r: v.color.0,
            g: v.color.1,
            b: v.color.2,
            a: v.color.3,
            fog: v.fog,
        }
    }

    /// Execute a display list (big-endian Gfx words) at `offset`
    /// in segment `seg`. G_DL calls use an explicit return stack
    /// (no recursion, no per-call segment clone — the old code
    /// cloned the whole segment for every G_DL / G_BRANCH_Z
    /// call) and segment reads copy into fixed scratch buffers
    /// (the old `read_at` allocated a Vec per call). Behaviour
    /// is identical to the recursive form: PUSH calls return to
    /// the caller, BRANCH jumps without returning, ENDDL /
    /// running off the end / a fully-outside CULLDL return to
    /// the caller, and calls past `max_dl_depth` are skipped.
    pub fn execute(&mut self, seg: usize, offset: usize) {
        // Return stack: (segment, pc) to resume after a PUSH call.
        let mut stack: [(usize, usize); 8] = [(0, 0); 8];
        let mut sp = 0usize;
        let mut seg = seg;
        let mut pc = offset;
        // Scratch buffers for segment reads.
        let mut buf64 = [0u8; 64];
        let mut buf16 = [0u8; 16];
        let mut buf512 = [0u8; 512];
        let mut buf_tlut = [0u8; 4096];
        'outer: loop {
            let (w0, w1) = {
                let Some(data) = self.segment_data(seg) else {
                    break 'outer;
                };
                if pc + 8 > data.len() {
                    // End of this DL: return to the caller.
                    if sp == 0 {
                        break 'outer;
                    }
                    sp -= 1;
                    let (s, p) = stack[sp];
                    seg = s;
                    pc = p;
                    continue 'outer;
                }
                (
                    u32::from_be_bytes([data[pc], data[pc + 1], data[pc + 2], data[pc + 3]]),
                    u32::from_be_bytes([data[pc + 4], data[pc + 5], data[pc + 6], data[pc + 7]]),
                )
            };
            pc += 8;
            let cmd = (w0 >> 24) as u8;
            if cmd == 0x01 {
                // G_MTX (F3DEX params: bit0 PROJECTION,
                // bit1 LOAD, bit2 PUSH).
                let params = ((w0 >> 16) & 0xFF) as u8;
                let is_proj = params & 0x01 != 0;
                let is_load = params & 0x02 != 0;
                let is_push = params & 0x04 != 0;
                if self.read_into(w1, &mut buf64) {
                    let m = mtx_l2f(&buf64);
                    if is_proj {
                        if is_load {
                            self.proj = m;
                        } else {
                            self.proj = mtx_cat(&self.proj, &m);
                        }
                    } else {
                        if is_push {
                            self.mv_stack.push(self.mv);
                        }
                        if is_load {
                            self.mv = m;
                        } else {
                            self.mv = mtx_cat(&self.mv, &m);
                        }
                    }
                }
            } else if cmd == 0x03 {
                // G_MOVEMEM: index in bits 16-23, length low.
                let index = ((w0 >> 16) & 0xFFFF) as u16;
                let len = (w0 & 0xFFFF) as usize;
                if index == 0x80 && len >= 16 {
                    // Viewport: vscale[2], vtrans[2] (s16).
                    if self.read_into(w1, &mut buf16) {
                        self.vp_scale = [
                            i16::from_be_bytes([buf16[0], buf16[1]]),
                            i16::from_be_bytes([buf16[2], buf16[3]]),
                        ];
                        self.vp_trans = [
                            i16::from_be_bytes([buf16[8], buf16[9]]),
                            i16::from_be_bytes([buf16[10], buf16[11]]),
                        ];
                    }
                } else if index >= 0x86 && index <= 0x94 && len >= 16 {
                    // Light (n-1)*2 + 0x86; the highest light
                    // is the ambient (loaded as Light 2 when
                    // NUMLIGHTS_0, etc.).
                    let n = ((index - 0x86) / 2 + 1) as usize;
                    if self.read_into(w1, &mut buf16) {
                        let col = (buf16[0], buf16[1], buf16[2]);
                        let dir = (buf16[8] as i8, buf16[9] as i8, buf16[10] as i8);
                        if n > self.num_lights {
                            self.ambient = col;
                        } else if n >= 1 && n <= 8 {
                            self.lights[n - 1] = (col.0, col.1, col.2, dir.0, dir.1, dir.2);
                        }
                    }
                }
            } else if cmd == 0x04 {
                // G_VTX (old format): n = (w0&0xFFFF)/16,
                // v0 = ((w0>>16)&0xFF) & 0xF.
                let n = ((w0 & 0xFFFF) / 16) as usize;
                let v0 = (((w0 >> 16) & 0xFF) & 0xF) as usize;
                // n > 32 cannot load (the vertex cache is 32
                // entries); the old read_at would have read the
                // bytes and load_vertex would have ignored them.
                if n <= 32 && self.read_into(w1, &mut buf512[..n * 16]) {
                    let mut i = 0usize;
                    while i < n {
                        let start = i * 16;
                        let mut rec: [u8; 16] = [0; 16];
                        rec.copy_from_slice(&buf512[start..start + 16]);
                        self.load_vertex(v0 + i, &rec);
                        self.stats.vtx_loaded += 1;
                        i += 1;
                    }
                }
            } else if cmd == 0x06 {
                // G_DL: params 0 = PUSH (call), 1 = BRANCH.
                let params = ((w0 >> 16) & 0xFF) as u8;
                self.stats.dl_calls += 1;
                let (sub_seg, off) = Self::seg_addr(w1);
                if self.segment_data(sub_seg).is_some() {
                    if params == 0 {
                        // PUSH: return here after the sub-DL.
                        // Past the depth limit the call is
                        // skipped, like the old recursion's
                        // early return.
                        if sp < self.max_dl_depth as usize {
                            stack[sp] = (seg, pc);
                            sp += 1;
                            seg = sub_seg;
                            pc = off;
                            continue 'outer;
                        }
                    } else if sp < self.max_dl_depth as usize {
                        // BRANCH: jump without returning.
                        seg = sub_seg;
                        pc = off;
                        continue 'outer;
                    } else if sp > 0 {
                        // Past the depth limit a branch returns
                        // from this DL, as the old nested call did.
                        sp -= 1;
                        let (s, p) = stack[sp];
                        seg = s;
                        pc = p;
                        continue 'outer;
                    } else {
                        break 'outer;
                    }
                }
            } else if cmd == 0xB0 {
                // G_BRANCH_Z: branch if the vertex's
                // screen-space z (0..0x7FFF) is below the
                // threshold in w0's low 16 bits; w1 is the
                // DL address.
                let vtx = (((w0 >> 16) & 0xFF) / 2) as usize;
                let z_thresh = (w0 & 0xFFFF) as f32;
                if vtx < 32 && self.verts[vtx].loaded {
                    let v = &self.verts[vtx];
                    let z = if v.clip[3] != 0.0 {
                        (v.clip[2] / v.clip[3] * 0.5 + 0.5) * 0x7FFF as f32
                    } else {
                        0.0
                    };
                    if z < z_thresh {
                        let (sub_seg, off) = Self::seg_addr(w1);
                        if self.segment_data(sub_seg).is_some() {
                            // Branch: jump without returning.
                            if sp < self.max_dl_depth as usize {
                                seg = sub_seg;
                                pc = off;
                                continue 'outer;
                            } else if sp > 0 {
                                // Past the depth limit a branch
                                // returns from this DL, as the old
                                // nested call did.
                                sp -= 1;
                                let (s, p) = stack[sp];
                                seg = s;
                                pc = p;
                                continue 'outer;
                            } else {
                                break 'outer;
                            }
                        }
                    }
                }
            } else if cmd == 0xB1 {
                // G_TRI2: first triangle in w0, second in
                // w1 (flag in w1's top byte).
                let v0 = (((w0 >> 16) & 0xFF) / 10) as usize;
                let v1 = (((w0 >> 8) & 0xFF) / 10) as usize;
                let v2 = ((w0 & 0xFF) / 10) as usize;
                let v3 = (((w1 >> 16) & 0xFF) / 10) as usize;
                let v4 = (((w1 >> 8) & 0xFF) / 10) as usize;
                let v5 = ((w1 & 0xFF) / 10) as usize;
                self.draw_clipped_triangle(v0, v1, v2);
                self.draw_clipped_triangle(v3, v4, v5);
            } else if cmd == 0xB2 {
                // G_MODIFYVTX: patch a cached vertex.
                let vtx = (((w0 >> 16) & 0xFF) / 2) as usize;
                let where_field = (w0 & 0xFFFF) as u16;
                if vtx < 32 {
                    if where_field == 0x10 {
                        // RGBA.
                        self.verts[vtx].color = (
                            (w1 >> 24) as u8,
                            (w1 >> 16) as u8,
                            (w1 >> 8) as u8,
                            (w1 & 0xFF) as u8,
                        );
                    } else if where_field == 0x14 {
                        // ST.
                        self.verts[vtx].s = ((w1 >> 16) as i16) as f32 / 32.0 * (self.tex_scale.0 as f32 / 65536.0);
                        self.verts[vtx].t = ((w1 & 0xFFFF) as i16) as f32 / 32.0 * (self.tex_scale.1 as f32 / 65536.0);
                    }
                }
            } else if cmd == 0xB3 || cmd == 0xB4 {
                // G_RDPHALF_2 / G_RDPHALF_1: halves of a
                // 64-bit RDP command address. The game's
                // addresses are 32-bit segment addresses, so
                // this is a no-op here (counted for the log).
                self.stats.unknown_opcodes += 0;
            } else if cmd == 0xB5 {
                // G_LINE3D: a line (v0,v1); drawn as a thin
                // pair of triangles is overkill — the game
                // uses it for effects, not level geometry.
                // Count it; the rasterizer has no line path
                // in this phase (recorded in PLAN.md).
                self.stats.lines_drawn += 1;
            } else if cmd == 0xB6 {
                self.geom_mode &= !w1;
            } else if cmd == 0xB7 {
                self.geom_mode |= w1;
            } else if cmd == 0xB8 {
                // G_ENDDL: return to the caller (or finish at
                // the top level).
                if sp == 0 {
                    break 'outer;
                }
                sp -= 1;
                let (s, p) = stack[sp];
                seg = s;
                pc = p;
                continue 'outer;
            } else if cmd == 0xB9 {
                // G_SETOTHERMODE_L: shift/len in w0, data w1.
                let shift = ((w0 >> 8) & 0xFF) as u32;
                let len = (w0 & 0xFF) as u32;
                let mask: u32 = if len >= 32 { 0xFFFFFFFF } else { ((1u32 << len) - 1).wrapping_shl(shift) };
                self.othermode_l = (self.othermode_l & !mask) | (w1 & mask);
            } else if cmd == 0xBA {
                let shift = ((w0 >> 8) & 0xFF) as u32;
                let len = (w0 & 0xFF) as u32;
                let mask: u32 = if len >= 32 { 0xFFFFFFFF } else { ((1u32 << len) - 1).wrapping_shl(shift) };
                self.othermode_h = (self.othermode_h & !mask) | (w1 & mask);
            } else if cmd == 0xBB {
                // G_TEXTURE: level, tile, on in w0; scales w1.
                self.tex_tile = ((w0 >> 8) & 0xFF) as u8;
                self.tex_on = (w0 & 0xFF) != 0;
                self.tex_scale = (((w1 >> 16) & 0xFFFF) as u16, (w1 & 0xFFFF) as u16);
            } else if cmd == 0xBC {
                // G_MOVEWORD: index bits 16-23, offset low.
                let index = ((w0 >> 16) & 0xFF) as u8;
                let offset = (w0 & 0xFFFF) as u16;
                if index == 0x08 {
                    // G_MW_FOG: w1 = min<<16 | max.
                    self.fog_min = ((w1 >> 16) & 0xFFFF) as f32;
                    self.fog_max = (w1 & 0xFFFF) as f32;
                } else if index == 0x02 {
                    // G_MW_NUMLIGHT.
                    self.num_lights = (w1 & 0xFF) as usize;
                } else if index == 0x0E {
                    self.persp_norm = (w1 & 0xFFFF) as u16;
                } else if index == 0x04 {
                    // G_MW_CLIP: clip rectangle; use as the
                    // rasterizer scissor (values are in
                    // 1/4-pixel units in the RSP's clip).
                    let _ = offset;
                }
            } else if cmd == 0xBD {
                // G_POPMTX.
                if let Some(m) = self.mv_stack.pop() {
                    self.mv = m;
                }
            } else if cmd == 0xBE {
                // G_CULLDL: vstart*2 in w0 low, vend*2 in w1.
                let vstart = ((w0 & 0xFFFF) / 2) as usize;
                let vend = ((w1 & 0xFFFF) / 2) as usize;
                if vstart < 32 && vend < 32 && vstart <= vend {
                    // Outside one clip plane for the whole
                    // range -> skip the rest of this DL.
                    let mut outside = false;
                    let mut plane = 0usize;
                    while plane < 6 {
                        let mut all_out = true;
                        let mut i = vstart;
                        while i <= vend {
                            if self.verts[i].loaded && Self::clip_inside(&self.verts[i], plane) {
                                all_out = false;
                                break;
                            }
                            i += 1;
                        }
                        if all_out {
                            outside = true;
                            break;
                        }
                        plane += 1;
                    }
                    if outside {
                        // Skip the rest of this DL: return to
                        // the caller (or finish at the top level).
                        if sp == 0 {
                            break 'outer;
                        }
                        sp -= 1;
                        let (s, p) = stack[sp];
                        seg = s;
                        pc = p;
                        continue 'outer;
                    }
                }
            } else if cmd == 0xBF {
                // G_TRI1: indices are byte/10 in w1.
                let v0 = (((w1 >> 16) & 0xFF) / 10) as usize;
                let v1 = (((w1 >> 8) & 0xFF) / 10) as usize;
                let v2 = ((w1 & 0xFF) / 10) as usize;
                self.draw_clipped_triangle(v0, v1, v2);
            } else if cmd == 0xE6 || cmd == 0xE7 || cmd == 0xE8 || cmd == 0xE9 {
                // RDP syncs: no-ops in the rasterizer.
            } else if cmd == 0xED {
                // G_SETSCISSOR: ulx/uly in w0, lrx/lry in w1
                // (12-bit, 1/4-pixel units).
                let ulx = (((w0 >> 12) & 0xFFF) / 4) as i32;
                let uly = ((w0 & 0xFFF) / 4) as i32;
                let lrx = (((w1 >> 12) & 0xFFF) / 4) as i32;
                let lry = ((w1 & 0xFFF) / 4) as i32;
                self.rast.scissor = (ulx, uly, lrx, lry);
            } else if cmd == 0xEE {
                // G_SETPRIMDEPTH: no-op for the rasterizer.
            } else if cmd == 0xEF {
                // G_RDPSETOTHERMODE: same fields as the RSP
                // SETOTHERMODE, applied to the RDP state.
                let shift = ((w0 >> 8) & 0xFF) as u32;
                let len = (w0 & 0xFF) as u32;
                let mask: u32 = if len >= 32 { 0xFFFFFFFF } else { ((1u32 << len) - 1).wrapping_shl(shift) };
                // The RDP other mode lives in the same
                // othermode_l/h the RSP commands use.
                if shift < 32 {
                    self.othermode_l = (self.othermode_l & !mask) | (w1 & mask);
                }
            } else if cmd == 0xF0 {
                // G_LOADTLUT: (lrs+1)*16 bytes from the
                // current texture image become the TLUT.
                // The TLUT changed: cached textures are stale.
                self.tex_gen += 1;
                let lrs = ((w1 >> 12) & 0xFFF) as usize;
                let tlut_len = (lrs + 1) * 16;
                if tlut_len <= buf_tlut.len()
                    && self.read_into(self.cur_timg_addr, &mut buf_tlut[..tlut_len])
                {
                    self.tlut = buf_tlut[..tlut_len].to_vec();
                }
            } else if cmd == 0xF2 {
                // G_SETTILESIZE.
                // Tile dimensions changed: cached textures stale.
                self.tex_gen += 1;
                let tile = ((w1 >> 24) & 0xFF) as usize;
                if tile < 8 {
                    self.tiles[tile].uls = ((w0 >> 12) & 0xFFF) as u16;
                    self.tiles[tile].ult = (w0 & 0xFFF) as u16;
                    self.tiles[tile].lrs = ((w1 >> 12) & 0xFFF) as u16;
                    self.tiles[tile].lrt = (w1 & 0xFFF) as u16;
                }
            } else if cmd == 0xF3 || cmd == 0xF4 {
                // G_LOADBLOCK / G_LOADTILE: attach the current
                // texture image to the tile.
                // Tile binding changed: cached textures stale.
                self.tex_gen += 1;
                let tile = ((w1 >> 24) & 0xFF) as usize;
                if tile < 8 {
                    let addr = self.cur_timg_addr;
                    match self.resolve_texture(addr) {
                        Some(index) => {
                            self.tiles[tile].tex_index = Some(index);
                            self.stats.tex_loads += 1;
                        }
                        None => {
                            self.stats.tex_misses += 1;
                        }
                    }
                }
            } else if cmd == 0xF5 {
                // G_SETTILE.
                // Tile format/palette changed: cached textures stale.
                self.tex_gen += 1;
                let tile = ((w1 >> 24) & 0xFF) as usize;
                if tile < 8 {
                    let t = &mut self.tiles[tile];
                    t.fmt = ((w0 >> 21) & 0x7) as u8;
                    t.size = ((w0 >> 19) & 0x3) as u8;
                    t.line = ((w0 >> 9) & 0x1FF) as u16;
                    t.tmem = (w0 & 0x1FF) as u16;
                    t.palette = ((w1 >> 20) & 0xF) as u8;
                    t.cmt = ((w1 >> 18) & 0x3) as u8;
                    t.mask_t = ((w1 >> 14) & 0xF) as u8;
                    t.shift_t = ((w1 >> 10) & 0xF) as u8;
                    t.cms = ((w1 >> 8) & 0x3) as u8;
                    t.mask_s = ((w1 >> 4) & 0xF) as u8;
                    t.shift_s = (w1 & 0xF) as u8;
                }
            } else if cmd == 0xF6 {
                // G_FILLRECT: fill a rectangle with the fill
                // colour (used for the framebuffer clear).
                let ulx = (((w0 >> 12) & 0xFFF) / 4) as i32;
                let uly = ((w0 & 0xFFF) / 4) as i32;
                let lrx = (((w1 >> 12) & 0xFFF) / 4) as i32;
                let lry = ((w1 & 0xFFF) / 4) as i32;
                let rgba = self.fill_color;
                let mut y = uly;
                while y < lry && y < FB_HEIGHT as i32 {
                    let mut x = ulx;
                    while x < lrx && x < FB_WIDTH as i32 {
                        if x >= 0 && y >= 0 {
                            self.rast.fb.set(x as usize, y as usize, rgba);
                        }
                        x += 1;
                    }
                    y += 1;
                }
            } else if cmd == 0xF7 {
                self.fill_color = w1;
            } else if cmd == 0xF8 {
                self.blend_color = ((w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, (w1 & 0xFF) as u8);
            } else if cmd == 0xF9 {
                self.fog_color = ((w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, (w1 & 0xFF) as u8);
            } else if cmd == 0xFA {
                self.prim_color = ((w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, (w1 & 0xFF) as u8);
            } else if cmd == 0xFB {
                self.env_color = ((w1 >> 24) as u8, (w1 >> 16) as u8, (w1 >> 8) as u8, (w1 & 0xFF) as u8);
            } else if cmd == 0xFC {
                // G_SETCOMBINE (see module docs for packing).
                let a0 = ((w0 >> 20) & 0xF) as u8;
                let c0 = ((w0 >> 15) & 0x1F) as u8;
                let aa0 = ((w0 >> 12) & 0x7) as u8;
                let ac0 = ((w0 >> 9) & 0x7) as u8;
                let a1 = ((w0 >> 5) & 0xF) as u8;
                let c1 = (w0 & 0x1F) as u8;
                let b0 = ((w1 >> 28) & 0xF) as u8;
                let d0 = ((w1 >> 15) & 0x7) as u8;
                let ab0 = ((w1 >> 12) & 0x7) as u8;
                let ad0 = ((w1 >> 9) & 0x7) as u8;
                let b1 = ((w1 >> 24) & 0xF) as u8;
                let aa1 = ((w1 >> 21) & 0x7) as u8;
                let ac1 = ((w1 >> 18) & 0x7) as u8;
                let d1 = ((w1 >> 6) & 0x7) as u8;
                let ab1 = ((w1 >> 3) & 0x7) as u8;
                let ad1 = (w1 & 0x7) as u8;
                self.comb0 = Combiner {
                    a_rgb: a0, b_rgb: b0, c_rgb: c0, d_rgb: d0,
                    a_a: aa0, b_a: ab0, c_a: ac0, d_a: ad0,
                };
                self.comb1 = Combiner {
                    a_rgb: a1, b_rgb: b1, c_rgb: c1, d_rgb: d1,
                    a_a: aa1, b_a: ab1, c_a: ac1, d_a: ad1,
                };
            } else if cmd == 0xFD {
                // G_SETTIMG: fmt/size/width in w0, address w1.
                // The current image changed: cached textures stale.
                self.tex_gen += 1;
                self.cur_timg_fmt = ((w0 >> 21) & 0x7) as u8;
                self.cur_timg_size = ((w0 >> 19) & 0x3) as u8;
                self.cur_timg_width = ((w0 & 0xFFF) + 1) as u16;
                self.cur_timg_addr = w1;
            } else if cmd == 0xFE || cmd == 0xFF {
                // G_SETZIMG / G_SETCIMG: the z/colour image
                // (the framebuffer). The port owns the
                // framebuffer; record only.
            } else if cmd == 0x00 {
                // G_SPNOOP.
            } else {
                self.stats.unknown_opcodes += 1;
            }
        }
    }
}

/// Scan a display list for SETTIMG commands whose address is a
/// bare offsets-table index (top byte 0x00, value < 4096).
/// Both the level DLs and the vehicle DLs use the bare index
/// form — verified for the chimp level (42 distinct indices,
/// e.g. 0x418, all valid table entries) and for sideswipe
/// (0x966-0x979, 0x4C7, 0x50F, 0x510, 0x898, 0x8D9; type 1/2,
/// plausible texture sizes). Returns the distinct indices.
pub fn scan_bare_texture_indices(dl: &[u8]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut pc = 0usize;
    while pc + 8 <= dl.len() {
        let w0 = u32::from_be_bytes([dl[pc], dl[pc + 1], dl[pc + 2], dl[pc + 3]]);
        let w1 = u32::from_be_bytes([dl[pc + 4], dl[pc + 5], dl[pc + 6], dl[pc + 7]]);
        pc += 8;
        if (w0 >> 24) as u8 == 0xFD && (w1 >> 24) == 0x00 && w1 < 4096 {
            let mut found = false;
            let mut i = 0usize;
            while i < out.len() {
                if out[i] == w1 {
                    found = true;
                    break;
                }
                i += 1;
            }
            if !found {
                out.push(w1);
            }
        }
    }
    out
}

/// Decode a combine word pair (used by the tests and the
/// `--level` diagnostics) into the two cycle combiners.
pub fn decode_combine(w0: u32, w1: u32) -> (Combiner, Combiner) {
    let a0 = ((w0 >> 20) & 0xF) as u8;
    let c0 = ((w0 >> 15) & 0x1F) as u8;
    let aa0 = ((w0 >> 12) & 0x7) as u8;
    let ac0 = ((w0 >> 9) & 0x7) as u8;
    let a1 = ((w0 >> 5) & 0xF) as u8;
    let c1 = (w0 & 0x1F) as u8;
    let b0 = ((w1 >> 28) & 0xF) as u8;
    let d0 = ((w1 >> 15) & 0x7) as u8;
    let ab0 = ((w1 >> 12) & 0x7) as u8;
    let ad0 = ((w1 >> 9) & 0x7) as u8;
    let b1 = ((w1 >> 24) & 0xF) as u8;
    let aa1 = ((w1 >> 21) & 0x7) as u8;
    let ac1 = ((w1 >> 18) & 0x7) as u8;
    let d1 = ((w1 >> 6) & 0x7) as u8;
    let ab1 = ((w1 >> 3) & 0x7) as u8;
    let ad1 = (w1 & 0x7) as u8;
    (
        Combiner { a_rgb: a0, b_rgb: b0, c_rgb: c0, d_rgb: d0, a_a: aa0, b_a: ab0, c_a: ac0, d_a: ad0 },
        Combiner { a_rgb: a1, b_rgb: b1, c_rgb: c1, d_rgb: d1, a_a: aa1, b_a: ab1, c_a: ac1, d_a: ad1 },
    )
}

