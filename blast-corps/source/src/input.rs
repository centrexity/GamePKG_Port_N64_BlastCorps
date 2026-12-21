// Keyboard (USB HID) and Controller (Gamepad 0) input for Blast Corps (N64)
// on GamePKG 0.4.x native services.
//
// Hotkeys:
//   ` (backtick, HID 0x35) -> toggle live stats overlay
//   Alt + Enter            -> toggle fullscreen (N64 Start suppressed while Alt held)
//   Alt + F4               -> clean immediate exit (flushes EEPROM & Controller Pak)
//
// N64 Controller Mapping (Keyboard + Gamepad 0):
//   Analog Stick : Arrow keys / WASD / Gamepad Left Stick
//   A            : Z / Space / Gamepad A (South)
//   B            : X / Left Shift / Gamepad B (East) or X (West)
//   Z            : C / Left Ctrl / F / Gamepad Y (North), LT, or RT
//   Start        : Enter (without Alt) / Gamepad Start
//   L            : Q / [ / Gamepad LB
//   R            : E / ] / Gamepad RB
//   C-Up/Dn/L/R  : I / K / J / L / Gamepad Right Stick
//   D-Pad        : Numpad 8/2/4/6 / Gamepad D-Pad
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;
use crate::n64::N64Pad;

// N64 Joybus button bits (16-bit big-endian word: hi byte then lo byte)
pub const N64_A: u16 = 1 << 15;
pub const N64_B: u16 = 1 << 14;
pub const N64_Z: u16 = 1 << 13;
pub const N64_START: u16 = 1 << 12;
pub const N64_DUP: u16 = 1 << 11;
pub const N64_DDOWN: u16 = 1 << 10;
pub const N64_DLEFT: u16 = 1 << 9;
pub const N64_DRIGHT: u16 = 1 << 8;
pub const N64_L: u16 = 1 << 5;
pub const N64_R: u16 = 1 << 4;
pub const N64_CUP: u16 = 1 << 3;
pub const N64_CDOWN: u16 = 1 << 2;
pub const N64_CLEFT: u16 = 1 << 1;
pub const N64_CRIGHT: u16 = 1 << 0;

// USB HID Keyboard Usage IDs
pub const HID_A: u32 = 0x04;
pub const HID_C: u32 = 0x06;
pub const HID_D: u32 = 0x07;
pub const HID_E: u32 = 0x08;
pub const HID_F: u32 = 0x09;
pub const HID_I: u32 = 0x0C;
pub const HID_J: u32 = 0x0D;
pub const HID_K: u32 = 0x0E;
pub const HID_L: u32 = 0x0F;
pub const HID_Q: u32 = 0x14;
pub const HID_S: u32 = 0x16;
pub const HID_W: u32 = 0x1A;
pub const HID_X: u32 = 0x1B;
pub const HID_Z: u32 = 0x1D;

pub const HID_ENTER: u32 = 0x28;
pub const HID_SPACE: u32 = 0x2C;
pub const HID_LBRACKET: u32 = 0x2F;
pub const HID_RBRACKET: u32 = 0x30;
pub const HID_BACKQUOTE: u32 = 0x35;
pub const HID_F4: u32 = 0x3D;

pub const HID_RIGHT: u32 = 0x4F;
pub const HID_LEFT: u32 = 0x50;
pub const HID_DOWN: u32 = 0x51;
pub const HID_UP: u32 = 0x52;
pub const HID_KP_ENTER: u32 = 0x58;
pub const HID_KP_2: u32 = 0x5A;
pub const HID_KP_4: u32 = 0x5C;
pub const HID_KP_6: u32 = 0x5E;
pub const HID_KP_8: u32 = 0x60;

pub const HID_LEFT_CTRL: u32 = 0xE0;
pub const HID_LEFT_SHIFT: u32 = 0xE1;
pub const HID_LEFT_ALT: u32 = 0xE2;
pub const HID_RIGHT_CTRL: u32 = 0xE4;
pub const HID_RIGHT_SHIFT: u32 = 0xE5;
pub const HID_RIGHT_ALT: u32 = 0xE6;

pub const STICK_DEADZONE: i16 = 7500;
pub const RIGHT_STICK_THRESH: i16 = 12000;
pub const TRIGGER_THRESH: u16 = 8000;

pub struct InputState {
    pub keys: [bool; 512],
    pub left_alt: bool,
    pub right_alt: bool,
}

pub struct InputSample {
    pub pad: N64Pad,
    pub toggle_stats: bool,
    pub toggle_fullscreen: bool,
    pub quit_now: bool,
}

impl InputState {
    pub const fn new() -> InputState {
        InputState {
            keys: [false; 512],
            left_alt: false,
            right_alt: false,
        }
    }

    pub fn alt_held(&self) -> bool {
        self.left_alt || self.right_alt
    }

    pub fn clear_all(&mut self) {
        let mut i = 0usize;
        while i < 512 {
            self.keys[i] = false;
            i += 1;
        }
        self.left_alt = false;
        self.right_alt = false;
    }

