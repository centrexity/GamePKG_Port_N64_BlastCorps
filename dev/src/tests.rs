use crate::gamepkg::{self, Gamepad, InputEvent};
use crate::inflate::normalize_n64_rom;
use crate::input::{
    InputState, HID_A, HID_BACKQUOTE, HID_D, HID_ENTER, HID_F4, HID_LEFT_ALT, HID_W, HID_Z,
    N64_A, N64_B, N64_CDOWN, N64_CLEFT, N64_CRIGHT, N64_CUP, N64_L, N64_R, N64_START, N64_Z,
};
use crate::n64::{N64Pad, N64};
use crate::overlay::{render_overlay_rgba, OverlayStats, OVERLAY_BYTES};
use crate::sha1::{compute_sha1, BLAST_CORPS_US_V11_SHA1};
use crate::video::{clamp_scale, fit_aspect_rect, render_n64_rgba};
use std::fs;
use std::path::Path;

fn key_ev(down: bool, code: u32) -> InputEvent {
    InputEvent {
        device: 1,
        timestamp_ns: 0,
        kind: if down { 1 } else { 2 },
        code,
        x: 0.0,
        y: 0.0,
        contact: 0,
    }
}

#[test]
fn sha1_standard_vectors() {
    let empty = compute_sha1(b"");
    assert_eq!(
        empty,
        [
            0xDA, 0x39, 0xA3, 0xEE, 0x5E, 0x6B, 0x4B, 0x0D, 0x32, 0x55, 0xBF, 0xEF, 0x95, 0x60,
            0x18, 0x90, 0xAF, 0xD8, 0x07, 0x09,
        ]
    );
    let abc = compute_sha1(b"abc");
    assert_eq!(
        abc,
        [
            0xA9, 0x99, 0x3E, 0x36, 0x47, 0x06, 0x81, 0x6A, 0xBA, 0x3E, 0x25, 0x71, 0x78, 0x50,
            0xC2, 0x6C, 0x9C, 0xD0, 0xD8, 0x9D,
        ]
    );
}

#[test]
fn rom_normalization_z64_v64_n64_synthetic() {
    let mut z64 = vec![0u8; 8 * 1024 * 1024];
    z64[0] = 0x80;
    z64[1] = 0x37;
    z64[2] = 0x12;
    z64[3] = 0x40;
    z64[0x3B] = b'N';
    z64[0x3C] = b'B';
    z64[0x3D] = b'C';
    z64[0x3E] = b'E';
    z64[0x3F] = 1; // Rev 1 (V1.1)

    // .z64 direct
    let out_z = normalize_n64_rom(z64.clone()).expect("z64");
    assert_eq!(&out_z[0..4], &[0x80, 0x37, 0x12, 0x40]);
    assert_eq!(&out_z[0x3B..0x3F], b"NBCE");

    // .v64 byte-swapped pairs
    let mut v64 = z64.clone();
    let mut i = 0usize;
    while i + 2 <= v64.len() {
        v64.swap(i, i + 1);
        i += 2;
    }
    let out_v = normalize_n64_rom(v64).expect("v64");
    assert_eq!(&out_v[0..4], &[0x80, 0x37, 0x12, 0x40]);
    assert_eq!(&out_v[0x3B..0x3F], b"NBCE");

    // .n64 little-endian 32-bit words
    let mut n64 = z64.clone();
    let mut j = 0usize;
    while j + 4 <= n64.len() {
        n64[j..j + 4].reverse();
        j += 4;
    }
    let out_n = normalize_n64_rom(n64).expect("n64");
    assert_eq!(&out_n[0..4], &[0x80, 0x37, 0x12, 0x40]);
    assert_eq!(&out_n[0x3B..0x3F], b"NBCE");

    // Wrong game ID rejected
    let mut wrong = z64;
    wrong[0x3C] = b'S';
    assert!(normalize_n64_rom(wrong).is_none());
}

