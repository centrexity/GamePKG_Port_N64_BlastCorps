// GamePKG 0.4.x native-services wrappers: capability grants (ROM & saves),
// atomic save persistence (`settings.bin`, `eeprom.sav`, `cpak.sav`),
// fullscreen toggle, and stereo audio stream output.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::gamepkg;

const GRANT_KIND_SAVES: u32 = 2;
const GRANT_KIND_ROM: u32 = 3;
const ROM_MAX_BYTES: u64 = 32 * 1024 * 1024;
const ROM_READ_CHUNK: u64 = 1024 * 1024;

pub struct SessionGrants {
    pub rom: Option<u64>,
    pub save: Option<u64>,
}

pub fn collect_grants() -> SessionGrants {
    let mut rom = None;
    let mut save = None;
    if let Ok(list) = gamepkg::grants() {
        let mut i = 0usize;
        while i < list.len() {
            let g = list[i];
            if g.kind == GRANT_KIND_ROM && rom.is_none() {
                rom = Some(g.id);
            } else if g.kind == GRANT_KIND_SAVES && save.is_none() {
                save = Some(g.id);
            }
            i += 1;
        }
    }
    SessionGrants { rom, save }
}

pub fn read_rom_grant(grant: Option<u64>) -> Option<Vec<u8>> {
    let id = grant?;
    let len = gamepkg::file_size(id).ok()?;
    if len == 0 || len > ROM_MAX_BYTES {
        return None;
    }
    let view = gamepkg::file_rom_view(id, 0, len).ok()?;
    let mut buf = Vec::new();
    buf.resize(len as usize, 0u8);
    let mut off = 0u64;
    while off < len {
        let end = (off + ROM_READ_CHUNK).min(len) as usize;
        match gamepkg::file_read(view, off, &mut buf[off as usize..end]) {
            Ok(n) if n > 0 => off += n as u64,
            _ => {
                let _ = gamepkg::file_close(view);
                return None;
            }
        }
    }
    let _ = gamepkg::file_close(view);
    Some(buf)
}

pub fn load_save_file(grant: Option<u64>, name: &str, max_len: usize) -> Option<Vec<u8>> {
    let id = grant?;
    if gamepkg::file_exists(id, name).ok()? == false {
        return None;
    }
    let file = gamepkg::file_open(id, false, name).ok()?;
    let size = gamepkg::file_size(file).ok()? as usize;
    if size == 0 || size > max_len {
        let _ = gamepkg::file_close(file);
        return None;
    }
    let mut out = Vec::new();
    out.resize(size, 0u8);
    let mut off = 0usize;
    while off < size {
        let chunk_end = (off + 65536).min(size);
        match gamepkg::file_read(file, off as u64, &mut out[off..chunk_end]) {
            Ok(n) if n > 0 => off += n,
            _ => {
                let _ = gamepkg::file_close(file);
                return None;
            }
        }
    }
    let _ = gamepkg::file_close(file);
    Some(out)
}

pub fn write_save_file(grant: Option<u64>, name: &str, tmp_name: &str, bytes: &[u8]) -> bool {
    let id = match grant {
        Some(v) => v,
        None => return false,
    };
    if gamepkg::file_exists(id, tmp_name) == Ok(true) {
        let _ = gamepkg::file_remove(id, tmp_name);
    }
    let file = match gamepkg::file_create_new(id, tmp_name) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let mut off = 0usize;
    let mut ok = true;
    while off < bytes.len() {
        let end = (off + 65536).min(bytes.len());
        if gamepkg::file_write(file, off as u64, &bytes[off..end]).is_err() {
            ok = false;
            break;
        }
        off = end;
    }
    let _ = gamepkg::file_close(file);
    if !ok {
        return false;
    }
    gamepkg::file_replace(id, tmp_name, name, true).is_ok()
}

pub fn load_settings(grant: Option<u64>) -> u8 {
    match load_save_file(grant, "settings.bin", 64) {
        Some(v) if !v.is_empty() => v[0],
        _ => 0,
    }
}

pub fn save_settings(grant: Option<u64>, stats_flag: u8) -> bool {
    write_save_file(grant, "settings.bin", "settings.tmp", &[stats_flag])
}

pub fn flip_fullscreen() {
    if let Ok(ws) = gamepkg::window_state() {
        let _ = gamepkg::fullscreen(!ws.fullscreen);
    }
}

pub struct AudioOut {
    pub stream_id: Option<u64>,
    pub sample_rate: u32,
}

impl AudioOut {
    pub const fn new() -> AudioOut {
        AudioOut {
            stream_id: None,
            sample_rate: 0,
        }
    }

    pub fn submit_stereo(&mut self, rate: u32, pcm: &[i16]) {
        if pcm.len() < 2 {
            return;
        }
        let target_rate = rate.max(11025).min(48000);
        if self.stream_id.is_none() || self.sample_rate != target_rate {
            if let Some(old) = self.stream_id.take() {
                let _ = gamepkg::audio_stream_release(old);
            }
            if let Ok(id) = gamepkg::audio_stream_create_with_rate(target_rate, 2, 4096) {
                let _ = gamepkg::audio_stream_control(id, 1);
                self.stream_id = Some(id);
                self.sample_rate = target_rate;
            }
        }
        if let Some(id) = self.stream_id {
            let mut off = 0usize;
            while off < pcm.len() {
                let end = (off + 3200).min(pcm.len());
                let _ = gamepkg::audio_stream_submit(id, &pcm[off..end]);
                off = end;
            }
        }
    }

    pub fn close(&mut self) {
        if let Some(id) = self.stream_id.take() {
            let _ = gamepkg::audio_stream_release(id);
        }
    }
}
