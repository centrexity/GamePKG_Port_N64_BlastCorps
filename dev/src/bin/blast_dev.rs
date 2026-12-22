// Headless dev runner for Blast Corps (USA) (Rev 1): boots the real statically
// compiled ROM, steps scripted input sequences, measures frame performance,
// checks audio synthesis, and dumps RGBA screenshots as valid PNG files.

use blastcorps_dev::inflate::normalize_n64_rom;
use blastcorps_dev::input::{N64_A, N64_START};
use blastcorps_dev::n64::{N64Pad, N64};
use blastcorps_dev::video::render_n64_rgba;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    let mut crc_in = Vec::with_capacity(4 + payload.len());
    crc_in.extend_from_slice(tag);
    crc_in.extend_from_slice(payload);
    out.extend_from_slice(&crc32(&crc_in).to_be_bytes());
}

fn save_png(path: &PathBuf, w: u32, h: u32, rgba: &[u8]) {
    let mut raw = Vec::with_capacity((h as usize) * (1 + (w as usize) * 4));
    for y in 0..h as usize {
        raw.push(0); // filter type 0
        let row = y * (w as usize) * 4;
        raw.extend_from_slice(&rgba[row..row + (w as usize) * 4]);
    }
    // Uncompressed zlib stream (stored deflate blocks)
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut off = 0usize;
    while off < raw.len() {
        let chunk = (raw.len() - off).min(65535);
        let is_last = off + chunk >= raw.len();
        zlib.push(if is_last { 1 } else { 0 });
        let len = chunk as u16;
        let nlen = !len;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(&raw[off..off + chunk]);
        off += chunk;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 128);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);
    let _ = fs::write(path, png);
}

