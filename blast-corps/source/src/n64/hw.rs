// N64 Hardware Peripherals: MI, VI, AI, PI, RI, SI, SP, DP, PIF/Joybus,
// 4Kbit EEPROM, and 32 KiB Controller Pak.
// 100% pure Rust, zero crates, zero unsafe, zero derives.

use crate::n64::{read_be32, write_be32, N64Pad, CPU_HZ, RDRAM_SIZE};

pub const MI_INTR_SP: u32 = 1 << 0;
pub const MI_INTR_SI: u32 = 1 << 1;
pub const MI_INTR_AI: u32 = 1 << 2;
pub const MI_INTR_VI: u32 = 1 << 3;
pub const MI_INTR_PI: u32 = 1 << 4;
pub const MI_INTR_DP: u32 = 1 << 5;

pub const SP_STATUS_HALT: u32 = 1 << 0;
pub const SP_STATUS_BROKE: u32 = 1 << 1;
pub const SP_STATUS_INTR_BREAK: u32 = 1 << 6;
pub const SP_STATUS_SIG0: u32 = 1 << 7;
pub const SP_STATUS_SIG1: u32 = 1 << 8;
pub const SP_STATUS_SIG2: u32 = 1 << 9;

pub const EEPROM_SIZE: usize = 512; // 4 Kbit EEPROM (64 blocks of 8 bytes)
pub const CPAK_SIZE: usize = 32 * 1024; // 32 KiB Controller Pak

pub struct AiFifoEntry {
    pub addr: u32,
    pub len: u32,
    pub start_cycle: u64,
    pub end_cycle: u64,
}

impl AiFifoEntry {
    pub const fn empty() -> AiFifoEntry {
        AiFifoEntry {
            addr: 0,
            len: 0,
            start_cycle: 0,
            end_cycle: 0,
        }
    }
}

pub struct IoState {
    // SP DMEM/IMEM & registers
    pub sp_dmem: [u8; 4096],
    pub sp_imem: [u8; 4096],
    pub sp_mem_addr: u32,
    pub sp_dram_addr: u32,
    pub sp_rd_len: u32,
    pub sp_wr_len: u32,
    pub sp_status: u32,
    pub sp_semaphore: u32,
    pub sp_pc: u32,

    // DP Command registers
    pub dpc_start: u32,
    pub dpc_end: u32,
    pub dpc_current: u32,
    pub dpc_status: u32,

    // MI registers
    pub mi_mode: u32,
    pub mi_intr: u32,
    pub mi_intr_mask: u32,

    // VI registers
    pub vi_status: u32,
    pub vi_origin: u32,
    pub vi_width: u32,
    pub vi_intr: u32,
    pub vi_burst: u32,
    pub vi_v_sync: u32,
    pub vi_h_sync: u32,
    pub vi_leap: u32,
    pub vi_h_start: u32,
    pub vi_v_start: u32,
    pub vi_v_burst: u32,
    pub vi_x_scale: u32,
    pub vi_y_scale: u32,

    // AI registers & 2-deep DMA FIFO
    pub ai_dram_addr: u32,
    pub ai_control: u32,
    pub ai_dacrate: u32,
    pub ai_bitrate: u32,
    pub ai_sample_rate: u32,
    pub ai_fifo: [AiFifoEntry; 2],
    pub ai_fifo_count: usize,
    pub ai_next_event: u64,
    pub ai_pcm_out: Vec<i16>, // interleaved stereo PCM extracted this frame

    // PI registers
    pub pi_dram_addr: u32,
    pub pi_cart_addr: u32,
    pub pi_status: u32,
    pub pi_dom1_lat: u32,
    pub pi_dom1_pwd: u32,
    pub pi_dom1_pgs: u32,
    pub pi_dom1_rls: u32,

    // RI registers
    pub ri_mode: u32,
    pub ri_config: u32,
    pub ri_select: u32,
    pub ri_refresh: u32,

    // SI & PIF/Joybus
    pub si_dram_addr: u32,
    pub si_status: u32,
    pub pif_ram: [u8; 64],
    pub pad: N64Pad,

    // Saves (4 Kbit EEPROM + 32 KiB Controller Pak)
    pub eeprom: [u8; EEPROM_SIZE],
    pub eeprom_dirty: bool,
    pub cpak: Vec<u8>,
    pub cpak_dirty: bool,
}