    pub fn sample(&mut self) -> InputSample {
        let mut toggle_stats = false;
        let mut toggle_fullscreen = false;
        let mut quit_now = false;

        if let Ok(events) = gamepkg::input_events() {
            let mut i = 0usize;
            while i < events.len() {
                let ev = events[i];
                if ev.kind == 0 {
                    self.clear_all();
                } else if ev.kind == 1 || ev.kind == 2 {
                    let down = ev.kind == 1;
                    if ev.code == HID_LEFT_ALT {
                        self.left_alt = down;
                    } else if ev.code == HID_RIGHT_ALT {
                        self.right_alt = down;
                    }
                    if down {
                        if ev.code == HID_BACKQUOTE {
                            toggle_stats = true;
                        } else if ev.code == HID_F4 && self.alt_held() {
                            quit_now = true;
                        } else if (ev.code == HID_ENTER || ev.code == HID_KP_ENTER)
                            && self.alt_held()
                        {
                            toggle_fullscreen = true;
                        } else if (ev.code as usize) < 512 {
                            self.keys[ev.code as usize] = true;
                        }
                    } else if (ev.code as usize) < 512 {
                        self.keys[ev.code as usize] = false;
                    }
                }
                i += 1;
            }
        }

        let mut pad = self.keyboard_n64_pad();
        if let Ok(gp) = gamepkg::gamepad(0) {
            if gp.device != 0 {
                merge_gamepad(&mut pad, &gp);
            }
        }

        InputSample {
            pad,
            toggle_stats,
            toggle_fullscreen,
            quit_now,
        }
    }

    pub fn keyboard_n64_pad(&self) -> N64Pad {
        let mut buttons = 0u16;
        let mut sx: i32 = 0;
        let mut sy: i32 = 0;

        if self.keys[HID_LEFT as usize] || self.keys[HID_A as usize] {
            sx -= 80;
        }
        if self.keys[HID_RIGHT as usize] || self.keys[HID_D as usize] {
            sx += 80;
        }
        if self.keys[HID_UP as usize] || self.keys[HID_W as usize] {
            sy += 80;
        }
        if self.keys[HID_DOWN as usize] || self.keys[HID_S as usize] {
            sy -= 80;
        }

        if self.keys[HID_KP_8 as usize] { buttons |= N64_DUP; }
        if self.keys[HID_KP_2 as usize] { buttons |= N64_DDOWN; }
        if self.keys[HID_KP_4 as usize] { buttons |= N64_DLEFT; }
        if self.keys[HID_KP_6 as usize] { buttons |= N64_DRIGHT; }

        if self.keys[HID_Z as usize] || self.keys[HID_SPACE as usize] {
            buttons |= N64_A;
        }
        if self.keys[HID_X as usize]
            || self.keys[HID_LEFT_SHIFT as usize]
            || self.keys[HID_RIGHT_SHIFT as usize]
        {
            buttons |= N64_B;
        }
        if self.keys[HID_C as usize]
            || self.keys[HID_F as usize]
            || self.keys[HID_LEFT_CTRL as usize]
            || self.keys[HID_RIGHT_CTRL as usize]
        {
            buttons |= N64_Z;
        }
        if !self.alt_held()
            && (self.keys[HID_ENTER as usize] || self.keys[HID_KP_ENTER as usize])
        {
            buttons |= N64_START;
        }
        if self.keys[HID_Q as usize] || self.keys[HID_LBRACKET as usize] {
            buttons |= N64_L;
        }
        if self.keys[HID_E as usize] || self.keys[HID_RBRACKET as usize] {
            buttons |= N64_R;
        }
        if self.keys[HID_I as usize] { buttons |= N64_CUP; }
        if self.keys[HID_K as usize] { buttons |= N64_CDOWN; }
        if self.keys[HID_J as usize] { buttons |= N64_CLEFT; }
        if self.keys[HID_L as usize] { buttons |= N64_CRIGHT; }

        N64Pad {
            buttons,
            stick_x: sx.max(-80).min(80) as i8,
            stick_y: sy.max(-80).min(80) as i8,
        }
    }
}

fn scale_axis(v: i16) -> i8 {
    if v > -STICK_DEADZONE && v < STICK_DEADZONE {
        return 0;
    }
    let scaled = ((v as i32) * 80) / 32767;
    scaled.max(-80).min(80) as i8
}

pub fn merge_gamepad(pad: &mut N64Pad, gp: &gamepkg::Gamepad) {
    let b = gp.buttons;
    if (b & 1) != 0 { pad.buttons |= N64_DUP; }
    if (b & 2) != 0 { pad.buttons |= N64_DDOWN; }
    if (b & 4) != 0 { pad.buttons |= N64_DLEFT; }
    if (b & 8) != 0 { pad.buttons |= N64_DRIGHT; }
    if (b & (1 << 4)) != 0 { pad.buttons |= N64_START; }
    if (b & (1 << 8)) != 0 { pad.buttons |= N64_L; }
    if (b & (1 << 9)) != 0 { pad.buttons |= N64_R; }
    if (b & (1 << 12)) != 0 { pad.buttons |= N64_A; }
    if (b & (1 << 13)) != 0 || (b & (1 << 14)) != 0 { pad.buttons |= N64_B; }
    if (b & (1 << 15)) != 0
        || gp.left_trigger > TRIGGER_THRESH
        || gp.right_trigger > TRIGGER_THRESH
    {
        pad.buttons |= N64_Z;
    }

    // Right analog stick -> N64 C-Buttons
    if gp.right_y > RIGHT_STICK_THRESH { pad.buttons |= N64_CUP; }
    if gp.right_y < -RIGHT_STICK_THRESH { pad.buttons |= N64_CDOWN; }
    if gp.right_x < -RIGHT_STICK_THRESH { pad.buttons |= N64_CLEFT; }
    if gp.right_x > RIGHT_STICK_THRESH { pad.buttons |= N64_CRIGHT; }

    // Left analog stick -> true proportional N64 analog stick
    let gx = scale_axis(gp.left_x);
    let gy = scale_axis(gp.left_y);
    if gx != 0 {
        pad.stick_x = gx;
    }
    if gy != 0 {
        pad.stick_y = gy;
    }
}
