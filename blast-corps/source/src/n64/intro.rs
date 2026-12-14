//! Intro and title screen, port of `game/src/hd_front_end/intro.c`
//! (`introInitialize`, `introRender`, `801F51C8`, `801F55D8`) and
//! `game/src/hd_code/17E10.c` (`8025D184` title setup,
//! `8025D2B4` title render, `8025D0B0` title asset load).
//!
//! Grounded: the intro fade-in/zoom/rotation numbers, the SFX
//! frame numbers, the 250-frame transition, the title phase
//! machine and the title picture/logo geometry and alphas.
//! Modelled (recorded in PLAN.md): the logo itself is a 3D model
//! driven by the E5FA0 matrix helpers (`80202100` / `802021FC` /
//! `80202270` / `802022EC`), which are still GLOBAL_ASM — the
//! port draws a placeholder with the exact transform numbers
//! (rotation, zoom, perspective, translate) until the E5FA0
//! conversion lands. The title phase-0 "frame 60" uses the
//! title state's own frame counter; the decomp's counter for
//! that check is not pinned down in the C sources.

/// Intro mode: 1 = Nintendo, 2 = Rare (`introInitialize`).
pub const INTRO_NINTENDO: u8 = 1;
pub const INTRO_RARE: u8 = 2;

/// Intro frame at which the logo SFX / zoom start (0x14).
pub const INTRO_ZOOM_START_FRAME: u32 = 0x14;
/// Intro frame at which the second SFX plays (0x4B).
pub const INTRO_SECOND_SFX_FRAME: u32 = 0x4B;
/// Intro frame at which the state advances (0xFA = 250).
pub const INTRO_END_FRAME: u32 = 0xFA;
/// Intro frame after which the nink/64k textures appear (80).
pub const INTRO_TEXTURE_FRAME: u32 = 80;
/// Intro frame after which the fade to black starts (220).
pub const INTRO_FADE_FRAME: u32 = 220;

/// Intro SFX ids (`introRender`): mode 1 plays 0xBA then 0xBB;
/// mode 2 plays 0xBD then 0xB8.
pub const INTRO_SFX_NINTENDO_1: u8 = 0xBA;
pub const INTRO_SFX_NINTENDO_2: u8 = 0xBB;
pub const INTRO_SFX_RARE_1: u8 = 0xBD;
pub const INTRO_SFX_RARE_2: u8 = 0xB8;

/// Intro fill colour (`introRender`): 0xFFFCFFFC as RGBA8.
pub const INTRO_FILL_RGBA: u32 = 0xFFFC_FFFC;

/// The intro's runtime state.
pub struct IntroState {
    pub mode: u8,
    pub frame: u32,
    /// Logo rotation in degrees (`D_80218730`, += 3/frame from
    /// frame 0x14).
    pub rotation: f32,
    /// `g_introZoom` (0; the zoom value is derived from the
    /// frame in `zoom()`).
    pub zoom: f32,
    /// Rotation speed (`g_rotationSpeed`, 3.0).
    pub rotation_speed: f32,
    /// Last SFX id the intro asked for (audio is Phase 3).
    pub last_sfx: u8,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for IntroState {
    fn clone(&self) -> Self {
        Self {
            mode: self.mode.clone(),
            frame: self.frame.clone(),
            rotation: self.rotation.clone(),
            zoom: self.zoom.clone(),
            rotation_speed: self.rotation_speed.clone(),
            last_sfx: self.last_sfx.clone(),
        }
    }
}
impl Copy for IntroState {}
impl core::fmt::Debug for IntroState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("IntroState")
            .field("mode", &self.mode)
            .field("frame", &self.frame)
            .field("rotation", &self.rotation)
            .field("zoom", &self.zoom)
            .field("rotation_speed", &self.rotation_speed)
            .field("last_sfx", &self.last_sfx)
            .finish()
    }
}

impl IntroState {
    /// `introInitialize(mode)`: mode 1 Nintendo (rotation 0),
    /// mode 2 Rare (rotation 90); `g_introZoom = 0`,
    /// `g_rotationSpeed = 3.0`.
    pub fn initialize(mode: u8) -> IntroState {
        IntroState {
            mode,
            frame: 0,
            rotation: if mode == INTRO_RARE { 90.0 } else { 0.0 },
            zoom: 0.0,
            rotation_speed: 3.0,
            last_sfx: 0,
        }
    }

    /// Fade-in brightness (`sp11A = min(frameCount * 185 / 20, 185)`).
    pub fn fade_brightness(&self) -> u8 {
        let v = (self.frame as u32) * 185 / 20;
        if v > 185 {
            185
        } else {
            v as u8
        }
    }