impl IoState {
    pub fn new() -> IoState {
        let mut pif_ram = [0u8; 64];
        // CIC-6102 PIF boot state
        pif_ram[0x24] = 0x00;
        pif_ram[0x25] = 0x00;
        pif_ram[0x26] = 0x3F;
        pif_ram[0x27] = 0x3F;

        let mut cpak = Vec::new();
        cpak.resize(CPAK_SIZE, 0u8);
        // Initialize standard empty N64 Controller Pak header so Blast Corps recognizes a formatted pak
        init_empty_cpak(&mut cpak);

        IoState {
            sp_dmem: [0u8; 4096],
            sp_imem: [0u8; 4096],
            sp_mem_addr: 0,
            sp_dram_addr: 0,
            sp_rd_len: 0,
            sp_wr_len: 0,
            sp_status: SP_STATUS_HALT,
            sp_semaphore: 0,
            sp_pc: 0,
            dpc_start: 0,
            dpc_end: 0,
            dpc_current: 0,
            dpc_status: 0,
            mi_mode: 0x80,
            mi_intr: 0,
            mi_intr_mask: 0,
            vi_status: 0,
            vi_origin: 0,
            vi_width: 320,
            vi_intr: 0x3FF,
            vi_burst: 0x03E5_2239,
            vi_v_sync: 0x20D,
            vi_h_sync: 0xC15,
            vi_leap: 0x0C15_0C15,
            vi_h_start: 0x006C_02EC,
            vi_v_start: 0x0025_01FF,
            vi_v_burst: 0x000E_0204,
            vi_x_scale: 0x200,
            vi_y_scale: 0x400,
            ai_dram_addr: 0,
            ai_control: 0,
            ai_dacrate: 0,
            ai_bitrate: 0,
            ai_sample_rate: 22050,
            ai_fifo: [AiFifoEntry::empty(), AiFifoEntry::empty()],
            ai_fifo_count: 0,
            ai_next_event: u64::MAX,
            ai_pcm_out: Vec::with_capacity(4096),
            pi_dram_addr: 0,
            pi_cart_addr: 0,
            pi_status: 0,
            pi_dom1_lat: 0x40,
            pi_dom1_pwd: 0x12,
            pi_dom1_pgs: 0x07,
            pi_dom1_rls: 0x03,
            ri_mode: 0x0E,
            ri_config: 0x40,
            ri_select: 0x14,
            ri_refresh: 0x0006_3634,
            si_dram_addr: 0,
            si_status: 0,
            pif_ram,
            pad: N64Pad::new(),
            eeprom: [0xFFu8; EEPROM_SIZE],
            eeprom_dirty: false,
            cpak,
            cpak_dirty: false,
        }
    }

    // -----------------------------------------------------------------------
    // AI DMA FIFO Timing & Audio Extraction
    // -----------------------------------------------------------------------

    fn ai_push_dma(&mut self, addr: u32, len: u32, rdram: &[u8], now: u64) {
        let clean_len = len & 0x0003_FFF8;
        if clean_len == 0 {
            return;
        }
        // Extract stereo big-endian i16 samples immediately from RDRAM while valid
        let phys = (addr & 0x007F_FFF8) as usize;
        let sample_pairs = (clean_len as usize) / 4;
        if phys + clean_len as usize <= rdram.len() {
            let mut i = 0usize;
            while i < sample_pairs {
                let p = phys + i * 4;
                let l = i16::from_be_bytes([rdram[p], rdram[p + 1]]);
                let r = i16::from_be_bytes([rdram[p + 2], rdram[p + 3]]);
                self.ai_pcm_out.push(l);
                self.ai_pcm_out.push(r);
                i += 1;
            }
        }

        let rate = self.ai_sample_rate.max(8000) as u64;
        let dur_cycles = ((sample_pairs as u64) * CPU_HZ / rate).max(2000);

        if self.ai_fifo_count == 0 {
            self.ai_fifo[0] = AiFifoEntry {
                addr: addr & 0x007F_FFF8,
                len: clean_len,
                start_cycle: now,
                end_cycle: now + dur_cycles,
            };
            self.ai_fifo_count = 1;
            self.ai_next_event = now + dur_cycles;
            // Hardware raises AI interrupt when a transfer begins consuming slot 0
            self.mi_intr |= MI_INTR_AI;
        } else if self.ai_fifo_count == 1 {
            let start = self.ai_fifo[0].end_cycle.max(now);
            self.ai_fifo[1] = AiFifoEntry {
                addr: addr & 0x007F_FFF8,
                len: clean_len,
                start_cycle: start,
                end_cycle: start + dur_cycles,
            };
            self.ai_fifo_count = 2;
        } else {
            // Overwrite queued slot 1 if software pushes while full
            let start = self.ai_fifo[0].end_cycle.max(now);
            self.ai_fifo[1] = AiFifoEntry {
                addr: addr & 0x007F_FFF8,
                len: clean_len,
                start_cycle: start,
                end_cycle: start + dur_cycles,
            };
        }
    }

    pub fn ai_advance(&mut self, now: u64, _rdram: &[u8]) -> bool {
        let mut raised = false;
        while self.ai_fifo_count > 0 && now >= self.ai_fifo[0].end_cycle {
            if self.ai_fifo_count == 2 {
                self.ai_fifo[0] = AiFifoEntry {
                    addr: self.ai_fifo[1].addr,
                    len: self.ai_fifo[1].len,
                    start_cycle: self.ai_fifo[1].start_cycle,
                    end_cycle: self.ai_fifo[1].end_cycle,
                };
                self.ai_fifo_count = 1;
                self.ai_next_event = self.ai_fifo[0].end_cycle;
                self.mi_intr |= MI_INTR_AI;
                raised = true;
            } else {
                self.ai_fifo_count = 0;
                self.ai_next_event = u64::MAX;
            }
        }
        raised
    }

