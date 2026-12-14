//! Yoshi UI engine, port of `game/src/hd_code/yoshi.c`
//! (`8026BCE0` demand/update, `8026BBD0` draw, `8026B118` reset,
//! `8026F82C` / `8026F8A8` selection movement, `yoshiFFS`).
//!
//! The yoshi engine is the menu-window system: a demand value
//! (`g_yoshiDemandV`) names a screen from `YOSHI_SCREENS`; the
//! engine opens the window with a scale animation, lets the player
//! move a selection among the screen's items, and reports the
//! selection back (`8036BB16`) for the menu driver (`801FE990`)
//! to act on. `0x4000` in the demand is `YOSHI_DEMAND_OFF`
//! (hide); `0x8000` is the show flag; the low byte is the screen
//! id (0..108).
//!
//! Grounded: state values 1 idle / 2 open / 4 opening / 8
//! closing; the open/close timing, navigation masks, and
//! confirm/back behaviour below. Modelled (recorded in PLAN.md):
//! the open animation is 13.333 frames normally and 40 when the
//! screen flags have 0x18 set — the decomp's exact step is a
//! per-frame scale rate; the port uses a linear progress over
//! those durations.

use crate::input::{PadState, BUTTON_A, BUTTON_B, BUTTON_DDOWN, BUTTON_DLEFT, BUTTON_DRIGHT, BUTTON_DUP, BUTTON_L, BUTTON_R, BUTTON_START};
use crate::n64::tables::{MenuItem, MENU_ITEMS, YOSHI_SCREENS, YoshiScreen};

/// `YOSHI_DEMAND_OFF`: hide the window (`yoshi.h`).
pub const YOSHI_DEMAND_OFF: u16 = 0x4000;
/// Show flag in a demand value.
pub const YOSHI_DEMAND_SHOW: u16 = 0x8000;
/// No selection / cancel (`8036BB16 == 0xFFFF`).
pub const YOSHI_NO_SELECTION: u16 = 0xFFFF;

/// Yoshi states (`D_hd_code_8036BB1C`).
pub const YOSHI_IDLE: u8 = 1;
pub const YOSHI_OPEN: u8 = 2;
pub const YOSHI_OPENING: u8 = 4;
pub const YOSHI_CLOSING: u8 = 8;

/// Index of the lowest set bit (`yoshi.c:2979`).
/// Returns 64 when no bit is set (the C code's loop runs off the
/// end; the port returns 64 so callers can bounds-check).
pub fn yoshi_ffs(x: u64) -> u32 {
    let mut i = 0u32;
    while i < 64 {
        if x & (1u64 << i) != 0 {
            return i;
        }
        i += 1;
    }
    64
}

/// Previous selectable item (`8026F82C`): the highest-index item
/// below `cur` whose flags match `mask`, searching from `first`;
/// no wrap — returns `cur` when there is none.
pub fn yoshi_prev(first: u16, cur: u16, mask: u16) -> u16 {
    let mut i = cur;
    while i > first {
        i -= 1;
        if MENU_ITEMS[i as usize].flags & mask != 0 {
            return i;
        }
    }
    cur
}

/// Next selectable item (`8026F8A8`): the lowest-index item above
/// `cur` whose flags match `mask`, searching `first..first+count`;
/// no wrap — returns `cur` when there is none.
pub fn yoshi_next(first: u16, count: u16, cur: u16, mask: u16) -> u16 {
    let end = first + count;
    let mut i = cur + 1;
    while i < end {
        if MENU_ITEMS[i as usize].flags & mask != 0 {
            return i;
        }
        i += 1;
    }
    cur
}