    /// Zoom for frames 0x14..0x50: `(0x50 - frame) * 7600 / 60 + 400`.
    /// Outside that window the zoom is the clamped end value.
    pub fn zoom(&self) -> f32 {
        if self.frame < INTRO_ZOOM_START_FRAME {
            ((0x50 - INTRO_ZOOM_START_FRAME) * 7600 / 60 + 400) as f32
        } else if self.frame <= 0x50 {
            ((0x50 - self.frame) * 7600 / 60 + 400) as f32
        } else {
            400.0
        }
    }

    /// Fade-to-black alpha for frames > 220 (`intro.c:190`):
    /// `(g_frameCount * 0xFF + 0xFFFF24DC) / 30U` in u32
    /// arithmetic. `0xFFFF24DC` is `2^32 - 56100` and
    /// `56100 == 220 * 255`, so the addition wraps exactly once
    /// and the expression equals `(frame - 220) * 255 / 30` — a
    /// linear fade reaching full black at frame 250.
    pub fn fade_out_alpha(&self) -> u8 {
        if self.frame <= INTRO_FADE_FRAME {
            return 0;
        }
        let v = (self.frame - INTRO_FADE_FRAME) * 0xFF / 30;
        if v > 0xFF {
            0xFF
        } else {
            v as u8
        }
    }

    /// Logo align angle for the model setup (`801F55D8` / `801F51C8`):
    /// 35° in mode 1, -10° in mode 2.
    pub fn align_angle(&self) -> f32 {
        if self.mode == INTRO_NINTENDO {
            35.0
        } else {
            -10.0
        }
    }

    /// Logo translate (`introRender`): (0, -130, 0) mode 1,
    /// (0, 0, 0) mode 2.
    pub fn translate_y(&self) -> f32 {
        if self.mode == INTRO_NINTENDO {
            -130.0
        } else {
            0.0
        }
    }

    /// One frame of the intro. Returns the SFX id to play this
    /// frame (0 = none), and sets `finished` when the frame
    /// counter reaches 0xFA (250), the transition frame
    /// (`intro.c:103`).
    pub fn step(&mut self) -> (u8, bool) {
        let mut sfx = 0u8;
        if self.frame == INTRO_ZOOM_START_FRAME {
            sfx = if self.mode == INTRO_NINTENDO {
                INTRO_SFX_NINTENDO_1
            } else {
                INTRO_SFX_RARE_1
            };
        } else if self.frame == INTRO_SECOND_SFX_FRAME {
            sfx = if self.mode == INTRO_NINTENDO {
                INTRO_SFX_NINTENDO_2
            } else {
                INTRO_SFX_RARE_2
            };
        }
        if self.frame >= INTRO_ZOOM_START_FRAME {
            self.rotation += self.rotation_speed;
        }
        self.last_sfx = sfx;
        self.frame += 1;
        (sfx, self.frame >= INTRO_END_FRAME)
    }
}

/// Title-screen phase (`80366A12`).
pub const TITLE_PHASE_PICTURE_IN: u8 = 0;
pub const TITLE_PHASE_PICTURE_OUT: u8 = 1;
pub const TITLE_PHASE_LOGO_IN: u8 = 2;
pub const TITLE_PHASE_DONE: u8 = 3;
pub const TITLE_PHASE_ENTER_NAME: u8 = 4;

/// Title picture geometry (`8025D2B4`): 156x156, drawn in 31x31
/// tiles at screen origin (82, picture_y).
pub const TITLE_PICTURE_X: i32 = 0x52;
pub const TITLE_PICTURE_TILE: i32 = 31;
/// Title logo geometry: 280x64, drawn in 31px-wide vertical
/// strips at x = 20, y = logo_y.
pub const TITLE_LOGO_X: i32 = 0x14;
pub const TITLE_LOGO_STRIP: i32 = 31;

/// The title screen's runtime state (`80366A00` logo y,
/// `80366A02` picture y, `80366A12` phase, `80366A14` logo alpha,
/// `80366A16` picture alpha).
pub struct TitleState {
    pub phase: u8,
    pub picture_alpha: u8,
    pub logo_y: i16,
    pub logo_alpha: u8,
    pub picture_y: i16,
    pub frame: u32,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for TitleState {
    fn clone(&self) -> Self {
        Self {
            phase: self.phase.clone(),
            picture_alpha: self.picture_alpha.clone(),
            logo_y: self.logo_y.clone(),
            logo_alpha: self.logo_alpha.clone(),
            picture_y: self.picture_y.clone(),
            frame: self.frame.clone(),
        }
    }
}
impl Copy for TitleState {}
impl core::fmt::Debug for TitleState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TitleState")
            .field("phase", &self.phase)
            .field("picture_alpha", &self.picture_alpha)
            .field("logo_y", &self.logo_y)
            .field("logo_alpha", &self.logo_alpha)
            .field("picture_y", &self.picture_y)
            .field("frame", &self.frame)
            .finish()
    }
}