    fn ai_remaining_len(&self, now: u64) -> u32 {
        if self.ai_fifo_count == 0 {
            return 0;
        }
        let e = &self.ai_fifo[0];
        if now >= e.end_cycle {
            return 0;
        }
        let total = e.end_cycle.saturating_sub(e.start_cycle).max(1);
        let rem = e.end_cycle.saturating_sub(now);
        (((e.len as u64) * rem / total) as u32) & !7
    }

    // -----------------------------------------------------------------------
    // MMIO Read
    // -----------------------------------------------------------------------

    pub fn read32(&self, pa: u32, rom: &[u8], now: u64, vi_current: u32) -> u32 {
        // SP DMEM / IMEM
        if pa >= 0x0400_0000 && pa < 0x0400_1000 {
            return read_be32(&self.sp_dmem, (pa - 0x0400_0000) as usize);
        }
        if pa >= 0x0400_1000 && pa < 0x0400_2000 {
            return read_be32(&self.sp_imem, (pa - 0x0400_1000) as usize);
        }
        // SP registers
        if pa >= 0x0404_0000 && pa < 0x0408_0010 {
            return match pa {
                0x0404_0000 => self.sp_mem_addr,
                0x0404_0004 => self.sp_dram_addr,
                0x0404_0008 => self.sp_rd_len,
                0x0404_000C => self.sp_wr_len,
                0x0404_0010 => self.sp_status,
                0x0404_0014 => 0, // SP_DMA_FULL
                0x0404_0018 => 0, // SP_DMA_BUSY
                0x0404_001C => self.sp_semaphore,
                0x0408_0000 => self.sp_pc,
                _ => 0,
            };
        }
        // DP Command registers
        if pa >= 0x0410_0000 && pa < 0x0410_0020 {
            return match pa & 0x1F {
                0x00 => self.dpc_start,
                0x04 => self.dpc_end,
                0x08 => self.dpc_current,
                0x0C => self.dpc_status,
                _ => 0,
            };
        }
        // MI registers
        if pa >= 0x0430_0000 && pa < 0x0430_0010 {
            return match pa & 0xF {
                0x00 => self.mi_mode,
                0x04 => 0x0202_0102, // MI_VERSION
                0x08 => self.mi_intr,
                0x0C => self.mi_intr_mask,
                _ => 0,
            };
        }
        // VI registers
        if pa >= 0x0440_0000 && pa < 0x0440_0038 {
            return match pa & 0x3F {
                0x00 => self.vi_status,
                0x04 => self.vi_origin,
                0x08 => self.vi_width,
                0x0C => self.vi_intr,
                0x10 => vi_current,
                0x14 => self.vi_burst,
                0x18 => self.vi_v_sync,
                0x1C => self.vi_h_sync,
                0x20 => self.vi_leap,
                0x24 => self.vi_h_start,
                0x28 => self.vi_v_start,
                0x2C => self.vi_v_burst,
                0x30 => self.vi_x_scale,
                0x34 => self.vi_y_scale,
                _ => 0,
            };
        }
        // AI registers
        if pa >= 0x0450_0000 && pa < 0x0450_0018 {
            return match pa & 0x1F {
                0x00 => self.ai_dram_addr,
                0x04 => self.ai_remaining_len(now),
                0x08 => self.ai_control,
                0x0C => {
                    let busy = if self.ai_fifo_count > 0 { 1 << 30 } else { 0 };
                    let full = if self.ai_fifo_count >= 2 { (1 << 31) | 1 } else { 0 };
                    busy | full
                }
                0x10 => self.ai_dacrate,
                0x14 => self.ai_bitrate,
                _ => 0,
            };
        }
        // PI registers
        if pa >= 0x0460_0000 && pa < 0x0460_0034 {
            return match pa & 0x3F {
                0x00 => self.pi_dram_addr,
                0x04 => self.pi_cart_addr,
                0x10 => {
                    let intr = if (self.mi_intr & MI_INTR_PI) != 0 { 8 } else { 0 };
                    intr
                }
                0x14 => self.pi_dom1_lat,
                0x18 => self.pi_dom1_pwd,
                0x1C => self.pi_dom1_pgs,
                0x20 => self.pi_dom1_rls,
                _ => 0,
            };
        }
        // RI registers
        if pa >= 0x0470_0000 && pa < 0x0470_0020 {
            return match pa & 0x1F {
                0x00 => self.ri_mode,
                0x04 => self.ri_config,
                0x0C => self.ri_select,
                0x10 => self.ri_refresh,
                _ => 0,
            };
        }
        // SI registers
        if pa >= 0x0480_0000 && pa < 0x0480_001C {
            return match pa & 0x1F {
                0x00 => self.si_dram_addr,
                0x18 => {
                    let intr = if (self.mi_intr & MI_INTR_SI) != 0 { 1 << 12 } else { 0 };
                    intr
                }
                _ => 0,
            };
        }
        // Cartridge ROM direct read (`0x1000_0000..0x1FBF_FFFF`)
        if pa >= 0x1000_0000 && pa < 0x1FC0_0000 {
            let off = (pa - 0x1000_0000) as usize;
            if off + 4 <= rom.len() {
                return read_be32(rom, off);
            }
            return 0;
        }
        // PIF RAM (`0x1FC0_07C0..0x1FC0_07FF`)
        if pa >= 0x1FC0_07C0 && pa < 0x1FC0_0800 {
            return read_be32(&self.pif_ram, (pa - 0x1FC0_07C0) as usize);
        }
        0
    }