#[test]
fn hotkeys_keyboard_and_gamepad_mapping() {
    let mut state = InputState::new();
    gamepkg::test_set_gamepad(Gamepad {
        device: 0,
        timestamp_ns: 0,
        buttons: 0,
        left_x: 0,
        left_y: 0,
        right_x: 0,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    });

    // Backtick toggles stats overlay
    gamepkg::test_push_event(key_ev(true, HID_BACKQUOTE));
    let s = state.sample();
    assert!(s.toggle_stats);
    assert!(!s.toggle_fullscreen);
    assert!(!s.quit_now);

    // Alt+Enter toggles fullscreen AND suppresses N64 Start
    gamepkg::test_push_event(key_ev(true, HID_LEFT_ALT));
    gamepkg::test_push_event(key_ev(true, HID_ENTER));
    let s = state.sample();
    assert!(s.toggle_fullscreen);
    assert_eq!(s.pad.buttons & N64_START, 0);

    // Alt+F4 exits cleanly
    gamepkg::test_push_event(key_ev(true, HID_F4));
    let s = state.sample();
    assert!(s.quit_now);

    // Release Alt; plain Enter triggers N64 Start
    gamepkg::test_push_event(key_ev(false, HID_LEFT_ALT));
    gamepkg::test_push_event(key_ev(false, HID_F4));
    gamepkg::test_push_event(key_ev(false, HID_ENTER));
    let _ = state.sample();
    gamepkg::test_push_event(key_ev(true, HID_ENTER));
    gamepkg::test_push_event(key_ev(true, HID_Z));
    gamepkg::test_push_event(key_ev(true, HID_W));
    gamepkg::test_push_event(key_ev(true, HID_D));
    let s = state.sample();
    assert_ne!(s.pad.buttons & N64_START, 0);
    assert_ne!(s.pad.buttons & N64_A, 0);
    assert_eq!(s.pad.stick_x, 80);
    assert_eq!(s.pad.stick_y, 80);

    // Release keyboard, test Gamepad 0 proportional stick + buttons + C-buttons
    gamepkg::test_push_event(key_ev(false, HID_ENTER));
    gamepkg::test_push_event(key_ev(false, HID_Z));
    gamepkg::test_push_event(key_ev(false, HID_W));
    gamepkg::test_push_event(key_ev(false, HID_D));
    gamepkg::test_push_event(key_ev(false, HID_A));
    gamepkg::test_set_gamepad(Gamepad {
        device: 1,
        timestamp_ns: 1,
        buttons: (1 << 4) | (1 << 8) | (1 << 9) | (1 << 12) | (1 << 13),
        left_x: -16384,
        left_y: 32767,
        right_x: 20000,
        right_y: 20000,
        left_trigger: 12000,
        right_trigger: 0,
    });
    let s = state.sample();
    assert_ne!(s.pad.buttons & N64_START, 0);
    assert_ne!(s.pad.buttons & N64_L, 0);
    assert_ne!(s.pad.buttons & N64_R, 0);
    assert_ne!(s.pad.buttons & N64_A, 0);
    assert_ne!(s.pad.buttons & N64_B, 0);
    assert_ne!(s.pad.buttons & N64_Z, 0);
    assert_ne!(s.pad.buttons & N64_CUP, 0);
    assert_ne!(s.pad.buttons & N64_CRIGHT, 0);
    assert_eq!(s.pad.buttons & (N64_CDOWN | N64_CLEFT), 0);
    assert!(s.pad.stick_x <= -38 && s.pad.stick_x >= -42);
    assert_eq!(s.pad.stick_y, 80);

    // Clean up thread-local gamepad
    gamepkg::test_set_gamepad(Gamepad {
        device: 0,
        timestamp_ns: 0,
        buttons: 0,
        left_x: 0,
        left_y: 0,
        right_x: 0,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    });
}

#[test]
fn resizable_window_aspect_scaling() {
    assert_eq!(clamp_scale(0), 1);
    assert_eq!(clamp_scale(2), 2);
    assert_eq!(clamp_scale(4), 4);
    assert_eq!(clamp_scale(9), 4);

    // 1920x1080 window with 4:3 target -> pillarboxed 1440x1080 centered at x=240
    let r = fit_aspect_rect(1920, 1080, false);
    assert!((r[0] - 240.0).abs() < 0.5);
    assert!((r[1] - 0.0).abs() < 0.5);
    assert!((r[2] - 1440.0).abs() < 0.5);
    assert!((r[3] - 1080.0).abs() < 0.5);

    // 1920x1080 window with 16:9 widescreen -> full screen
    let w = fit_aspect_rect(1920, 1080, true);
    assert!((w[0] - 0.0).abs() < 0.5);
    assert!((w[2] - 1920.0).abs() < 0.5);
    assert!((w[3] - 1080.0).abs() < 0.5);

    // Tall portrait window 600x1000 with 4:3 target -> letterboxed 600x450 centered at y=275
    let p = fit_aspect_rect(600, 1000, false);
    assert!((p[0] - 0.0).abs() < 0.5);
    assert!((p[1] - 275.0).abs() < 0.5);
    assert!((p[2] - 600.0).abs() < 0.5);
    assert!((p[3] - 450.0).abs() < 0.5);

    // Zero-size safety
    let z = fit_aspect_rect(0, 0, false);
    assert_eq!(z, [0.0, 0.0, 640.0, 480.0]);
}