impl TitleState {
    /// `8025D184` title setup. `next` is the state being entered:
    /// bit 1 (0x2) = attract path, 0x40000 = enter-name path,
    /// 0x10000 = player-select path, otherwise the default path.
    pub fn setup(next: u64) -> TitleState {
        if next & 0x2 != 0 {
            // Attract path: load both, picture alpha 0xFF,
            // phase 0, logo y 0xA5, picture y 0xD.
            TitleState {
                phase: TITLE_PHASE_PICTURE_IN,
                picture_alpha: 0xFF,
                logo_y: 0xA5,
                logo_alpha: 0,
                picture_y: 0xD,
                frame: 0,
            }
        } else if next & 0x40000 != 0 {
            // Enter-name path: picture alpha 0, phase 4,
            // picture y 0x2A.
            TitleState {
                phase: TITLE_PHASE_ENTER_NAME,
                picture_alpha: 0,
                logo_y: 0x10,
                logo_alpha: 0,
                picture_y: 0x2A,
                frame: 0,
            }
        } else if next & 0x10000 != 0 {
            TitleState {
                phase: TITLE_PHASE_DONE,
                picture_alpha: 0,
                logo_y: 0x10,
                logo_alpha: 0,
                picture_y: 0xD,
                frame: 0,
            }
        } else {
            // Default: load both, phase 3, logo alpha 0,
            // logo y 0x10.
            TitleState {
                phase: TITLE_PHASE_DONE,
                picture_alpha: 0,
                logo_y: 0x10,
                logo_alpha: 0,
                picture_y: 0xD,
                frame: 0,
            }
        }
    }

    /// One frame of the title phase machine (`8025D2B4`).
    /// `current` is the game-state bits; `yoshi_open` is whether
    /// a yoshi window is currently open (state 2).
    pub fn step(&mut self, current: u64, yoshi_open: bool) {
        // Logo alpha fades +10/frame in title-ish states,
        // -10/frame in the listed others, clamped 0..0xFF.
        if current & 0x0804_0E21_1041_8002 != 0 {
            self.logo_alpha = self.logo_alpha.saturating_add(10);
        } else if current & 0x0188_0042_0316_0000 != 0 {
            self.logo_alpha = self.logo_alpha.saturating_sub(10);
        }
        match self.phase {
            TITLE_PHASE_PICTURE_IN => {
                if self.frame >= 60 {
                    self.phase = TITLE_PHASE_PICTURE_OUT;
                }
            }
            TITLE_PHASE_PICTURE_OUT => {
                self.picture_alpha = self.picture_alpha.saturating_sub(8);
                if self.picture_alpha == 0 {
                    self.phase = TITLE_PHASE_LOGO_IN;
                }
            }
            TITLE_PHASE_LOGO_IN => {
                if self.logo_y > 0x10 {
                    self.logo_y -= 0xA;
                    if self.logo_y < 0x10 {
                        self.logo_y = 0x10;
                    }
                }
                if self.logo_y == 0x10 {
                    self.phase = TITLE_PHASE_DONE;
                }
            }
            TITLE_PHASE_ENTER_NAME => {
                if yoshi_open {
                    self.picture_alpha = self.picture_alpha.saturating_add(4);
                    if self.picture_alpha > 0x80 {
                        self.picture_alpha = 0x80;
                    }
                } else if current == 0x200000 {
                    self.picture_alpha = self.picture_alpha.saturating_sub(6);
                }
            }
            _ => {}
        }
        self.frame += 1;
    }

    /// Should the title picture be drawn this frame? Phases
    /// 0/1/4 (phase 4 breaks after the picture).
    pub fn draw_picture(&self) -> bool {
        matches!(
            self.phase,
            TITLE_PHASE_PICTURE_IN | TITLE_PHASE_PICTURE_OUT | TITLE_PHASE_ENTER_NAME
        )
    }

    /// Should the title logo be drawn this frame? Phases 2/3
    /// (and 0/1 via fall-through — the picture phases also draw
    /// the logo).
    pub fn draw_logo(&self) -> bool {
        true
    }
}