    // -----------------------------------------------------------------------
    // MMIO Write (returns true when SP task starts)
    // -----------------------------------------------------------------------
    fn write_sp(&mut self, pa: u32, val: u32, rdram: &mut [u8]) -> bool {
        match pa {
            0x0404_0000 => self.sp_mem_addr = val & 0x1FF8,
            0x0404_0004 => self.sp_dram_addr = val & 0x00FF_FFF8,
            0x0404_0008 => {
                self.sp_rd_len = val;
                let len = ((val & 0xFFF) | 7) + 1;
                let count = ((val >> 12) & 0xFF) + 1;
                let skip = (val >> 20) & 0xFF8;
                let is_imem = (self.sp_mem_addr & 0x1000) != 0;
                let mut sp_off = (self.sp_mem_addr & 0xFF8) as usize;
                let mut dram_off = (self.sp_dram_addr & 0x007F_FFF8) as usize;
                let mut c = 0u32;
                while c < count {
                    let mut i = 0usize;
                    while i < len as usize {
                        let b = if dram_off + i < rdram.len() { rdram[dram_off + i] } else { 0 };
                        let dst_idx = (sp_off + i) & 0xFFF;
                        if is_imem {
                            self.sp_imem[dst_idx] = b;
                        } else {
                            self.sp_dmem[dst_idx] = b;
                        }
                        i += 1;
                    }
                    sp_off = (sp_off + len as usize) & 0xFFF;
                    dram_off = dram_off.wrapping_add(len as usize + skip as usize);
                    c += 1;
                }
                self.sp_mem_addr = (self.sp_mem_addr & 0x1000) | (sp_off as u32);
                self.sp_dram_addr = dram_off as u32;
            }
            0x0404_000C => {
                self.sp_wr_len = val;
                let len = ((val & 0xFFF) | 7) + 1;
                let count = ((val >> 12) & 0xFF) + 1;
                let skip = (val >> 20) & 0xFF8;
                let is_imem = (self.sp_mem_addr & 0x1000) != 0;
                let mut sp_off = (self.sp_mem_addr & 0xFF8) as usize;
                let mut dram_off = (self.sp_dram_addr & 0x007F_FFF8) as usize;
                let mut c = 0u32;
                while c < count {
                    let mut i = 0usize;
                    while i < len as usize {
                        let src_idx = (sp_off + i) & 0xFFF;
                        let b = if is_imem { self.sp_imem[src_idx] } else { self.sp_dmem[src_idx] };
                        if dram_off + i < rdram.len() {
                            rdram[dram_off + i] = b;
                        }
                        i += 1;
                    }
                    sp_off = (sp_off + len as usize) & 0xFFF;
                    dram_off = dram_off.wrapping_add(len as usize + skip as usize);
                    c += 1;
                }
                self.sp_mem_addr = (self.sp_mem_addr & 0x1000) | (sp_off as u32);
                self.sp_dram_addr = dram_off as u32;
            }
            0x0404_0010 => {
                let was_halted = (self.sp_status & SP_STATUS_HALT) != 0;
                if (val & (1 << 0)) != 0 { self.sp_status &= !SP_STATUS_HALT; }
                if (val & (1 << 1)) != 0 { self.sp_status |= SP_STATUS_HALT; }
                if (val & (1 << 2)) != 0 { self.sp_status &= !SP_STATUS_BROKE; }
                if (val & (1 << 3)) != 0 { self.mi_intr &= !MI_INTR_SP; }
                if (val & (1 << 4)) != 0 { self.mi_intr |= MI_INTR_SP; }
                if (val & (1 << 5)) != 0 { self.sp_status &= !(1 << 5); }
                if (val & (1 << 6)) != 0 { self.sp_status |= 1 << 5; }
                if (val & (1 << 7)) != 0 { self.sp_status &= !SP_STATUS_INTR_BREAK; }
                if (val & (1 << 8)) != 0 { self.sp_status |= SP_STATUS_INTR_BREAK; }
                if (val & (1 << 9)) != 0 { self.sp_status &= !SP_STATUS_SIG0; }
                if (val & (1 << 10)) != 0 { self.sp_status |= SP_STATUS_SIG0; }
                if (val & (1 << 11)) != 0 { self.sp_status &= !SP_STATUS_SIG1; }
                if (val & (1 << 12)) != 0 { self.sp_status |= SP_STATUS_SIG1; }
                if (val & (1 << 13)) != 0 { self.sp_status &= !SP_STATUS_SIG2; }
                if (val & (1 << 14)) != 0 { self.sp_status |= SP_STATUS_SIG2; }
                if (val & (1 << 15)) != 0 { self.sp_status &= !(1 << 10); }
                if (val & (1 << 16)) != 0 { self.sp_status |= 1 << 10; }
                if (val & (1 << 17)) != 0 { self.sp_status &= !(1 << 11); }
                if (val & (1 << 18)) != 0 { self.sp_status |= 1 << 11; }
                if (val & (1 << 19)) != 0 { self.sp_status &= !(1 << 12); }
                if (val & (1 << 20)) != 0 { self.sp_status |= 1 << 12; }
                if (val & (1 << 21)) != 0 { self.sp_status &= !(1 << 13); }
                if (val & (1 << 22)) != 0 { self.sp_status |= 1 << 13; }
                if (val & (1 << 23)) != 0 { self.sp_status &= !(1 << 14); }
                if (val & (1 << 24)) != 0 { self.sp_status |= 1 << 14; }
                let now_running = (self.sp_status & SP_STATUS_HALT) == 0;
                if was_halted && now_running {
                    return true;
                }
            }
            0x0404_001C => self.sp_semaphore = 0,
            0x0408_0000 => self.sp_pc = val & 0xFFC,
            _ => {}
        }
        false
    }
    fn write_mi(&mut self, pa: u32, val: u32) {
        match pa & 0xF {
            0x00 => {
                self.mi_mode = (self.mi_mode & !0x7F) | (val & 0x7F);
                if (val & (1 << 7)) != 0 { self.mi_mode &= !(1 << 7); }
                if (val & (1 << 8)) != 0 { self.mi_mode |= 1 << 7; }
                if (val & (1 << 9)) != 0 { self.mi_mode &= !(1 << 8); }
                if (val & (1 << 10)) != 0 { self.mi_mode |= 1 << 8; }
                if (val & (1 << 11)) != 0 { self.mi_intr &= !MI_INTR_DP; }
                if (val & (1 << 12)) != 0 { self.mi_mode &= !(1 << 9); }
                if (val & (1 << 13)) != 0 { self.mi_mode |= 1 << 9; }
            }
            0x0C => {
                if (val & (1 << 0)) != 0 { self.mi_intr_mask &= !MI_INTR_SP; }
                if (val & (1 << 1)) != 0 { self.mi_intr_mask |= MI_INTR_SP; }
                if (val & (1 << 2)) != 0 { self.mi_intr_mask &= !MI_INTR_SI; }
                if (val & (1 << 3)) != 0 { self.mi_intr_mask |= MI_INTR_SI; }
                if (val & (1 << 4)) != 0 { self.mi_intr_mask &= !MI_INTR_AI; }
                if (val & (1 << 5)) != 0 { self.mi_intr_mask |= MI_INTR_AI; }
                if (val & (1 << 6)) != 0 { self.mi_intr_mask &= !MI_INTR_VI; }
                if (val & (1 << 7)) != 0 { self.mi_intr_mask |= MI_INTR_VI; }
                if (val & (1 << 8)) != 0 { self.mi_intr_mask &= !MI_INTR_PI; }
                if (val & (1 << 9)) != 0 { self.mi_intr_mask |= MI_INTR_PI; }
                if (val & (1 << 10)) != 0 { self.mi_intr_mask &= !MI_INTR_DP; }
                if (val & (1 << 11)) != 0 { self.mi_intr_mask |= MI_INTR_DP; }
            }
            _ => {}
        }
    }
    fn write_pi(&mut self, pa: u32, val: u32, rdram: &mut [u8], rom: &[u8]) {
        match pa & 0x3F {
            0x00 => self.pi_dram_addr = val & 0x00FF_FFFE,
            0x04 => self.pi_cart_addr = val & 0xFFFF_FFFE,
            0x08 => self.mi_intr |= MI_INTR_PI,
            0x0C => {
                let len = ((val & 0x00FF_FFFF) + 1) as usize;
                let dram = (self.pi_dram_addr & 0x007F_FFFE) as usize;
                let cart_pa = self.pi_cart_addr & 0x1FFF_FFFE;
                if cart_pa >= 0x1000_0000 {
                    let rom_off = (cart_pa - 0x1000_0000) as usize;
                    let mut i = 0usize;
                    while i < len {
                        let dst = dram + i;
                        if dst < RDRAM_SIZE {
                            let src = rom_off + i;
                            rdram[dst] = if src < rom.len() { rom[src] } else { 0 };
                        }
                        i += 1;
                    }
                }
                let step = (len + 1) & !1;
                self.pi_dram_addr = self.pi_dram_addr.wrapping_add(step as u32);
                self.pi_cart_addr = self.pi_cart_addr.wrapping_add(step as u32);
                self.mi_intr |= MI_INTR_PI;
            }
            0x10 => {
                if (val & 2) != 0 {
                    self.mi_intr &= !MI_INTR_PI;
                }
            }
            0x14 => self.pi_dom1_lat = val,
            0x18 => self.pi_dom1_pwd = val,
            0x1C => self.pi_dom1_pgs = val,
            0x20 => self.pi_dom1_rls = val,
            _ => {}
        }
    }
    fn write_si(&mut self, pa: u32, val: u32, rdram: &mut [u8]) {
        match pa & 0x1F {
            0x00 => self.si_dram_addr = val & 0x00FF_FFF8,
            0x04 => {
                self.execute_pif_joybus(false);
                let dram = (self.si_dram_addr & 0x007F_FFF8) as usize;
                if dram + 64 <= rdram.len() {
                    rdram[dram..dram + 64].copy_from_slice(&self.pif_ram);
                }
                self.mi_intr |= MI_INTR_SI;
            }
            0x10 => {
                let dram = (self.si_dram_addr & 0x007F_FFF8) as usize;
                if dram + 64 <= rdram.len() {
                    self.pif_ram.copy_from_slice(&rdram[dram..dram + 64]);
                }
                self.process_pif();
                self.mi_intr |= MI_INTR_SI;
            }
            0x18 => self.mi_intr &= !MI_INTR_SI,
            _ => {}
        }
    }