/// The yoshi engine's runtime state.
///
/// `demand` is `g_yoshiDemandV`; `state` is `8036BB1C`;
/// `selection` is `8036BB16`; `window` is `8036BB18`;
/// `pending` is `8036BB1A`; `progress` is `8036BB38` (window
/// scale 0..1); `auto_close` counts frames in state 2 for the
/// auto-close timer (`unkC` seconds).
pub struct YoshiState {
    pub demand: u16,
    pub state: u8,
    pub selection: u16,
    pub window: i16,
    pub pending: i16,
    pub progress: f32,
    pub auto_close: u32,
    /// Last sound-effect id the engine asked for (audio is
    /// Phase 3; the id is recorded, not played).
    pub last_sfx: u8,
    /// Previous frame's stick, for the ±0x1F/±0x1E edge detect.
    pub prev_stick_x: i16,
    pub prev_stick_y: i16,
    /// Current screen's selection index (`unk18` of the screen),
    /// updated by navigation and read by the menu driver.
    pub screen_selection: u16,
    /// Runtime `unk1A` of the current screen (yoshi.c:2487):
    /// 1 when A confirms the selection, 0 when A moves the
    /// selection down instead. Set when the window finishes
    /// opening: 1 if the screen flags have 0x10000000, or the
    /// selection is already at the last selectable item; set
    /// to 1 again when a down-move lands on the last item.
    /// (The table's static `unk1a` is always 0; this is the
    /// live value the C writes into the screen struct.)
    pub unk1a: bool,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for YoshiState {
    fn clone(&self) -> Self {
        Self {
            demand: self.demand.clone(),
            state: self.state.clone(),
            selection: self.selection.clone(),
            window: self.window.clone(),
            pending: self.pending.clone(),
            progress: self.progress.clone(),
            auto_close: self.auto_close.clone(),
            last_sfx: self.last_sfx.clone(),
            prev_stick_x: self.prev_stick_x.clone(),
            prev_stick_y: self.prev_stick_y.clone(),
            screen_selection: self.screen_selection.clone(),
            unk1a: self.unk1a.clone(),
        }
    }
}
impl core::fmt::Debug for YoshiState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("YoshiState")
            .field("demand", &self.demand)
            .field("state", &self.state)
            .field("selection", &self.selection)
            .field("window", &self.window)
            .field("pending", &self.pending)
            .field("progress", &self.progress)
            .field("auto_close", &self.auto_close)
            .field("last_sfx", &self.last_sfx)
            .field("prev_stick_x", &self.prev_stick_x)
            .field("prev_stick_y", &self.prev_stick_y)
            .field("screen_selection", &self.screen_selection)
            .field("unk1a", &self.unk1a)
            .finish()
    }
}

impl YoshiState {
    pub fn new() -> YoshiState {
        YoshiState {
            demand: 0,
            state: YOSHI_IDLE,
            selection: 0,
            window: -1,
            pending: -1,
            progress: 0.0,
            auto_close: 0,
            last_sfx: 0,
            prev_stick_x: 0,
            prev_stick_y: 0,
            screen_selection: 0,
            unk1a: false,
        }
    }

    /// Reset (`8026B118`): idle, no selection, no demand, no
    /// window, no pending window.
    pub fn reset(&mut self) {
        self.state = YOSHI_IDLE;
        self.selection = 0;
        self.demand = 0;
        self.pending = -1;
        self.window = -1;
        self.progress = 0.0;
        self.auto_close = 0;
        self.unk1a = false;
    }

    /// Name a window as the current one and initialise its
    /// selection: the first selectable item, unless the screen
    /// flags have 0x400 (then the live selection is kept —
    /// the master switch may have just set it, e.g. the stats
    /// screens' `unkE + unk10 - 3`).
    fn name_window(&mut self, id: i16) {
        self.window = id;
        if let Some(screen) = self.current_screen() {
            if screen.flags & 0x400 == 0 {
                self.screen_selection = YoshiState::first_selectable(screen);
            }
        }
    }

    /// `yoshiShow(yd)`: set the demand value.
    pub fn show(&mut self, demand: u16) {
        self.demand = demand;
    }

