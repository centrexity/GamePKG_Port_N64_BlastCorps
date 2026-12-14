//! Input mapping: N64 controller -> GamePKG host input.
//!
//! The decomp reads one `OSContPad` per frame
//! (`controller.c`: `osContStartReadData` / `osContGetReadData`)
//! and derives edge-detected `g_*ButtonPressed` globals. The port
//! reads the host `gamepad(0)` instead (buttons `u32`, sticks
//! `i16`, triggers `u16` — see `engines/native-services/client.rs`)
//! and the host keyboard surface, and derives the same edges here.
//!
//! Host button-bit layout (from `docs/DEVELOPING_GAMES.md` face
//! mapping by position; bit positions are the port's own stable
//! contract for the `game_tick` input mask):
//! bit 0 A (east), 1 B (south), 2 X (north), 3 Y (west),
//! bit 4 L, 5 R, 6 Start, 7 Select,
//! bit 8 D-pad up, 9 down, 10 left, 11 right,
//! bit 12 stick up, 13 down, 14 left, 15 right.
//! Bit 31 is the stats-overlay toggle (backtick on the keyboard;
//! there is no host stats-overlay API).

pub const BUTTON_A: u32 = 1 << 0;
pub const BUTTON_B: u32 = 1 << 1;
pub const BUTTON_X: u32 = 1 << 2;
pub const BUTTON_Y: u32 = 1 << 3;
pub const BUTTON_L: u32 = 1 << 4;
pub const BUTTON_R: u32 = 1 << 5;
pub const BUTTON_START: u32 = 1 << 6;
pub const BUTTON_SELECT: u32 = 1 << 7;
pub const BUTTON_DUP: u32 = 1 << 8;
pub const BUTTON_DDOWN: u32 = 1 << 9;
pub const BUTTON_DLEFT: u32 = 1 << 10;
pub const BUTTON_DRIGHT: u32 = 1 << 11;
pub const BUTTON_SUP: u32 = 1 << 12;
pub const BUTTON_SDOWN: u32 = 1 << 13;
pub const BUTTON_SLEFT: u32 = 1 << 14;
pub const BUTTON_SRIGHT: u32 = 1 << 15;
pub const BUTTON_STATS: u32 = 1 << 31;

/// N64 stick deadzone, in host i16 units. The decomp treats small
/// stick deflections as zero; the exact threshold is grounded when
/// `controller.c`'s stick processing is ported (Phase 3).
pub const STICK_DEADZONE: i16 = 8000;

/// One frame of pad state, with edge detection matching the decomp's
/// `g_*ButtonPressed` globals.
pub struct PadState {
    pub held: u32,
    pub pressed: u32,
    pub stick_x: i16,
    pub stick_y: i16,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for PadState {
    fn clone(&self) -> Self {
        Self {
            held: self.held.clone(),
            pressed: self.pressed.clone(),
            stick_x: self.stick_x.clone(),
            stick_y: self.stick_y.clone(),
        }
    }
}
impl Copy for PadState {}
impl core::fmt::Debug for PadState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PadState")
            .field("held", &self.held)
            .field("pressed", &self.pressed)
            .field("stick_x", &self.stick_x)
            .field("stick_y", &self.stick_y)
            .finish()
    }
}
impl PartialEq for PadState {
    fn eq(&self, other: &Self) -> bool {
        self.held == other.held && self.pressed == other.pressed && self.stick_x == other.stick_x && self.stick_y == other.stick_y
    }
}
impl Eq for PadState {}
impl Default for PadState {
    fn default() -> Self {
        Self {
            held: Default::default(),
            pressed: Default::default(),
            stick_x: Default::default(),
            stick_y: Default::default(),
        }
    }
}

impl PadState {
    pub fn new() -> PadState {
        PadState {
            held: 0,
            pressed: 0,
            stick_x: 0,
            stick_y: 0,
        }
    }

    /// Build from a host `game_tick` input mask. The previous mask
    /// is not available in the stateless host call, so `pressed`
    /// mirrors `held` here; the dev launcher / engine keeps a
    /// `PadState` across frames and uses `update` for real edges.
    pub fn from_host_mask(mask: u32) -> PadState {
        PadState {
            held: mask,
            pressed: mask,
            stick_x: 0,
            stick_y: 0,
        }
    }

    /// Advance one frame from a new host gamepad reading. Applies
    /// the stick deadzone and computes pressed edges against the
    /// previous frame.
    pub fn update(&mut self, held: u32, stick_x: i16, stick_y: i16) {
        self.pressed = held & !self.held;
        self.held = held;
        self.stick_x = deadzone(stick_x);
        self.stick_y = deadzone(stick_y);
    }

    pub fn is_held(&self, button: u32) -> bool {
        self.held & button != 0
    }

    pub fn pressed(&self, button: u32) -> bool {
        self.pressed & button != 0
    }
}

pub fn deadzone(value: i16) -> i16 {
    if value > -STICK_DEADZONE && value < STICK_DEADZONE {
        0
    } else {
        value
    }
}

/// Keyboard mapping for the dev launcher / host keyboard surface.
/// Arrows or WASD drive, Enter is Start, Space is A (accelerate /
/// action), Shift is B (brake / reverse), Q/E are L/R, Escape is
/// Select, backtick toggles the stats overlay.
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    L,
    R,
    Start,
    Select,
    Stats,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for Key {
    fn clone(&self) -> Self {
        match self {
            Self::Up => Self::Up,
            Self::Down => Self::Down,
            Self::Left => Self::Left,
            Self::Right => Self::Right,
            Self::A => Self::A,
            Self::B => Self::B,
            Self::L => Self::L,
            Self::R => Self::R,
            Self::Start => Self::Start,
            Self::Select => Self::Select,
            Self::Stats => Self::Stats,
        }
    }
}
impl Copy for Key {}
impl core::fmt::Debug for Key {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Up => f.write_str("Up"),
            Self::Down => f.write_str("Down"),
            Self::Left => f.write_str("Left"),
            Self::Right => f.write_str("Right"),
            Self::A => f.write_str("A"),
            Self::B => f.write_str("B"),
            Self::L => f.write_str("L"),
            Self::R => f.write_str("R"),
            Self::Start => f.write_str("Start"),
            Self::Select => f.write_str("Select"),
            Self::Stats => f.write_str("Stats"),
        }
    }
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Up, Self::Up) => true,
            (Self::Down, Self::Down) => true,
            (Self::Left, Self::Left) => true,
            (Self::Right, Self::Right) => true,
            (Self::A, Self::A) => true,
            (Self::B, Self::B) => true,
            (Self::L, Self::L) => true,
            (Self::R, Self::R) => true,
            (Self::Start, Self::Start) => true,
            (Self::Select, Self::Select) => true,
            (Self::Stats, Self::Stats) => true,
            _ => false,
        }
    }
}
impl Eq for Key {}

pub fn key_button(key: Key) -> u32 {
    if key == Key::Up {
        BUTTON_DUP | BUTTON_SUP
    } else if key == Key::Down {
        BUTTON_DDOWN | BUTTON_SDOWN
    } else if key == Key::Left {
        BUTTON_DLEFT | BUTTON_SLEFT
    } else if key == Key::Right {
        BUTTON_DRIGHT | BUTTON_SRIGHT
    } else if key == Key::A {
        BUTTON_A
    } else if key == Key::B {
        BUTTON_B
    } else if key == Key::L {
        BUTTON_L
    } else if key == Key::R {
        BUTTON_R
    } else if key == Key::Start {
        BUTTON_START
    } else if key == Key::Select {
        BUTTON_SELECT
    } else {
        BUTTON_STATS
    }
}