    pub fn write32(
        &mut self,
        pa: u32,
        val: u32,
        rdram: &mut [u8],
        rom: &[u8],
        now: u64,
    ) -> bool {
        if pa >= 0x0400_0000 && pa < 0x0400_1000 {
            write_be32(&mut self.sp_dmem, (pa - 0x0400_0000) as usize, val);
            return false;
        }
        if pa >= 0x0400_1000 && pa < 0x0400_2000 {
            write_be32(&mut self.sp_imem, (pa - 0x0400_1000) as usize, val);
            return false;
        }
        if pa >= 0x0404_0000 && pa < 0x0408_0010 {
            return self.write_sp(pa, val, rdram);
        }
        if pa >= 0x0410_0000 && pa < 0x0410_0020 {
            match pa & 0x1F {
                0x00 => {
                    self.dpc_start = val & 0x00FF_FFF8;
                    self.dpc_current = self.dpc_start;
                }
                0x04 => {
                    self.dpc_end = val & 0x00FF_FFF8;
                    self.dpc_current = self.dpc_end;
                }
                0x0C => {
                    if (val & 1) != 0 { self.dpc_status &= !1; }
                    if (val & 2) != 0 { self.dpc_status |= 1; }
                    if (val & 4) != 0 { self.dpc_status &= !2; }
                    if (val & 8) != 0 { self.dpc_status |= 2; }
                    if (val & 16) != 0 { self.dpc_status &= !4; }
                    if (val & 32) != 0 { self.dpc_status |= 4; }
                }
                _ => {}
            }
            return false;
        }
        if pa >= 0x0430_0000 && pa < 0x0430_0010 {
            self.write_mi(pa, val);
            return false;
        }
        if pa >= 0x0440_0000 && pa < 0x0440_0038 {
            match pa & 0x3F {
                0x00 => self.vi_status = val,
                0x04 => self.vi_origin = val & 0x00FF_FFFF,
                0x08 => self.vi_width = val & 0xFFF,
                0x0C => self.vi_intr = val & 0x3FF,
                0x10 => self.mi_intr &= !MI_INTR_VI,
                0x14 => self.vi_burst = val,
                0x18 => self.vi_v_sync = val,
                0x1C => self.vi_h_sync = val,
                0x20 => self.vi_leap = val,
                0x24 => self.vi_h_start = val,
                0x28 => self.vi_v_start = val,
                0x2C => self.vi_v_burst = val,
                0x30 => self.vi_x_scale = val,
                0x34 => self.vi_y_scale = val,
                _ => {}
            }
            return false;
        }
        if pa >= 0x0450_0000 && pa < 0x0450_0018 {
            match pa & 0x1F {
                0x00 => self.ai_dram_addr = val & 0x00FF_FFF8,
                0x04 => {
                    let addr = self.ai_dram_addr;
                    self.ai_push_dma(addr, val, rdram, now);
                }
                0x08 => self.ai_control = val & 1,
                0x0C => self.mi_intr &= !MI_INTR_AI,
                0x10 => {
                    self.ai_dacrate = val & 0x3FFF;
                    let dac_div = (self.ai_dacrate + 1).max(1);
                    self.ai_sample_rate = (48_681_812u32 / dac_div).max(8000).min(48000);
                }
                0x14 => self.ai_bitrate = val & 0xF,
                _ => {}
            }
            return false;
        }
        if pa >= 0x0460_0000 && pa < 0x0460_0034 {
            self.write_pi(pa, val, rdram, rom);
            return false;
        }
        if pa >= 0x0470_0000 && pa < 0x0470_0020 {
            match pa & 0x1F {
                0x00 => self.ri_mode = val,
                0x04 => self.ri_config = val,
                0x0C => self.ri_select = val,
                0x10 => self.ri_refresh = val,
                _ => {}
            }
            return false;
        }
        if pa >= 0x0480_0000 && pa < 0x0480_001C {
            self.write_si(pa, val, rdram);
            return false;
        }
        // Direct PIF RAM write
        if pa >= 0x1FC0_07C0 && pa < 0x1FC0_0800 {
            write_be32(&mut self.pif_ram, (pa - 0x1FC0_07C0) as usize, val);
            if pa == 0x1FC0_07FC {
                self.process_pif();
            }
        }
        false
    }

