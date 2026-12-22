// GamePKG 0.4.x `game_main` native services runtime for Blast Corps (USA) (Rev 1).
//
// Features:
// - Player-supplied Blast Corps (U) (V1.1) [.z64/.v64/.n64/.zip] via ROM grant
// - 100% Rust, statically compiled MIPS III (VR4300) execution (zero runtime emulation)
// - Launch options via `launch_settings()` (`--render-scale 1..4`, `--fullscreen`,
//   `--windowed`, `--aspect-ratio 4:3|16:9`, `--antialiasing off|fxaa|smaa`)
// - Independently resizable window scaling smoothly from internal render
// - Backtick (`) live stats overlay persisted in `settings.bin`
// - Alt+Enter fullscreen toggle, Alt+F4 clean immediate exit
// - Keyboard + Controller (Gamepad 0) with authentic N64 analog stick
// - 4 Kbit EEPROM (`eeprom.sav`) & 32 KiB Controller Pak (`cpak.sav`) save persistence
// - Authentic `aspMain` HLE RSP audio streamed via GamePKG audio service

use crate::gamepkg;

const FRAME_NS: u64 = 16_666_667; // 60 Hz NTSC
const NS_PER_SEC: u64 = 1_000_000_000;

fn run_error_screen(msg1: &[u8], msg2: &[u8]) {
    let mut inp_state = crate::input::InputState::new();
    let mut buf = Vec::new();
    buf.resize(320 * 240 * 4, 0u8);
    crate::video::clear_rgba(&mut buf, 320, 240, 0x101218FF);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 32, 86, b"BLAST CORPS (N64)", 250, 190, 50);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 32, 112, msg1, 255, 95, 95);
    crate::overlay::draw_text_in(&mut buf, 320, 240, 32, 132, msg2, 220, 220, 220);

    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    loop {
        if let Ok(ws) = gamepkg::window_state() {
            if ws.closed {
                break;
            }
            let inp = inp_state.sample();
            if inp.toggle_fullscreen {
                crate::native::flip_fullscreen();
            }
            if inp.quit_now {
                break;
            }
            if let Ok(img) = gamepkg::image_create(320, 240, &buf) {
                let rect = crate::video::fit_aspect_rect(ws.width, ws.height, false);
                let draws = [gamepkg::ImageDraw {
                    image: img,
                    rect,
                    linear: false,
                    shader: None,
                }];
                let _ = gamepkg::present(0x080A0EFF, &draws);
                let _ = gamepkg::image_release(img);
            }
        }
        let deadline = now_ns.saturating_add(FRAME_NS);
        match gamepkg::wait_until(deadline, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }
}