#[test]
fn stats_overlay_renders_hud() {
    let mut buf = vec![0u8; OVERLAY_BYTES];
    let stats = OverlayStats {
        fps: 60,
        frame_ms_tenths: 112,
        tris: 850,
        cmds: 96,
        scale: 2,
        internal_w: 640,
        internal_h: 480,
        win_w: 1280,
        win_h: 720,
        audio_hz: 22047,
        frame: 1234,
    };
    render_overlay_rgba(&stats, &mut buf);
    let bright = buf
        .chunks_exact(4)
        .filter(|px| px[0] > 180 || px[1] > 180 || px[2] > 180)
        .count();
    assert!(bright > 200, "overlay should draw crisp readable HUD glyphs");
}

#[test]
fn real_rom_zip_boot_hires_audio_and_saves() {
    let zip_path = Path::new("../.local/rom/blast_corps.zip");
    let z64_path = Path::new("../.local/rom/Blast Corps (U) (V1.1) [!].z64");
    let rom_bytes = if zip_path.exists() {
        fs::read(zip_path).expect("read .zip")
    } else if z64_path.exists() {
        fs::read(z64_path).expect("read .z64")
    } else {
        // CI without supplied ROM skips live ROM boot test gracefully
        return;
    };

    let rom = normalize_n64_rom(rom_bytes).expect("normalize Blast Corps (U) (V1.1)");
    assert_eq!(compute_sha1(&rom), BLAST_CORPS_US_V11_SHA1);

    let mut n64 = N64::new(rom, 2);
    // Verify EEPROM & Controller Pak load/save wiring
    let mut test_ee = [0xFFu8; 512];
    test_ee[0] = 0x5A;
    test_ee[1] = 0xA5;
    n64.load_saves(Some(&test_ee), None);
    assert_eq!(n64.hw.eeprom[0], 0x5A);
    assert_eq!(n64.hw.eeprom[1], 0xA5);

    let mut rgba = Vec::new();
    let mut nonzero_audio = 0u64;
    let mut saw_hires_frame = false;

    for f in 1..=300u64 {
        let mut pad = N64Pad::new();
        if f >= 180 && f <= 188 {
            pad.buttons = N64_START;
        }
        n64.set_pad(pad);
        n64.run_frame();
        assert!(!n64.halted, "VR4300 halted at frame {} (uncompiled_pc=0x{:08X})", f, n64.uncompiled_pc);
        assert_eq!(n64.uncompiled_hits, 0);
        for &s in &n64.hw.ai_pcm_out {
            if s != 0 {
                nonzero_audio += 1;
            }
        }
        if f == 240 || f == 300 {
            let (w, h) = render_n64_rgba(&n64, &mut rgba);
            assert_eq!((w, h), (640, 480));
            let nb = rgba
                .chunks_exact(4)
                .filter(|px| px[0] > 8 || px[1] > 8 || px[2] > 8)
                .count();
            if nb > 20_000 {
                saw_hires_frame = true;
            }
        }
    }

    assert!(saw_hires_frame, "expected rich 2x (640x480) rendered frame");
    assert!(
        nonzero_audio > 80_000,
        "expected authentic aspMain stereo audio output (got {} nonzero samples)",
        nonzero_audio
    );
    assert!(
        n64.hw.ai_sample_rate >= 22000 && n64.hw.ai_sample_rate <= 22100,
        "expected ~22047 Hz Blast Corps AI rate, got {}",
        n64.hw.ai_sample_rate
    );
}