    // -----------------------------------------------------------------------
    // PIF / Joybus Protocol (Controller 1 + 4Kbit EEPROM + 32 KiB Controller Pak)
    // -----------------------------------------------------------------------

    fn process_pif(&mut self) {
        let cmd = self.pif_ram[63];
        if (cmd & 0x08) != 0 {
            self.pif_ram[63] &= !0x08;
        }
        if (cmd & 0x01) == 0 {
            return;
        }
        self.pif_ram[63] = 0;
        self.execute_pif_joybus(true);
    }

    fn execute_pif_joybus(&mut self, allow_writes: bool) {
        let mut i = 0usize;
        let mut ch = 0usize;
        while i < 63 {
            let t = self.pif_ram[i];
            if t == 0xFE {
                break;
            }
            if t == 0xFF || t == 0xFD {
                i += 1;
                continue;
            }
            if t == 0x00 {
                ch += 1;
                i += 1;
                continue;
            }
            if i + 1 >= 63 {
                break;
            }
            let tx = (t & 0x3F) as usize;
            let rx_idx = i + 1;
            let r_raw = self.pif_ram[rx_idx];
            if r_raw == 0xFE {
                break;
            }
            let rx = (r_raw & 0x3F) as usize;
            let tx_start = i + 2;
            let rx_start = tx_start + tx;
            if rx_start + rx > 63 {
                break;
            }
            // Clear stale error bits on re-poll before filling fresh response
            self.pif_ram[rx_idx] = r_raw & 0x3F;
            if tx > 0 {
                let jcmd = self.pif_ram[tx_start];
                if ch == 0 {
                    // Player 1 Standard N64 Controller + Controller Pak
                    match jcmd {
                        0x00 | 0xFF => {
                            if rx >= 3 {
                                self.pif_ram[rx_start] = 0x05;
                                self.pif_ram[rx_start + 1] = 0x00;
                                self.pif_ram[rx_start + 2] = 0x01;
                            }
                        }
                        0x01 => {
                            if rx >= 4 {
                                self.pif_ram[rx_start] = (self.pad.buttons >> 8) as u8;
                                self.pif_ram[rx_start + 1] = (self.pad.buttons & 0xFF) as u8;
                                self.pif_ram[rx_start + 2] = self.pad.stick_x as u8;
                                self.pif_ram[rx_start + 3] = self.pad.stick_y as u8;
                            }
                        }
                        0x02 => {
                            if tx >= 3 && rx >= 33 {
                                let addr_raw = ((self.pif_ram[tx_start + 1] as usize) << 8)
                                    | (self.pif_ram[tx_start + 2] as usize);
                                let addr = addr_raw & 0xFFE0;
                                if addr < CPAK_SIZE {
                                    let mut k = 0usize;
                                    while k < 32 {
                                        self.pif_ram[rx_start + k] = self.cpak[addr + k];
                                        k += 1;
                                    }
                                    self.pif_ram[rx_start + 32] =
                                        joybus_data_crc(&self.pif_ram[rx_start..rx_start + 32]);
                                } else {
                                    let mut k = 0usize;
                                    while k < 32 {
                                        self.pif_ram[rx_start + k] = 0;
                                        k += 1;
                                    }
                                    self.pif_ram[rx_start + 32] =
                                        joybus_data_crc(&self.pif_ram[rx_start..rx_start + 32]);
                                }
                            }
                        }
                        0x03 => {
                            if tx >= 35 && rx >= 1 {
                                let addr_raw = ((self.pif_ram[tx_start + 1] as usize) << 8)
                                    | (self.pif_ram[tx_start + 2] as usize);
                                let addr = addr_raw & 0xFFE0;
                                let data = &self.pif_ram[tx_start + 3..tx_start + 35];
                                let crc = joybus_data_crc(data);
                                if allow_writes && addr + 32 <= CPAK_SIZE {
                                    let mut k = 0usize;
                                    while k < 32 {
                                        self.cpak[addr + k] = self.pif_ram[tx_start + 3 + k];
                                        k += 1;
                                    }
                                    self.cpak_dirty = true;
                                }
                                self.pif_ram[rx_start] = crc;
                            }
                        }
                        _ => {
                            self.pif_ram[rx_idx] |= 0x80;
                        }
                    }
                } else if ch == 4 {
                    // Cartridge 4Kbit EEPROM (64 blocks x 8 bytes)
                    match jcmd {
                        0x00 | 0xFF => {
                            if rx >= 3 {
                                self.pif_ram[rx_start] = 0x00;
                                self.pif_ram[rx_start + 1] = 0x80;
                                self.pif_ram[rx_start + 2] = 0x00;
                            }
                        }
                        0x04 => {
                            if tx >= 2 && rx >= 8 {
                                let blk = (self.pif_ram[tx_start + 1] as usize) & 0x3F;
                                let base = blk * 8;
                                let mut k = 0usize;
                                while k < 8 {
                                    self.pif_ram[rx_start + k] = self.eeprom[base + k];
                                    k += 1;
                                }
                            }
                        }
                        0x05 => {
                            if tx >= 10 && rx >= 1 {
                                let blk = (self.pif_ram[tx_start + 1] as usize) & 0x3F;
                                let base = blk * 8;
                                if allow_writes {
                                    let mut k = 0usize;
                                    while k < 8 {
                                        self.eeprom[base + k] = self.pif_ram[tx_start + 2 + k];
                                        k += 1;
                                    }
                                    self.eeprom_dirty = true;
                                }
                                self.pif_ram[rx_start] = 0x00;
                            }
                        }
                        _ => {
                            self.pif_ram[rx_idx] |= 0x80;
                        }
                    }
                } else {
                    self.pif_ram[rx_idx] |= 0x80;
                }
            }
            ch += 1;
            i = rx_start + rx;
        }
    }
}