    /// The screen id a demand names (low byte), if it is in range.
    pub fn screen_for(demand: u16) -> Option<&'static YoshiScreen> {
        let id = (demand & 0x00FF) as usize;
        if id < YOSHI_SCREENS.len() {
            Some(&YOSHI_SCREENS[id])
        } else {
            None
        }
    }

    /// The first selectable item of a screen: the first item in
    /// [`first_item`, `first_item` + `item_count`) whose flags
    /// have bit 0 set (`8026BCE0` open: `unk18` is set to this
    /// unless the screen flags have 0x400). Falls back to
    /// `first_item` when nothing is selectable.
    pub fn first_selectable(screen: &YoshiScreen) -> u16 {
        let first = screen.first_item as usize;
        let end = first + screen.item_count as usize;
        let mut i = first;
        while i < end && i < MENU_ITEMS.len() {
            if MENU_ITEMS[i].flags & 1 != 0 {
                return i as u16;
            }
            i += 1;
        }
        screen.first_item
    }

    /// Is `cur` the last selectable item of the screen?
    /// (`8026F8A8(first, count, cur, 1) == cur`.)
    pub fn at_last_selectable(screen: &YoshiScreen, cur: u16) -> bool {
        yoshi_next(screen.first_item, screen.item_count, cur, 1) == cur
    }
    pub fn current_screen(&self) -> Option<&'static YoshiScreen> {
        if self.window < 0 {
            None
        } else {
            let id = self.window as usize;
            if id < YOSHI_SCREENS.len() {
                Some(&YOSHI_SCREENS[id])
            } else {
                None
            }
        }
    }

    /// Demand value (`8026B10C` returns `g_yoshiDemandV`).
    pub fn demand_value(&self) -> u16 {
        self.demand
    }

    /// Is a window open or opening? (`8036BB1C == 2` in the
    /// driver means "pak reply received" / window ready.)
    pub fn is_open(&self) -> bool {
        self.state == YOSHI_OPEN
    }

    /// Open-animation duration in frames for a screen: 40 when
    /// the screen flags have 0x18 set, 13.333 otherwise
    /// (modelled as a linear ramp — see the module header).
    pub fn open_duration(screen: &YoshiScreen) -> f32 {
        if screen.flags & 0x18 != 0 {
            40.0
        } else {
            13.333
        }
    }

    /// One frame of the yoshi engine (`8026BCE0` update part).
    /// Handles demand changes, the open/close animation, the
    /// auto-close timer, and navigation/confirm/back input.
    pub fn step(&mut self, pad: &PadState) {
        // Demand handling: a show demand opens the named screen
        // when idle (or when forced by the 0x2000 bit, or when the
        // screen's 0x08000000 flag says so); otherwise it queues.
        if self.demand & YOSHI_DEMAND_SHOW != 0 {
            let id = (self.demand & 0x00FF) as i16;
            let force = self.demand & 0x2000 != 0;
            let screen_flag = match YoshiState::screen_for(self.demand) {
                Some(s) => s.flags & 0x0800_0000 != 0,
                None => false,
            };
            if self.state == YOSHI_IDLE || force || screen_flag {
                self.name_window(id);
                self.state = YOSHI_IDLE;
                self.selection = 0;
                self.progress = 0.0;
                self.auto_close = 0;
            } else {
                self.pending = id;
            }
            self.demand &= !YOSHI_DEMAND_SHOW;
        } else if self.demand & YOSHI_DEMAND_OFF != 0 {
            // Hide demand: close the window.
            if self.state == YOSHI_OPEN || self.state == YOSHI_OPENING {
                self.state = YOSHI_CLOSING;
            }
            self.demand = 0;
        }

        match self.state {
            YOSHI_IDLE => {
                // Start opening when a window is named.
                if self.window >= 0 {
                    self.state = YOSHI_OPENING;
                    self.progress = 0.0;
                } else if self.pending >= 0 {
                    self.name_window(self.pending);
                    self.pending = -1;
                    self.state = YOSHI_OPENING;
                    self.progress = 0.0;
                }
            }
            YOSHI_OPENING => {
                let dur = match self.current_screen() {
                    Some(s) => YoshiState::open_duration(s),
                    None => 13.333,
                };
                self.progress += 1.0 / dur;
                if self.progress >= 1.0 {
                    self.progress = 1.0;
                    self.state = YOSHI_OPEN;
                    self.auto_close = 0;
                    // Open complete: `unk1A` is 1 when the
                    // screen flags have 0x10000000, or the
                    // selection is at the last selectable item.
                    if let Some(screen) = self.current_screen() {
                        self.unk1a = screen.flags & 0x1000_0000 != 0
                            || YoshiState::at_last_selectable(screen, self.screen_selection);
                    }
                }
            }
            YOSHI_OPEN => {
                self.auto_close += 1;
                // Auto-close after unkC seconds in state 2, when
                // the screen flags have 0x400000 set.
                if let Some(screen) = self.current_screen() {
                    if screen.flags & 0x400000 != 0 && screen.unk_c != 0 {
                        let limit = (screen.unk_c as u32) * 60;
                        if self.auto_close >= limit {
                            self.state = YOSHI_CLOSING;
                        }
                    }
                }
                if self.state == YOSHI_OPEN {
                    self.navigate(pad);
                }
            }
            YOSHI_CLOSING => {
                let dur = match self.current_screen() {
                    Some(s) => YoshiState::open_duration(s),
                    None => 13.333,
                };
                self.progress -= 1.0 / dur;
                if self.progress <= 0.0 {
                    self.progress = 0.0;
                    self.state = YOSHI_IDLE;
                    self.window = -1;
                    if self.pending >= 0 {
                        self.window = self.pending;
                        self.pending = -1;
                        self.state = YOSHI_OPENING;
                    }
                }
            }
            _ => {}
        }

        // L/R cycle screens (hd.c:1595-1611): R shows the next
        // screen id, Z/L the previous, while the window is open
        // or opening (state 2 or 4, not 8 or 1).
        if self.state == YOSHI_OPEN || self.state == YOSHI_OPENING {
            if pad.pressed(BUTTON_R) {
                if self.window < 0x6B {
                    self.show(((self.window + 1) as u16) | YOSHI_DEMAND_SHOW);
                    self.last_sfx = 0x1D;
                } else {
                    self.last_sfx = 0xD0;
                }
            }
            if pad.pressed(BUTTON_L) {
                if self.window >= 0x5F {
                    self.show(((self.window - 1) as u16) | YOSHI_DEMAND_SHOW);
                    self.last_sfx = 0x1D;
                } else {
                    self.last_sfx = 0xD0;
                }
            }
        }
        self.prev_stick_x = pad.stick_x;
        self.prev_stick_y = pad.stick_y;
    }

    /// Navigation and confirm/back while open (`8026BCE0`,
    /// state 2, screen flag 0x20).
    ///
    /// Order matters (yoshi.c:2355-2625): the confirm/back
    /// check runs FIRST, on the `unk1A` value as it stood at
    /// the start of the frame; the up/down movement runs
    /// after, and a down-move that lands on the last
    /// selectable item sets `unk1A` — so one A press that
    /// moves down to the last item does NOT confirm on the
    /// same frame; the next A press does. Confirming or
    /// cancelling starts the close animation (state 2 -> 8,
    /// `sp130 = 1`); the window reaches idle when the close
    /// completes, which is what lets the menu driver's
    /// yoshi-wait switch fire.
    fn navigate(&mut self, pad: &PadState) {
        let screen = match self.current_screen() {
            Some(s) => s,
            None => return,
        };
        if screen.flags & 0x20 == 0 {
            return;
        }
        let first = screen.first_item;
        let count = screen.item_count;
        let cur = self.screen_selection;
        let unk1a = self.unk1a;
        // Confirm first, on the frame-start `unk1A`: A
        // confirms the selection, Start too when the screen
        // flags have 0x80000000. The sfx is the selected
        // item's unk16 (yoshi.c:2359-2367). The window
        // starts closing in the same frame.
        let start_confirm = screen.flags & 0x8000_0000 != 0 && pad.pressed(BUTTON_START);
        if unk1a && (pad.pressed(BUTTON_A) || start_confirm) {
            self.selection = self.screen_selection;
            let sfx = MENU_ITEMS[self.screen_selection as usize].unk16;
            if sfx != 0 {
                self.last_sfx = sfx as u8;
            }
            self.state = YOSHI_CLOSING;
            return;
        }
        // B backs out when the screen flags have 0x20000000
        // and `unk1A` is set (yoshi.c:2369-2379); otherwise B
        // plays sfx 0xD0. Cancelling also closes the window.
        if pad.pressed(BUTTON_B) {
            if screen.flags & 0x2000_0000 != 0 && unk1a {
                self.selection = YOSHI_NO_SELECTION;
                self.last_sfx = 0xDE;
                self.state = YOSHI_CLOSING;
            } else {
                self.last_sfx = 0xD0;
            }
            return;
        }
        // Movement (after the confirm check): up/down masks
        // are 0x800/0x400 vertical, 0x200/0x100 horizontal
        // when the screen flags have 0x40 set.
        let up = pad.pressed(BUTTON_DUP);
        let down = pad.pressed(BUTTON_DDOWN);
        let left = pad.pressed(BUTTON_DLEFT);
        let right = pad.pressed(BUTTON_DRIGHT);
        let stick_up = pad.stick_y > 0x1F && self.prev_stick_y <= 0x1F;
        let stick_down = pad.stick_y < -0x1E && self.prev_stick_y >= -0x1E;
        let stick_left = pad.stick_x < -0x1F && self.prev_stick_x >= -0x1F;
        let stick_right = pad.stick_x > 0x1E && self.prev_stick_x <= 0x1E;
        let mut moved_up = up || stick_up;
        let mut moved_down = down || stick_down;
        if screen.flags & 0x40 != 0 {
            moved_up = moved_up || left || stick_left;
            moved_down = moved_down || right || stick_right;
        }
        // Down also fires on A when `unk1A` is clear (yoshi.c:2597:
        // A is part of the down mask while the selection is not
        // at the last item).
        let a_down = pad.pressed(BUTTON_A) && !unk1a;
        if moved_up {
            let next = yoshi_prev(first, cur, 1);
            // The move sfx is the screen's unk16 when the
            // selection changes, 0xD0 when it does not
            // (yoshi.c:2585-2595); silent when unk16 is 0.
            if screen.unk16 != 0 {
                self.last_sfx = if next != cur { screen.unk16 as u8 } else { 0xD0 };
            }
            self.screen_selection = next;
        } else if moved_down || a_down {
            let next = yoshi_next(first, count, cur, 1);
            if screen.unk16 != 0 {
                self.last_sfx = if next != cur { screen.unk16 as u8 } else { 0xD0 };
            }
            self.screen_selection = next;
            // A down-move that lands on the last selectable item
            // sets `unk1A` (yoshi.c:2600-2602).
            if YoshiState::at_last_selectable(screen, next) {
                self.unk1a = true;
            }
        }
    }

    /// The items of the currently shown screen, for rendering.
    pub fn current_items(&self) -> &[MenuItem] {
        match self.current_screen() {
            Some(screen) => {
                let first = screen.first_item as usize;
                let count = screen.item_count as usize;
                let end = first + count;
                if end <= MENU_ITEMS.len() {
                    &MENU_ITEMS[first..end]
                } else {
                    &[]
                }
            }
            None => &[],
        }
    }

    /// The window rectangle at the current open progress:
    /// ortho centred on (cx, cy) with half-size (w/2, h/2),
    /// scaled by `progress`. Returns (x0, y0, x1, y1) in screen
    /// pixels (320x240). The decomp centres the ortho on
    /// (unk4, unk6) with size (unk0/2, unk2/2); the port's
    /// table stores cx/cy already centred, so the rect is
    /// (cx - w/2*progress, cy - h/2*progress) to
    /// (cx + w/2*progress, cy + h/2*progress).
    pub fn window_rect(&self) -> Option<(i32, i32, i32, i32)> {
        let screen = self.current_screen()?;
        let hw = (screen.w as f32 / 2.0) * self.progress;
        let hh = (screen.h as f32 / 2.0) * self.progress;
        let cx = screen.cx as f32;
        let cy = screen.cy as f32;
        Some((
            (cx - hw) as i32,
            (cy - hh) as i32,
            (cx + hw) as i32,
            (cy + hh) as i32,
        ))
    }
}

