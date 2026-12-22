// Local GamePKG 0.4.2 compatibility shim for the offline dev harness & unit tests.
// The real GamePKG build replaces this with its audited host-injected `mod gamepkg`.

#[derive(Clone, Copy, Debug)]
pub struct Grant {
    pub id: u64,
    pub kind: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub focused: bool,
    pub closed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct InputEvent {
    pub device: u64,
    pub timestamp_ns: u64,
    pub kind: u32,
    pub code: u32,
    pub x: f32,
    pub y: f32,
    pub contact: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Gamepad {
    pub device: u64,
    pub timestamp_ns: u64,
    pub buttons: u32,
    pub left_x: i16,
    pub left_y: i16,
    pub right_x: i16,
    pub right_y: i16,
    pub left_trigger: u16,
    pub right_trigger: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct ImageDraw {
    pub image: u64,
    pub rect: [f32; 4],
    pub linear: bool,
    pub shader: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct LaunchSettings {
    pub fullscreen: Option<bool>,
    pub widescreen: Option<bool>,
    pub render_scale: Option<u8>,
    pub antialiasing: Option<u8>,
    pub texture_lod: Option<u8>,
    pub sharpening_percent: Option<u8>,
    pub widescreen_hud: Option<bool>,
    pub menu_hud_scale: Option<u8>,
}

pub fn grants() -> Result<Vec<Grant>, i32> { Ok(Vec::new()) }
pub fn file_size(_handle: u64) -> Result<u64, i32> { Err(-1) }
pub fn file_rom_view(_grant: u64, _start: u64, _len: u64) -> Result<u64, i32> { Err(-1) }
pub fn file_open(_grant: u64, _writable: bool, _name: &str) -> Result<u64, i32> { Err(-1) }
pub fn file_create_new(_grant: u64, _name: &str) -> Result<u64, i32> { Err(-1) }
pub fn file_read(_handle: u64, _off: u64, _out: &mut [u8]) -> Result<usize, i32> { Err(-1) }
pub fn file_write(_handle: u64, _off: u64, _bytes: &[u8]) -> Result<(), i32> { Err(-1) }
pub fn file_close(_handle: u64) -> Result<(), i32> { Ok(()) }
pub fn file_exists(_grant: u64, _name: &str) -> Result<bool, i32> { Ok(false) }
pub fn file_remove(_grant: u64, _name: &str) -> Result<(), i32> { Ok(()) }
pub fn file_replace(_grant: u64, _src: &str, _dst: &str, _overwrite: bool) -> Result<(), i32> { Ok(()) }
pub fn diagnostic_bytes(_level: u32, _code: u32, _bytes: &[u8]) -> Result<u64, i32> { Ok(0) }
pub fn launch_settings() -> Result<LaunchSettings, i32> {
    Ok(LaunchSettings {
        fullscreen: Some(false),
        widescreen: Some(false),
        render_scale: Some(2),
        antialiasing: Some(0),
        texture_lod: Some(0),
        sharpening_percent: Some(0),
        widescreen_hud: Some(false),
        menu_hud_scale: Some(1),
    })
}
pub fn window_state() -> Result<WindowState, i32> {
    Ok(WindowState { width: 640, height: 480, fullscreen: false, focused: true, closed: true })
}
pub fn fullscreen(_enabled: bool) -> Result<(), i32> { Ok(()) }
use std::cell::RefCell;

thread_local! {
    static TEST_EVENTS: RefCell<Vec<InputEvent>> = const { RefCell::new(Vec::new()) };
    static TEST_GAMEPAD: RefCell<Gamepad> = const {
        RefCell::new(Gamepad {
            device: 0,
            timestamp_ns: 0,
            buttons: 0,
            left_x: 0,
            left_y: 0,
            right_x: 0,
            right_y: 0,
            left_trigger: 0,
            right_trigger: 0,
        })
    };
}

pub fn test_push_event(ev: InputEvent) {
    TEST_EVENTS.with(|q| q.borrow_mut().push(ev));
}

pub fn test_set_gamepad(gp: Gamepad) {
    TEST_GAMEPAD.with(|g| *g.borrow_mut() = gp);
}

pub fn input_events() -> Result<Vec<InputEvent>, i32> {
    TEST_EVENTS.with(|q| Ok(std::mem::take(&mut *q.borrow_mut())))
}
pub fn gamepad(_player: u32) -> Result<Gamepad, i32> {
    TEST_GAMEPAD.with(|g| Ok(*g.borrow()))
}
pub fn image_create(_w: u32, _h: u32, _rgba: &[u8]) -> Result<u64, i32> { Ok(1) }
pub fn image_release(_id: u64) -> Result<(), i32> { Ok(()) }
pub fn present(_clear: u32, _draws: &[ImageDraw]) -> Result<(), i32> { Ok(()) }
pub fn monotonic() -> Result<(u64, u64), i32> { Ok((0, 0)) }
pub fn wait_until(_deadline: u64, _gen: u64) -> Result<(u64, u64, u32), i32> { Ok((0, 0, 0)) }
pub fn audio_stream_create_with_rate(_rate: u32, _channels: u32, _frames: u32) -> Result<u64, i32> { Ok(1) }
pub fn audio_stream_control(_id: u64, _action: u32) -> Result<(), i32> { Ok(()) }
pub fn audio_stream_submit(_id: u64, _pcm: &[i16]) -> Result<(), i32> { Ok(()) }
pub fn audio_stream_release(_id: u64) -> Result<(), i32> { Ok(()) }

// SIMD helpers mirroring GamePKG `engines/native-services/client.rs`
#[inline]
pub fn simd_u32x4_add(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    [
        a[0].wrapping_add(b[0]),
        a[1].wrapping_add(b[1]),
        a[2].wrapping_add(b[2]),
        a[3].wrapping_add(b[3]),
    ]
}
#[inline]
pub fn simd_u32x8_add(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [
        a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1]), a[2].wrapping_add(b[2]), a[3].wrapping_add(b[3]),
        a[4].wrapping_add(b[4]), a[5].wrapping_add(b[5]), a[6].wrapping_add(b[6]), a[7].wrapping_add(b[7]),
    ]
}
#[inline]
pub fn simd_u32x8_sub(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [
        a[0].wrapping_sub(b[0]), a[1].wrapping_sub(b[1]), a[2].wrapping_sub(b[2]), a[3].wrapping_sub(b[3]),
        a[4].wrapping_sub(b[4]), a[5].wrapping_sub(b[5]), a[6].wrapping_sub(b[6]), a[7].wrapping_sub(b[7]),
    ]
}
#[inline]
pub fn simd_u32x8_and(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [a[0] & b[0], a[1] & b[1], a[2] & b[2], a[3] & b[3], a[4] & b[4], a[5] & b[5], a[6] & b[6], a[7] & b[7]]
}
#[inline]
pub fn simd_u32x8_or(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [a[0] | b[0], a[1] | b[1], a[2] | b[2], a[3] | b[3], a[4] | b[4], a[5] | b[5], a[6] | b[6], a[7] | b[7]]
}
#[inline]
pub fn simd_u32x8_shl(v: [u32; 8], bits: u32) -> [u32; 8] {
    [v[0] << bits, v[1] << bits, v[2] << bits, v[3] << bits, v[4] << bits, v[5] << bits, v[6] << bits, v[7] << bits]
}
#[inline]
pub fn simd_u32x8_shr(v: [u32; 8], bits: u32) -> [u32; 8] {
    [v[0] >> bits, v[1] >> bits, v[2] >> bits, v[3] >> bits, v[4] >> bits, v[5] >> bits, v[6] >> bits, v[7] >> bits]
}
#[inline]
pub fn simd_f32x4_add(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
#[inline]
pub fn simd_f32x4_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
#[inline]
pub fn simd_f32x4_mul_add(a: [f32; 4], b: [f32; 4], c: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0] + c[0], a[1] * b[1] + c[1], a[2] * b[2] + c[2], a[3] * b[3] + c[3]]
}
#[inline]
pub fn simd_f32x8_mul_add(a: [f32; 8], b: [f32; 8], c: [f32; 8]) -> [f32; 8] {
    [
        a[0] * b[0] + c[0], a[1] * b[1] + c[1], a[2] * b[2] + c[2], a[3] * b[3] + c[3],
        a[4] * b[4] + c[4], a[5] * b[5] + c[5], a[6] * b[6] + c[6], a[7] * b[7] + c[7],
    ]
}