fn joybus_data_crc(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    let mut i = 0usize;
    while i < 32 {
        let b = data[i];
        let mut bit = 0x80u8;
        while bit != 0 {
            let xor_tap = if (crc & 0x80) != 0 { 0x85u8 } else { 0u8 };
            crc <<= 1;
            if (b & bit) != 0 {
                crc |= 1;
            }
            crc ^= xor_tap;
            bit >>= 1;
        }
        i += 1;
    }
    let mut bit = 0u8;
    while bit < 8 {
        let xor_tap = if (crc & 0x80) != 0 { 0x85u8 } else { 0u8 };
        crc <<= 1;
        crc ^= xor_tap;
        bit += 1;
    }
    crc
}

// Initialize a valid empty formatted N64 32 KiB Controller Pak (ID area + index table + backup).
fn init_empty_cpak(cpak: &mut [u8]) {
    if cpak.len() < CPAK_SIZE {
        return;
    }
    // Standard 32-byte ID sector at 0x0020, 0x0060, 0x0080, 0x00C0
    let mut id_sec = [0u8; 32];
    id_sec[0] = 0x81;
    id_sec[1] = 0x01;
    id_sec[2] = 0x02;
    id_sec[3] = 0x03;
    id_sec[4] = 0x04;
    id_sec[5] = 0x05;
    id_sec[24] = 0x00;
    id_sec[25] = 0x01; // device id = 1
    id_sec[26] = 0x01; // 1 bank
    id_sec[27] = 0x00; // version 0
    let mut sum: u16 = 0;
    let mut i = 0usize;
    while i < 28 {
        let w = u16::from_be_bytes([id_sec[i], id_sec[i + 1]]);
        sum = sum.wrapping_add(w);
        i += 2;
    }
    let sum_b = u16::to_be_bytes(sum);
    let inv_b = u16::to_be_bytes(0xFFF2u16.wrapping_sub(sum));
    id_sec[28] = sum_b[0];
    id_sec[29] = sum_b[1];
    id_sec[30] = inv_b[0];
    id_sec[31] = inv_b[1];

    for &off in &[0x0020usize, 0x0060, 0x0080, 0x00C0] {
        cpak[off..off + 32].copy_from_slice(&id_sec);
    }

    // Index table at page 1 (0x0100..0x0200) and backup at page 2 (0x0200..0x0300):
    // Entries 5..127 marked 0x0003 (free), entry 0 = checksum of entries 5..127.
    let mut idx_page = [0u8; 256];
    let mut csum = 0u8;
    let mut p = 5usize;
    while p < 128 {
        idx_page[p * 2] = 0x00;
        idx_page[p * 2 + 1] = 0x03;
        csum = csum.wrapping_add(0x03);
        p += 1;
    }
    idx_page[1] = csum;
    cpak[0x0100..0x0200].copy_from_slice(&idx_page);
    cpak[0x0200..0x0300].copy_from_slice(&idx_page);
}