pub fn game_main() {
    let grants = crate::native::collect_grants();
    let raw_rom = match crate::native::read_rom_grant(grants.rom) {
        Some(r) => r,
        None => {
            let _ = gamepkg::diagnostic_bytes(
                3,
                1,
                b"Blast Corps: select Blast Corps (U) (V1.1) [!].z64 or .zip via --rom",
            );
            run_error_screen(b"NO ROM SELECTED", b"SELECT BLAST CORPS USA V1.1");
            return;
        }
    };
    let rom = match crate::inflate::normalize_n64_rom(raw_rom) {
        Some(r) => r,
        None => {
            let _ = gamepkg::diagnostic_bytes(
                3,
                2,
                b"Blast Corps: ROM is not Blast Corps (USA) (Rev 1) (.z64/.v64/.n64/.zip)",
            );
            run_error_screen(b"INVALID ROM IMAGE", b"NEED BLAST CORPS USA REV 1");
            return;
        }
    };
    let digest = crate::sha1::compute_sha1(&rom);
    if digest != crate::sha1::BLAST_CORPS_US_V11_SHA1 {
        let _ = gamepkg::diagnostic_bytes(
            2,
            3,
            b"Blast Corps: warning - ROM SHA-1 differs from USA Rev 1 baseline",
        );
    }

    // Read GamePKG launch options (--render-scale 1..4, --fullscreen/--windowed, --aspect-ratio, --antialiasing)
    let mut render_scale: u32 = 2;
    let mut widescreen = false;
    let mut linear_filter = false;
    if let Ok(ls) = gamepkg::launch_settings() {
        if let Some(s) = ls.render_scale {
            render_scale = crate::video::clamp_scale(s as u32);
        }
        if let Some(ws) = ls.widescreen {
            widescreen = ws;
        }
        if let Some(aa) = ls.antialiasing {
            linear_filter = aa != 0;
        }
        if let Some(want_fs) = ls.fullscreen {
            if let Ok(ws) = gamepkg::window_state() {
                if ws.fullscreen != want_fs {
                    let _ = gamepkg::fullscreen(want_fs);
                }
            }
        }
    }

    let mut stats_visible = crate::native::load_settings(grants.save) != 0;
    let mut settings_dirty = false;

    let mut machine = crate::n64::N64::new(rom, render_scale);
    let ee_saved = crate::native::load_save_file(grants.save, "eeprom.sav", 4096);
    let cpak_saved = crate::native::load_save_file(grants.save, "cpak.sav", 65536);
    machine.load_saves(ee_saved.as_deref(), cpak_saved.as_deref());

    let mut rgba_buf: Vec<u8> =
        Vec::with_capacity((320 * render_scale * 240 * render_scale * 4) as usize);
    let mut overlay_buf: Vec<u8> = Vec::new();
    overlay_buf.resize(crate::overlay::OVERLAY_BYTES, 0u8);

    let mut audio_out = crate::native::AudioOut::new();
    let mut inp_state = crate::input::InputState::new();
    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    let mut next_frame_ns = now_ns;
    let mut fps_window_start = now_ns;
    let mut fps_frames = 0u32;
    let mut fps_display = 60u32;

    // Retained Vulkan image handles: skip CPU framebuffer copy & GPU re-upload when displayed VI slot is unchanged!
    let mut cached_frame_img: u64 = 0;
    let mut cached_vi_origin: u32 = u32::MAX;
    let mut cached_vi_status: u32 = u32::MAX;
    let mut cached_slot_seq: u64 = u64::MAX;
    let mut cached_int_w: u32 = 320 * render_scale;
    let mut cached_int_h: u32 = 240 * render_scale;
    let mut cached_ov_img: u64 = 0;
    let mut ov_refresh_counter: u32 = 0;

    loop {
        let ws = match gamepkg::window_state() {
            Ok(v) => v,
            Err(_) => break,
        };
        if ws.closed {
            break;
        }

        let inp = inp_state.sample();
        if inp.toggle_stats {
            stats_visible = !stats_visible;
            settings_dirty = true;
            ov_refresh_counter = 0;
            if !stats_visible && cached_ov_img != 0 {
                let _ = gamepkg::image_release(cached_ov_img);
                cached_ov_img = 0;
            }
        }
        if inp.toggle_fullscreen {
            crate::native::flip_fullscreen();
        }
        if inp.quit_now {
            break;
        }

        let work_start_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => now_ns,
        };

        machine.set_pad(inp.pad);
        machine.run_frame();
        if machine.halted {
            break;
        }

        // Submit authentic stereo N64 AI PCM
        if machine.hw.ai_pcm_out.len() >= 2 {
            audio_out.submit_stereo(machine.hw.ai_sample_rate, &machine.hw.ai_pcm_out);
        }

        // Only re-extract & upload the Vulkan frame texture when the displayed VI slot actually updated
        // (or when falling back to direct RDRAM VI output without a matching RDP slot).
        let active_slot_seq = match machine.rdp.find_slot_for_vi(machine.hw.vi_origin) {
            Some(s) => s.dirty_frame,
            None => 0,
        };
        let need_upload = cached_frame_img == 0
            || active_slot_seq == 0
            || active_slot_seq != cached_slot_seq
            || machine.hw.vi_origin != cached_vi_origin
            || machine.hw.vi_status != cached_vi_status;

        if need_upload {
            let (int_w, int_h) = crate::video::render_n64_rgba(&machine, &mut rgba_buf);
            if let Ok(new_img) = gamepkg::image_create(int_w, int_h, &rgba_buf) {
                if cached_frame_img != 0 {
                    let _ = gamepkg::image_release(cached_frame_img);
                }
                cached_frame_img = new_img;
                cached_vi_origin = machine.hw.vi_origin;
                cached_vi_status = machine.hw.vi_status;
                cached_slot_seq = active_slot_seq;
                cached_int_w = int_w;
                cached_int_h = int_h;
            }
        }

        let work_end_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => work_start_ns,
        };
        let work_ns = work_end_ns.saturating_sub(work_start_ns);
        let frame_ms_tenths = (work_ns / 100_000) as u32;

        fps_frames += 1;
        let fps_elapsed = work_end_ns.saturating_sub(fps_window_start);
        if fps_elapsed >= NS_PER_SEC {
            fps_display = ((fps_frames as u64) * NS_PER_SEC / fps_elapsed) as u32;
            fps_frames = 0;
            fps_window_start = work_end_ns;
        }

        if cached_frame_img != 0 {
            let dest_rect = crate::video::fit_aspect_rect(ws.width, ws.height, widescreen);
            let game_draw = gamepkg::ImageDraw {
                image: cached_frame_img,
                rect: dest_rect,
                linear: linear_filter,
                shader: None,
            };

            if stats_visible {
                if cached_ov_img == 0 || ov_refresh_counter == 0 {
                    let stats = crate::overlay::OverlayStats {
                        fps: fps_display,
                        frame_ms_tenths,
                        tris: machine.rdp.tris_last_frame,
                        cmds: machine.rdp.cmds_last_frame,
                        scale: render_scale,
                        internal_w: cached_int_w,
                        internal_h: cached_int_h,
                        win_w: ws.width,
                        win_h: ws.height,
                        audio_hz: machine.hw.ai_sample_rate,
                        frame: machine.total_frames,
                    };
                    crate::overlay::render_overlay_rgba(&stats, &mut overlay_buf);
                    if let Ok(ov_img) = gamepkg::image_create(
                        crate::overlay::OVERLAY_W as u32,
                        crate::overlay::OVERLAY_H as u32,
                        &overlay_buf,
                    ) {
                        if cached_ov_img != 0 {
                            let _ = gamepkg::image_release(cached_ov_img);
                        }
                        cached_ov_img = ov_img;
                    }
                    ov_refresh_counter = 6;
                } else {
                    ov_refresh_counter -= 1;
                }
                if cached_ov_img != 0 {
                    let draws = [
                        game_draw,
                        gamepkg::ImageDraw {
                            image: cached_ov_img,
                            rect: [
                                8.0,
                                8.0,
                                crate::overlay::OVERLAY_W as f32,
                                crate::overlay::OVERLAY_H as f32,
                            ],
                            linear: false,
                            shader: None,
                        },
                    ];
                    let _ = gamepkg::present(0x000000FF, &draws);
                } else {
                    let draws = [game_draw];
                    let _ = gamepkg::present(0x000000FF, &draws);
                }
            } else {
                let draws = [game_draw];
                let _ = gamepkg::present(0x000000FF, &draws);
            }
        }

        // Persist dirty settings / EEPROM / Controller Pak cleanly
        if settings_dirty {
            let flag = if stats_visible { 1u8 } else { 0u8 };
            let _ = crate::native::save_settings(grants.save, flag);
            settings_dirty = false;
        }
        if machine.hw.eeprom_dirty && (machine.total_frames % 60) == 0 {
            if crate::native::write_save_file(grants.save, "eeprom.sav", "eeprom.tmp", &machine.hw.eeprom) {
                machine.hw.eeprom_dirty = false;
            }
        }
        if machine.hw.cpak_dirty && (machine.total_frames % 60) == 0 {
            if crate::native::write_save_file(grants.save, "cpak.sav", "cpak.tmp", &machine.hw.cpak) {
                machine.hw.cpak_dirty = false;
            }
        }

        // Exact 60 Hz NTSC frame pacing
        next_frame_ns = next_frame_ns.saturating_add(FRAME_NS);
        if next_frame_ns <= work_end_ns {
            if work_end_ns.saturating_sub(next_frame_ns) > FRAME_NS * 4 {
                next_frame_ns = work_end_ns.saturating_add(FRAME_NS);
            }
        }
        let max_wait = work_end_ns.saturating_add(500_000_000);
        let target = if next_frame_ns > max_wait { max_wait } else { next_frame_ns };
        match gamepkg::wait_until(target, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }

    if cached_frame_img != 0 {
        let _ = gamepkg::image_release(cached_frame_img);
    }
    if cached_ov_img != 0 {
        let _ = gamepkg::image_release(cached_ov_img);
    }

    // Final save flush on clean exit (including Alt+F4 and window close)
    if machine.hw.eeprom_dirty {
        let _ = crate::native::write_save_file(grants.save, "eeprom.sav", "eeprom.tmp", &machine.hw.eeprom);
    }
    if machine.hw.cpak_dirty {
        let _ = crate::native::write_save_file(grants.save, "cpak.sav", "cpak.tmp", &machine.hw.cpak);
    }
    audio_out.close();
}