fn non_black_pixels(rgba: &[u8]) -> usize {
    let mut cnt = 0usize;
    let mut i = 0usize;
    while i + 4 <= rgba.len() {
        if rgba[i] > 4 || rgba[i + 1] > 4 || rgba[i + 2] > 4 {
            cnt += 1;
        }
        i += 4;
    }
    cnt
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rom_path = args.get(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(".local/rom/Blast Corps (U) (V1.1) [!].z64")
    });
    let frames: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
    let scale: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let shot_dir: Option<PathBuf> = args.get(4).map(PathBuf::from);
    if let Some(d) = &shot_dir {
        let _ = fs::create_dir_all(d);
    }

    let raw = fs::read(&rom_path).expect("read ROM");
    let rom = normalize_n64_rom(raw).expect("valid Blast Corps (U) (V1.1) ROM");
    let mut n64 = N64::new(rom, scale);
    let mut rgba = Vec::new();
    let mut total_audio_samples = 0u64;
    let mut nonzero_audio_samples = 0u64;
    let mut run_frame_secs = 0.0f64;
    let mut video_secs = 0.0f64;
    let mut worst_60_ms = 0.0f64;
    let mut win_start = Instant::now();

    let t0 = Instant::now();
    for f in 1..=frames {
        let mut pad = N64Pad::new();
        // Press Start to skip attract cutscene -> Title -> Main Menu -> World Map -> Level 1!
        if (f >= 180 && f <= 188)
            || (f >= 280 && f <= 288)
            || (f >= 380 && f <= 388)
            || (f >= 480 && f <= 488)
            || (f >= 580 && f <= 588)
            || (f >= 680 && f <= 688)
            || (f >= 780 && f <= 788)
            || (f >= 880 && f <= 888)
        {
            pad.buttons = N64_START;
        } else if (f >= 330 && f <= 338)
            || (f >= 430 && f <= 438)
            || (f >= 530 && f <= 538)
            || (f >= 630 && f <= 638)
            || (f >= 730 && f <= 738)
            || (f >= 830 && f <= 838)
        {
            pad.buttons = N64_A;
        } else if f >= 940 && f <= 1180 {
            // Drive forward + steer
            pad.buttons = N64_A;
            pad.stick_y = 80;
            pad.stick_x = if (f / 40) % 2 == 0 { 30 } else { -30 };
        }
        n64.set_pad(pad);
        let tf0 = Instant::now();
        n64.run_frame();
        let tf1 = Instant::now();
        let (w, h) = render_n64_rgba(&n64, &mut rgba);
        let tf2 = Instant::now();
        run_frame_secs += (tf1 - tf0).as_secs_f64();
        video_secs += (tf2 - tf1).as_secs_f64();

        for &s in &n64.hw.ai_pcm_out {
            total_audio_samples += 1;
            if s != 0 {
                nonzero_audio_samples += 1;
            }
        }

        if n64.halted {
            println!(
                "HALTED at frame {}! PC=0x{:08X}, uncompiled_pc=0x{:08X}, hits={}, RA=0x{:08X}, SP=0x{:08X}",
                f,
                n64.pc,
                n64.uncompiled_pc,
                n64.uncompiled_hits,
                n64.r[31] as u32,
                n64.r[29] as u32
            );
            break;
        }

        if f == 1 || f % 60 == 0 || f == frames {
            let win_ms = if f > 1 {
                win_start.elapsed().as_secs_f64() * 1000.0 / 60.0
            } else {
                0.0
            };
            if f >= 60 && win_ms > worst_60_ms {
                worst_60_ms = win_ms;
            }
            win_start = Instant::now();
            let nb = non_black_pixels(&rgba);
            println!(
                "frame {:4}: disp={:5} gfx={} tris={:4} cmds={:3} win={:5.2}ms ({:5.1}fps) | px(u={} t0={} tg={} trf={} fl={}) td={}/{}k hot=({:06X},{:08X},{:08X})",
                f,
                n64.dispatch_calls_last_frame,
                n64.gfx_tasks_last_frame,
                n64.rdp.tris_last_frame,
                n64.rdp.cmds_last_frame,
                win_ms,
                if win_ms > 0.01 { 1000.0 / win_ms } else { 0.0 },
                n64.rdp.px_untex / 1000,
                n64.rdp.px_tex0 / 1000,
                n64.rdp.px_tri_gen / 1000,
                n64.rdp.px_tr_fast / 1000,
                n64.rdp.px_fill / 1000,
                n64.rdp.prof_tile_decodes,
                n64.rdp.prof_tile_texels / 1000,
                n64.rdp.hot_gen_comb.0,
                n64.rdp.hot_gen_comb.1,
                n64.rdp.hot_gen_comb.2,
            );
            n64.rdp.px_untex = 0;
            n64.rdp.px_tex0 = 0;
            n64.rdp.px_tri_gen = 0;
            n64.rdp.px_tr_fast = 0;
            n64.rdp.px_tr_gen = 0;
            n64.rdp.px_fill = 0;
            n64.rdp.prof_tile_decodes = 0;
            n64.rdp.prof_tile_texels = 0;
            if let Some(d) = &shot_dir {
                if nb > 100 && (f % 120 == 0 || f == frames) {
                    let p = d.join(format!("frame_{:04}.png", f));
                    save_png(&p, w, h, &rgba);
                }
            }
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    let nf = n64.total_frames.max(1) as f64;
    println!(
        "Done {} frames in {:.2}s ({:.2} ms/frame, {:.1} FPS | run_frame={:.2}ms video={:.2}ms worst60={:.2}ms/{:.1}fps), audio={} ({} nz)",
        n64.total_frames,
        dt,
        (dt * 1000.0) / nf,
        n64.total_frames as f64 / dt.max(1e-6),
        (run_frame_secs * 1000.0) / nf,
        (video_secs * 1000.0) / nf,
        worst_60_ms,
        if worst_60_ms > 0.01 { 1000.0 / worst_60_ms } else { 0.0 },
        total_audio_samples,
        nonzero_audio_samples
    );
}
