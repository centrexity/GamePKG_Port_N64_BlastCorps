// 100% Pure Rust N64 VR4300 CPU, COP0, COP1 (FPU), Memory Bus, and Frame Runner
// for statically compiled Blast Corps (USA) (Rev 1) on GamePKG native services.
// Zero Cargo dependencies, zero unsafe, zero runtime instruction decoding.

pub mod hw;
pub mod rdp;
pub mod rsp_audio;
pub mod rsp_gfx;

use hw::IoState;
use rdp::Rdp;
use rsp_audio::RspAudio;
use rsp_gfx::RspGfx;

pub const RDRAM_SIZE: usize = 8 * 1024 * 1024; // 8 MiB backing (4 MiB reported via osMemSize)
const RDRAM_SIZE_U32: u32 = RDRAM_SIZE as u32;
pub const CPU_HZ: u64 = 93_750_000;
pub const NTSC_FPS: u64 = 60;
pub const CYCLES_PER_FRAME: u64 = CPU_HZ / NTSC_FPS; // 1,562,500 cycles per 60 Hz frame

// Blast Corps (USA) (Rev 1) exact exception handler targets installed by libultra osInitialize:
//   init:    0x3C1A_8022 / 0x275A_1040 -> 0x8022_1040
//   hd_code: 0x3C1A_802E / 0x275A_BA70 -> 0x802D_BA70
const INIT_EXC_HANDLER: u32 = 0x8022_1040;
const HD_EXC_HANDLER: u32 = 0x802D_BA70;

pub struct N64Pad {
    pub buttons: u16, // N64 standard bit layout (bit 15=A, 14=B, 13=Z, 12=Start, 11=DU, 10=DD, 9=DL, 8=DR, 5=L, 4=R, 3=CU, 2=CD, 1=CL, 0=CR)
    pub stick_x: i8,  // -80..+80
    pub stick_y: i8,  // -80..+80 (up positive!)
}

impl N64Pad {
    pub const fn new() -> N64Pad {
        N64Pad {
            buttons: 0,
            stick_x: 0,
            stick_y: 0,
        }
    }
}

pub struct TlbEntry {
    pub page_mask: u32,
    pub entry_hi: u64,
    pub entry_lo0: u64,
    pub entry_lo1: u64,
}

impl TlbEntry {
    pub const fn new() -> TlbEntry {
        TlbEntry {
            page_mask: 0,
            entry_hi: 0,
            entry_lo0: 0,
            entry_lo1: 0,
        }
    }
}

pub struct N64 {
    // VR4300 CPU state
    pub r: [u64; 32],
    pub f: [u64; 32],
    pub lo: u64,
    pub hi: u64,
    pub pc: u32,
    pub fcr31: u32,
    pub cop0: [u64; 32],
    pub count_base_cycles: u64,
    pub count_base_val: u32,
    pub compare_event_cycle: u64,
    pub dp_event_cycle: u64,
    pub ll_bit: bool,
    pub tlb: [TlbEntry; 32],

    // Execution & event timing
    pub cycles: u64,
    pub next_event: u64,
    pub frame_start_cycles: u64,
    pub vi_intr_fired_this_frame: bool,
    pub total_frames: u64,
    pub irq_check: bool,
    pub halted: bool,
    pub uncompiled_pc: u32,
    pub uncompiled_hits: u64,
    pub dispatch_calls_last_frame: u64,
    pub gfx_tasks_last_frame: u32,
    pub aud_tasks_last_frame: u32,

    // Memory & ROM (fixed-size 8 MiB boxed array eliminates slice bounds checks on masked access)
    pub rdram: Box<[u8; RDRAM_SIZE]>,
    pub rom: Vec<u8>,

    // Hardware peripherals & HLE RSP/RDP
    pub hw: IoState,
    pub rsp_gfx: RspGfx,
    pub rdp: Rdp,
    pub rsp_audio: RspAudio,
}

impl N64 {
    pub fn new(rom: Vec<u8>, render_scale: u32) -> N64 {
        let mut rdram_vec = Vec::with_capacity(RDRAM_SIZE);
        rdram_vec.resize(RDRAM_SIZE, 0u8);
        let mut rdram: Box<[u8; RDRAM_SIZE]> = match rdram_vec.into_boxed_slice().try_into() {
            Ok(b) => b,
            Err(_) => loop {},
        };

        // Simulate N64 IPL3 (CIC-NUS-6102) boot copy:
        // Header boot address = 0x8021_ED00 -> physical 0x0021_ED00.
        // IPL3 copies 1 MiB from ROM offset 0x1000 to physical boot_addr.
        let boot_addr = if rom.len() >= 12 {
            u32::from_be_bytes([rom[8], rom[9], rom[10], rom[11]])
        } else {
            0x8021_ED00
        };
        let phys_boot = (boot_addr & 0x007F_FFFF) as usize;
        let copy_len = (1024 * 1024usize)
            .min(rom.len().saturating_sub(0x1000))
            .min(RDRAM_SIZE.saturating_sub(phys_boot));
        let mut ci = 0usize;
        while ci < copy_len {
            rdram[phys_boot + ci] = rom[0x1000 + ci];
            ci += 1;
        }

        // Standard N64 IPL3 OS globals at 0x8000_0300..0x8000_031C
        write_be32(&mut *rdram, 0x0300, 1); // osTvType = NTSC
        write_be32(&mut *rdram, 0x0304, 0); // osRomType = Cartridge
        write_be32(&mut *rdram, 0x0308, 0xB000_0000); // osRomBase
        write_be32(&mut *rdram, 0x030C, 0); // osResetType = Cold
        write_be32(&mut *rdram, 0x0310, 0x0000_003F); // osCicId = 6102
        write_be32(&mut *rdram, 0x0314, 0); // osVersion
        write_be32(&mut *rdram, 0x0318, 0x0040_0000); // osMemSize = 4 MiB
        write_be32(&mut *rdram, 0x031C, 0); // osAppNMIBuffer

        let mut r = [0u64; 32];
        // CIC-6102 post-IPL3 register state
        r[11] = 0xFFFF_FFFF_A400_0040;
        r[20] = 1; // NTSC
        r[22] = 0x3F; // CIC-6102 seed
        r[29] = 0xFFFF_FFFF_A400_1FF0;

        let mut cop0 = [0u64; 32];
        cop0[1] = 31; // Random
        cop0[12] = 0x3400_0000; // Status: CU0|CU1, FR=0, IE=0
        cop0[15] = 0x0000_0B22; // PRId: VR4300
        cop0[16] = 0x0006_E463; // Config

        let mut tlb = [
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
            TlbEntry::new(), TlbEntry::new(), TlbEntry::new(), TlbEntry::new(),
        ];
        let mut ti = 0usize;
        while ti < 32 {
            tlb[ti].entry_hi = 0x8000_0000;
            ti += 1;
        }

        let mut n = N64 {
            r,
            f: [0u64; 32],
            lo: 0,
            hi: 0,
            pc: boot_addr,
            fcr31: 0,
            cop0,
            count_base_cycles: 0,
            count_base_val: 0,
            compare_event_cycle: u64::MAX,
            dp_event_cycle: u64::MAX,
            ll_bit: false,
            tlb,
            cycles: 0,
            next_event: CYCLES_PER_FRAME,
            frame_start_cycles: 0,
            vi_intr_fired_this_frame: false,
            total_frames: 0,
            irq_check: false,
            halted: false,
            uncompiled_pc: 0,
            uncompiled_hits: 0,
            dispatch_calls_last_frame: 0,
            gfx_tasks_last_frame: 0,
            aud_tasks_last_frame: 0,
            rdram,
            rom,
            hw: IoState::new(),
            rsp_gfx: RspGfx::new(),
            rdp: Rdp::new(render_scale),
            rsp_audio: RspAudio::new(),
        };
        // Copy first 4 KiB of ROM boot header/IPL3 into SP DMEM as IPL3 leaves it
        if n.rom.len() >= 0x1000 {
            n.hw.sp_dmem[..0x1000].copy_from_slice(&n.rom[..0x1000]);
        }
        n
    }

    pub fn set_pad(&mut self, pad: N64Pad) {
        self.hw.pad = pad;
    }

    pub fn load_saves(&mut self, eeprom: Option<&[u8]>, cpak: Option<&[u8]>) {
        if let Some(ee) = eeprom {
            let n = ee.len().min(self.hw.eeprom.len());
            self.hw.eeprom[..n].copy_from_slice(&ee[..n]);
        }
        if let Some(cp) = cpak {
            let n = cp.len().min(self.hw.cpak.len());
            self.hw.cpak[..n].copy_from_slice(&cp[..n]);
        }
    }

    // -----------------------------------------------------------------------
    // Frame Execution & Interrupt Scheduling
    // -----------------------------------------------------------------------

    pub fn run_frame(&mut self) {
        if self.halted {
            return;
        }
        self.frame_start_cycles = self.cycles;
        self.vi_intr_fired_this_frame = false;
        self.rdp.tris_last_frame = 0;
        self.rdp.cmds_last_frame = 0;
        self.dispatch_calls_last_frame = 0;
        self.gfx_tasks_last_frame = 0;
        self.aud_tasks_last_frame = 0;
        self.hw.ai_pcm_out.clear();

        let frame_end = self.frame_start_cycles + CYCLES_PER_FRAME;
        let vi_line = (self.hw.vi_intr & 0x3FE) as u64;
        let vi_fire_cycle = if vi_line > 0 && vi_line < 525 {
            self.frame_start_cycles + (CYCLES_PER_FRAME * vi_line) / 525
        } else {
            self.frame_start_cycles + (CYCLES_PER_FRAME * 512) / 525
        };

        let mut iter_guard = 0u32;
        while self.cycles < frame_end && !self.halted {
            self.r[0] = 0;

            // 1. Check scheduled events
            if !self.vi_intr_fired_this_frame && self.cycles >= vi_fire_cycle {
                self.vi_intr_fired_this_frame = true;
                self.hw.mi_intr |= hw::MI_INTR_VI;
                self.update_mi_irq();
            }
            if self.cycles >= self.compare_event_cycle {
                self.cop0[13] |= 1 << 15; // IP7 (Timer compare)
                self.compare_event_cycle = u64::MAX;
            }
            if self.cycles >= self.dp_event_cycle {
                self.dp_event_cycle = u64::MAX;
                self.hw.mi_intr |= hw::MI_INTR_DP;
                self.update_mi_irq();
            }
            if self.hw.ai_advance(self.cycles, &*self.rdram) {
                self.update_mi_irq();
            }

            // 2. Deliver pending CPU interrupt if IE=1 && EXL=0 && ERL=0
            self.check_and_take_interrupt();

            // 3. Compute next_event wakeup boundary
            let mut next = frame_end;
            if !self.vi_intr_fired_this_frame && vi_fire_cycle < next {
                next = vi_fire_cycle;
            }
            if self.compare_event_cycle < next {
                next = self.compare_event_cycle;
            }
            if self.dp_event_cycle < next {
                next = self.dp_event_cycle;
            }
            if self.hw.ai_next_event < next {
                next = self.hw.ai_next_event;
            }
            self.next_event = next;

            // 4. Execute statically compiled VR4300 basic blocks continuously until next event or IRQ change!
            self.irq_check = false;
            while self.cycles < self.next_event && !self.irq_check && !self.halted {
                let prev_cycles = self.cycles;
                self.dispatch_calls_last_frame += 1;
                crate::recomp::dispatch(self);
                if self.cycles == prev_cycles {
                    self.cycles += 1;
                }
                iter_guard += 1;
                if iter_guard > 2_000_000 {
                    break;
                }
            }
            self.r[0] = 0;
            if iter_guard > 2_000_000 {
                break;
            }
        }

        // Flush any remaining AI audio due at frame end
        if self.hw.ai_advance(self.cycles, &*self.rdram) {
            self.update_mi_irq();
        }
        self.total_frames += 1;
    }
    pub fn update_mi_irq(&mut self) {
        if (self.hw.mi_intr & self.hw.mi_intr_mask) != 0 {
            self.cop0[13] |= 1 << 10; // IP2
        } else {
            self.cop0[13] &= !(1 << 10);
        }
    }
    fn check_and_take_interrupt(&mut self) {
        let status = self.cop0[12] as u32;
        if (status & 1) != 0 && (status & 6) == 0 {
            let cause = self.cop0[13] as u32;
            if (status & cause & 0xFF00) != 0 {
                self.take_exception(0, self.pc);
            }
        }
    }

    pub fn take_exception(&mut self, exc_code: u32, epc: u32) {
        let status = self.cop0[12] as u32;
        if (status & 2) == 0 {
            self.cop0[14] = epc as i32 as i64 as u64; // EPC
            self.cop0[13] &= !(1u64 << 31); // Clear BD
        }
        self.cop0[12] = (status | 2) as u64; // Set EXL
        let cause = (self.cop0[13] as u32 & !0x7C) | ((exc_code & 0x1F) << 2);
        self.cop0[13] = cause as u64;
        self.pc = 0x8000_0180;
    }

    // Dispatch exception vector preambles (`0x8000_0000..0x8000_0180`) installed by libultra
    // `osInitialize` without any runtime opcode decoding.
    pub fn dispatch_exception_vector(&mut self, v_pc: u32) {
        let off = (v_pc & 0x1FF) as usize;
        let w0 = read_be32(&*self.rdram, off);
        let w1 = read_be32(&*self.rdram, off + 4);
        let target = if w0 == 0x3C1A_802E && w1 == 0x275A_BA70 {
            HD_EXC_HANDLER
        } else if w0 == 0x3C1A_8022 && w1 == 0x275A_1040 {
            INIT_EXC_HANDLER
        } else if w0 == 0x3C1A_8022 {
            INIT_EXC_HANDLER
        } else if w0 == 0x3C1A_802E {
            HD_EXC_HANDLER
        } else {
            self.on_uncompiled();
            return;
        };
        // Preamble sets $k0 (r[26]) = handler target before jumping
        self.r[26] = target as i32 as i64 as u64;
        self.pc = target;
    }

    pub fn on_syscall(&mut self, pc: u32) {
        self.take_exception(8, pc);
    }

    pub fn on_break(&mut self, pc: u32) {
        self.take_exception(9, pc);
    }

    pub fn on_trap(&mut self, pc: u32) {
        self.take_exception(13, pc);
    }

    pub fn on_uncompiled(&mut self) {
        self.uncompiled_pc = self.pc;
        self.uncompiled_hits += 1;
        self.halted = true;
    }

    // -----------------------------------------------------------------------
    // COP0 Operations
    // -----------------------------------------------------------------------
    fn current_count(&self, cyc: u64) -> u32 {
        let delta = cyc.saturating_sub(self.count_base_cycles) >> 1;
        self.count_base_val.wrapping_add(delta as u32)
    }
    fn reschedule_compare(&mut self, cyc: u64) {
        let cur = self.current_count(cyc);
        let cmp = self.cop0[11] as u32;
        let diff = cmp.wrapping_sub(cur) as u64;
        let ticks = if diff == 0 { 1u64 << 32 } else { diff };
        self.compare_event_cycle = cyc.saturating_add(ticks << 1);
    }
    pub fn cop0_r32(&self, rd: usize, cyc: u64) -> u64 {
        let v = match rd {
            1 => {
                let wired = (self.cop0[6] as u32) & 31;
                let span = 32u32.saturating_sub(wired).max(1);
                wired + ((cyc as u32) % span)
            }
            9 => self.current_count(cyc),
            _ => self.cop0[rd & 31] as u32,
        };
        v as i32 as i64 as u64
    }
    pub fn cop0_r64(&self, rd: usize, cyc: u64) -> u64 {
        if rd == 9 {
            self.current_count(cyc) as u64
        } else {
            self.cop0[rd & 31]
        }
    }
    pub fn cop0_w32(&mut self, rd: usize, val: u32, cyc: u64) {
        match rd {
            9 => {
                self.count_base_val = val;
                self.count_base_cycles = cyc;
                self.cop0[9] = val as u64;
                if self.compare_event_cycle != u64::MAX {
                    self.reschedule_compare(cyc);
                }
            }
            11 => {
                self.cop0[11] = val as u64;
                self.cop0[13] &= !(1 << 15); // Writing Compare clears IP7
                self.reschedule_compare(cyc);
                self.irq_check = true;
            }
            12 => {
                self.cop0[12] = val as u64;
                self.irq_check = true;
            }
            13 => {
                // Only software interrupt bits IP0/IP1 (bits 8..9) are writable
                let mask = 0x300u64;
                self.cop0[13] = (self.cop0[13] & !mask) | ((val as u64) & mask);
                self.irq_check = true;
            }
            _ => {
                self.cop0[rd & 31] = val as i32 as i64 as u64;
            }
        }
    }
    pub fn cop0_w64(&mut self, rd: usize, val: u64, cyc: u64) {
        if rd == 9 || rd == 11 || rd == 12 || rd == 13 {
            self.cop0_w32(rd, val as u32, cyc);
        } else {
            self.cop0[rd & 31] = val;
        }
    }

    pub fn cop0_tlb(&mut self, fn_code: u32) {
        match fn_code {
            1 => {
                // TLBR
                let idx = (self.cop0[0] as usize) & 31;
                self.cop0[5] = self.tlb[idx].page_mask as u64;
                self.cop0[10] = self.tlb[idx].entry_hi;
                self.cop0[2] = self.tlb[idx].entry_lo0;
                self.cop0[3] = self.tlb[idx].entry_lo1;
            }
            2 => {
                // TLBWI
                let idx = (self.cop0[0] as usize) & 31;
                self.tlb[idx].page_mask = self.cop0[5] as u32;
                self.tlb[idx].entry_hi = self.cop0[10];
                self.tlb[idx].entry_lo0 = self.cop0[2];
                self.tlb[idx].entry_lo1 = self.cop0[3];
            }
            6 => {
                // TLBWR
                let idx = (self.cycles as usize) & 31;
                self.tlb[idx].page_mask = self.cop0[5] as u32;
                self.tlb[idx].entry_hi = self.cop0[10];
                self.tlb[idx].entry_lo0 = self.cop0[2];
                self.tlb[idx].entry_lo1 = self.cop0[3];
            }
            8 => {
                // TLBP
                let target_vpn = self.cop0[10] & !0x1FFF;
                let mut found: u32 = 0x8000_0000;
                let mut i = 0usize;
                while i < 32 {
                    if (self.tlb[i].entry_hi & !0x1FFF) == target_vpn {
                        found = i as u32;
                        break;
                    }
                    i += 1;
                }
                self.cop0[0] = found as u64;
            }
            _ => {}
        }
    }
    pub fn cop0_eret(&mut self) {
        let status = self.cop0[12] as u32;
        if (status & 4) != 0 {
            self.pc = self.cop0[30] as u32; // ErrorEPC
            self.cop0[12] = (status & !4) as u64;
        } else {
            self.pc = self.cop0[14] as u32; // EPC
            self.cop0[12] = (status & !2) as u64; // Clear EXL
        }
        self.ll_bit = false;
        self.irq_check = true;
    }

    // -----------------------------------------------------------------------
    // Multiply / Divide Helpers
    // -----------------------------------------------------------------------
    pub fn mult(&mut self, a: i32, b: i32) {
        let prod = (a as i64).wrapping_mul(b as i64);
        self.lo = (prod as i32) as i64 as u64;
        self.hi = ((prod >> 32) as i32) as i64 as u64;
    }
    pub fn multu(&mut self, a: u32, b: u32) {
        let prod = (a as u64).wrapping_mul(b as u64);
        self.lo = (prod as i32) as i64 as u64;
        self.hi = ((prod >> 32) as i32) as i64 as u64;
    }
    pub fn div(&mut self, a: i32, b: i32) {
        if b == 0 {
            self.lo = if a < 0 { 1 } else { u64::MAX };
            self.hi = a as i64 as u64;
        } else if a == i32::MIN && b == -1 {
            self.lo = i32::MIN as i64 as u64;
            self.hi = 0;
        } else {
            self.lo = (a / b) as i64 as u64;
            self.hi = (a % b) as i64 as u64;
        }
    }
    pub fn divu(&mut self, a: u32, b: u32) {
        if b == 0 {
            self.lo = u64::MAX;
            self.hi = (a as i32) as i64 as u64;
        } else {
            self.lo = ((a / b) as i32) as i64 as u64;
            self.hi = ((a % b) as i32) as i64 as u64;
        }
    }
    pub fn dmult(&mut self, a: i64, b: i64) {
        let prod = (a as i128).wrapping_mul(b as i128);
        self.lo = prod as u64;
        self.hi = (prod >> 64) as u64;
    }
    pub fn dmultu(&mut self, a: u64, b: u64) {
        let prod = (a as u128).wrapping_mul(b as u128);
        self.lo = prod as u64;
        self.hi = (prod >> 64) as u64;
    }
    pub fn ddiv(&mut self, a: i64, b: i64) {
        if b == 0 {
            self.lo = if a < 0 { 1 } else { u64::MAX };
            self.hi = a as u64;
        } else if a == i64::MIN && b == -1 {
            self.lo = i64::MIN as u64;
            self.hi = 0;
        } else {
            self.lo = (a / b) as u64;
            self.hi = (a % b) as u64;
        }
    }
    pub fn ddivu(&mut self, a: u64, b: u64) {
        if b == 0 {
            self.lo = u64::MAX;
            self.hi = a;
        } else {
            self.lo = a / b;
            self.hi = a % b;
        }
    }

    // -----------------------------------------------------------------------
    // COP1 (FPU) Operations ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â exact VR4300 FR=0 & FR=1 semantics
    // -----------------------------------------------------------------------
    fn fr_mode(&self) -> bool {
        (self.cop0[12] & (1 << 26)) != 0
    }
    pub fn fpu_cond(&self) -> bool {
        (self.fcr31 & (1 << 23)) != 0
    }
    fn fpu_r32_bits(&self, r: usize) -> u32 {
        if self.fr_mode() {
            self.f[r] as u32
        } else {
            let e = r & !1;
            if (r & 1) == 0 {
                self.f[e] as u32
            } else {
                (self.f[e] >> 32) as u32
            }
        }
    }
    fn fpu_w32_bits(&mut self, r: usize, v: u32) {
        if self.fr_mode() {
            self.f[r] = v as u64;
        } else {
            let e = r & !1;
            if (r & 1) == 0 {
                self.f[e] = (self.f[e] & 0xFFFF_FFFF_0000_0000) | (v as u64);
            } else {
                self.f[e] = (self.f[e] & 0x0000_0000_FFFF_FFFF) | ((v as u64) << 32);
            }
        }
    }
    fn fpu_r64_bits(&self, r: usize) -> u64 {
        if self.fr_mode() {
            self.f[r]
        } else {
            self.f[r & !1]
        }
    }
    fn fpu_w64_bits(&mut self, r: usize, v: u64) {
        if self.fr_mode() {
            self.f[r] = v;
        } else {
            self.f[r & !1] = v;
        }
    }
    pub fn fpu_mfc1(&self, fsrc: usize) -> u64 {
        self.fpu_r32_bits(fsrc) as i32 as i64 as u64
    }
    pub fn fpu_dmfc1(&self, fsrc: usize) -> u64 {
        self.fpu_r64_bits(fsrc)
    }
    pub fn fpu_cfc1(&self, fsrc: usize) -> u64 {
        let v = if fsrc == 0 {
            0x0000_0B00u32
        } else if fsrc == 31 {
            self.fcr31
        } else {
            0
        };
        v as i32 as i64 as u64
    }
    pub fn fpu_mtc1(&mut self, fsrc: usize, v: u32) {
        self.fpu_w32_bits(fsrc, v);
    }
    pub fn fpu_dmtc1(&mut self, fsrc: usize, v: u64) {
        self.fpu_w64_bits(fsrc, v);
    }
    pub fn fpu_ctc1(&mut self, fsrc: usize, v: u32) {
        if fsrc == 31 {
            self.fcr31 = v & 0x0183_FFFF;
        }
    }
    pub fn fpu_lwc1(&mut self, ft: usize, addr: u32) {
        let v = self.r32(addr);
        self.fpu_w32_bits(ft, v);
    }
    pub fn fpu_ldc1(&mut self, ft: usize, addr: u32) {
        let v = self.r64(addr);
        self.fpu_w64_bits(ft, v);
    }
    pub fn fpu_swc1(&mut self, ft: usize, addr: u32) {
        let v = self.fpu_r32_bits(ft);
        self.w32(addr, v);
    }
    pub fn fpu_sdc1(&mut self, ft: usize, addr: u32) {
        let v = self.fpu_r64_bits(ft);
        self.w64(addr, v);
    }
    fn round_f64(&self, v: f64) -> f64 {
        match self.fcr31 & 3 {
            0 => v.round_ties_even(),
            1 => v.trunc(),
            2 => v.ceil(),
            _ => v.floor(),
        }
    }
    fn to_i32_checked(v: f64) -> u32 {
        if v.is_nan() || v >= 2147483648.0 || v < -2147483648.0 {
            0x7FFF_FFFF
        } else {
            (v as i32) as u32
        }
    }
    fn to_i64_checked(v: f64) -> u64 {
        if v.is_nan() || v >= 9223372036854775808.0 || v < -9223372036854775808.0 {
            0x7FFF_FFFF_FFFF_FFFF
        } else {
            (v as i64) as u64
        }
    }
    fn f32_from_u32(v: u32) -> f32 {
        f32::from_le_bytes(u32::to_le_bytes(v))
    }
    fn f32_to_u32(v: f32) -> u32 {
        u32::from_le_bytes(f32::to_le_bytes(v))
    }
    fn f64_from_u64(v: u64) -> f64 {
        f64::from_le_bytes(u64::to_le_bytes(v))
    }
    fn f64_to_u64(v: f64) -> u64 {
        u64::from_le_bytes(f64::to_le_bytes(v))
    }

    pub fn fpu_s(&mut self, fn_code: u32, fd: usize, fsrc: usize, ft: usize) {
        let a = Self::f32_from_u32(self.fpu_r32_bits(fsrc));
        if fn_code >= 48 {
            let b = Self::f32_from_u32(self.fpu_r32_bits(ft));
            let cond = if a.is_nan() || b.is_nan() {
                (fn_code & 1) != 0
            } else {
                ((fn_code & 2) != 0 && a == b) || ((fn_code & 4) != 0 && a < b)
            };
            if cond {
                self.fcr31 |= 1 << 23;
            } else {
                self.fcr31 &= !(1 << 23);
            }
            return;
        }
        match fn_code {
            0 => {
                let b = Self::f32_from_u32(self.fpu_r32_bits(ft));
                self.fpu_w32_bits(fd, Self::f32_to_u32(a + b));
            }
            1 => {
                let b = Self::f32_from_u32(self.fpu_r32_bits(ft));
                self.fpu_w32_bits(fd, Self::f32_to_u32(a - b));
            }
            2 => {
                let b = Self::f32_from_u32(self.fpu_r32_bits(ft));
                self.fpu_w32_bits(fd, Self::f32_to_u32(a * b));
            }
            3 => {
                let b = Self::f32_from_u32(self.fpu_r32_bits(ft));
                self.fpu_w32_bits(fd, Self::f32_to_u32(a / b));
            }
            4 => self.fpu_w32_bits(fd, Self::f32_to_u32(a.sqrt())),
            5 => self.fpu_w32_bits(fd, Self::f32_to_u32(a.abs())),
            6 => self.fpu_w32_bits(fd, Self::f32_to_u32(a)),
            7 => self.fpu_w32_bits(fd, Self::f32_to_u32(-a)),
            8 => self.fpu_w64_bits(fd, Self::to_i64_checked((a as f64).round_ties_even())),
            9 => self.fpu_w64_bits(fd, Self::to_i64_checked((a as f64).trunc())),
            10 => self.fpu_w64_bits(fd, Self::to_i64_checked((a as f64).ceil())),
            11 => self.fpu_w64_bits(fd, Self::to_i64_checked((a as f64).floor())),
            12 => self.fpu_w32_bits(fd, Self::to_i32_checked((a as f64).round_ties_even())),
            13 => self.fpu_w32_bits(fd, Self::to_i32_checked((a as f64).trunc())),
            14 => self.fpu_w32_bits(fd, Self::to_i32_checked((a as f64).ceil())),
            15 => self.fpu_w32_bits(fd, Self::to_i32_checked((a as f64).floor())),
            33 => self.fpu_w64_bits(fd, Self::f64_to_u64(a as f64)),
            36 => {
                let r = self.round_f64(a as f64);
                self.fpu_w32_bits(fd, Self::to_i32_checked(r));
            }
            37 => {
                let r = self.round_f64(a as f64);
                self.fpu_w64_bits(fd, Self::to_i64_checked(r));
            }
            _ => {}
        }
    }
    pub fn fpu_d(&mut self, fn_code: u32, fd: usize, fsrc: usize, ft: usize) {
        let a = Self::f64_from_u64(self.fpu_r64_bits(fsrc));
        if fn_code >= 48 {
            let b = Self::f64_from_u64(self.fpu_r64_bits(ft));
            let cond = if a.is_nan() || b.is_nan() {
                (fn_code & 1) != 0
            } else {
                ((fn_code & 2) != 0 && a == b) || ((fn_code & 4) != 0 && a < b)
            };
            if cond {
                self.fcr31 |= 1 << 23;
            } else {
                self.fcr31 &= !(1 << 23);
            }
            return;
        }
        match fn_code {
            0 => {
                let b = Self::f64_from_u64(self.fpu_r64_bits(ft));
                self.fpu_w64_bits(fd, Self::f64_to_u64(a + b));
            }
            1 => {
                let b = Self::f64_from_u64(self.fpu_r64_bits(ft));
                self.fpu_w64_bits(fd, Self::f64_to_u64(a - b));
            }
            2 => {
                let b = Self::f64_from_u64(self.fpu_r64_bits(ft));
                self.fpu_w64_bits(fd, Self::f64_to_u64(a * b));
            }
            3 => {
                let b = Self::f64_from_u64(self.fpu_r64_bits(ft));
                self.fpu_w64_bits(fd, Self::f64_to_u64(a / b));
            }
            4 => self.fpu_w64_bits(fd, Self::f64_to_u64(a.sqrt())),
            5 => self.fpu_w64_bits(fd, Self::f64_to_u64(a.abs())),
            6 => self.fpu_w64_bits(fd, Self::f64_to_u64(a)),
            7 => self.fpu_w64_bits(fd, Self::f64_to_u64(-a)),
            8 => self.fpu_w64_bits(fd, Self::to_i64_checked(a.round_ties_even())),
            9 => self.fpu_w64_bits(fd, Self::to_i64_checked(a.trunc())),
            10 => self.fpu_w64_bits(fd, Self::to_i64_checked(a.ceil())),
            11 => self.fpu_w64_bits(fd, Self::to_i64_checked(a.floor())),
            12 => self.fpu_w32_bits(fd, Self::to_i32_checked(a.round_ties_even())),
            13 => self.fpu_w32_bits(fd, Self::to_i32_checked(a.trunc())),
            14 => self.fpu_w32_bits(fd, Self::to_i32_checked(a.ceil())),
            15 => self.fpu_w32_bits(fd, Self::to_i32_checked(a.floor())),
            32 => self.fpu_w32_bits(fd, Self::f32_to_u32(a as f32)),
            36 => {
                let r = self.round_f64(a);
                self.fpu_w32_bits(fd, Self::to_i32_checked(r));
            }
            37 => {
                let r = self.round_f64(a);
                self.fpu_w64_bits(fd, Self::to_i64_checked(r));
            }
            _ => {}
        }
    }
    pub fn fpu_w(&mut self, fn_code: u32, fd: usize, fsrc: usize) {
        let a = self.fpu_r32_bits(fsrc) as i32;
        match fn_code {
            32 => self.fpu_w32_bits(fd, Self::f32_to_u32(a as f32)),
            33 => self.fpu_w64_bits(fd, Self::f64_to_u64(a as f64)),
            _ => {}
        }
    }
    pub fn fpu_l(&mut self, fn_code: u32, fd: usize, fsrc: usize) {
        let a = self.fpu_r64_bits(fsrc) as i64;
        match fn_code {
            32 => self.fpu_w32_bits(fd, Self::f32_to_u32(a as f32)),
            33 => self.fpu_w64_bits(fd, Self::f64_to_u64(a as f64)),
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Memory Bus (Big-Endian N64 Physical & KSEG0/KSEG1)
    // -----------------------------------------------------------------------
    fn virt_to_phys(&self, va: u32) -> u32 {
        if va >= 0x8000_0000 && va < 0xC000_0000 {
            va & 0x1FFF_FFFF
        } else {
            // Check TLB if user/KSEG2 address
            let mut i = 0usize;
            while i < 32 {
                let entry = &self.tlb[i];
                let mask = entry.page_mask | 0x1FFF;
                let vpn_mask = !(mask as u64);
                let va64 = va as i32 as i64 as u64;
                if (entry.entry_hi & vpn_mask) == (va64 & vpn_mask) {
                    let odd_bit = ((mask >> 1) + 1) as u32;
                    let lo = if (va & odd_bit) != 0 { entry.entry_lo1 } else { entry.entry_lo0 };
                    if (lo & 2) != 0 {
                        let pfn = ((lo >> 6) & 0xFFFFF) as u32;
                        let off_mask = mask >> 1;
                        return (pfn << 12) | (va & off_mask);
                    }
                }
                i += 1;
            }
            va & 0x1FFF_FFFF
        }
    }
    pub fn r8(&self, va: u32) -> u8 {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            return self.rdram[(off & 0x007F_FFFF) as usize];
        }
        let pa = self.virt_to_phys(va);
        if pa < RDRAM_SIZE_U32 {
            return self.rdram[(pa & 0x007F_FFFF) as usize];
        }
        let w = self.read_mmio32(pa & !3);
        let shift = (3 - (pa & 3)) * 8;
        ((w >> shift) & 0xFF) as u8
    }
    pub fn r16(&self, va: u32) -> u16 {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFFE) as usize;
            return u16::from_be_bytes([self.rdram[p], self.rdram[p + 1]]);
        }
        let pa = self.virt_to_phys(va) & !1;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFFE) as usize;
            return u16::from_be_bytes([self.rdram[p], self.rdram[p + 1]]);
        }
        let w = self.read_mmio32(pa & !3);
        if (pa & 2) == 0 {
            (w >> 16) as u16
        } else {
            w as u16
        }
    }
    pub fn r32(&self, va: u32) -> u32 {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFFC) as usize;
            return u32::from_be_bytes([
                self.rdram[p],
                self.rdram[p + 1],
                self.rdram[p + 2],
                self.rdram[p + 3],
            ]);
        }
        let pa = self.virt_to_phys(va) & !3;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFFC) as usize;
            return u32::from_be_bytes([
                self.rdram[p],
                self.rdram[p + 1],
                self.rdram[p + 2],
                self.rdram[p + 3],
            ]);
        }
        self.read_mmio32(pa)
    }
    pub fn r64(&self, va: u32) -> u64 {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFF8) as usize;
            return u64::from_be_bytes([
                self.rdram[p],
                self.rdram[p + 1],
                self.rdram[p + 2],
                self.rdram[p + 3],
                self.rdram[p + 4],
                self.rdram[p + 5],
                self.rdram[p + 6],
                self.rdram[p + 7],
            ]);
        }
        let pa = self.virt_to_phys(va) & !7;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFF8) as usize;
            return u64::from_be_bytes([
                self.rdram[p],
                self.rdram[p + 1],
                self.rdram[p + 2],
                self.rdram[p + 3],
                self.rdram[p + 4],
                self.rdram[p + 5],
                self.rdram[p + 6],
                self.rdram[p + 7],
            ]);
        }
        let hi = self.read_mmio32(pa) as u64;
        let lo = self.read_mmio32(pa.wrapping_add(4)) as u64;
        (hi << 32) | lo
    }
    pub fn w8(&mut self, va: u32, v: u8) {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            self.rdram[(off & 0x007F_FFFF) as usize] = v;
            return;
        }
        let pa = self.virt_to_phys(va);
        if pa < RDRAM_SIZE_U32 {
            self.rdram[(pa & 0x007F_FFFF) as usize] = v;
            return;
        }
        if pa >= 0x1FC0_07C0 && pa < 0x1FC0_0800 {
            self.hw.pif_ram[(pa - 0x1FC0_07C0) as usize] = v;
            return;
        }
        if pa >= 0x0400_0000 && pa < 0x0400_1000 {
            self.hw.sp_dmem[(pa - 0x0400_0000) as usize] = v;
            return;
        }
        if pa >= 0x0400_1000 && pa < 0x0400_2000 {
            self.hw.sp_imem[(pa - 0x0400_1000) as usize] = v;
            return;
        }
        let shift = (3 - (pa & 3)) * 8;
        self.write_mmio32(pa & !3, (v as u32) << shift);
    }
    pub fn w16(&mut self, va: u32, v: u16) {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFFE) as usize;
            let b = u16::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            return;
        }
        let pa = self.virt_to_phys(va) & !1;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFFE) as usize;
            let b = u16::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            return;
        }
        if pa >= 0x0400_0000 && pa + 1 < 0x0400_1000 {
            let p = (pa - 0x0400_0000) as usize;
            let b = u16::to_be_bytes(v);
            self.hw.sp_dmem[p] = b[0];
            self.hw.sp_dmem[p + 1] = b[1];
            return;
        }
        if pa >= 0x0400_1000 && pa + 1 < 0x0400_2000 {
            let p = (pa - 0x0400_1000) as usize;
            let b = u16::to_be_bytes(v);
            self.hw.sp_imem[p] = b[0];
            self.hw.sp_imem[p + 1] = b[1];
            return;
        }
        let shift = if (pa & 2) == 0 { 16 } else { 0 };
        self.write_mmio32(pa & !3, (v as u32) << shift);
    }
    pub fn w32(&mut self, va: u32, v: u32) {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFFC) as usize;
            let b = u32::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            self.rdram[p + 2] = b[2];
            self.rdram[p + 3] = b[3];
            return;
        }
        let pa = self.virt_to_phys(va) & !3;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFFC) as usize;
            let b = u32::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            self.rdram[p + 2] = b[2];
            self.rdram[p + 3] = b[3];
            return;
        }
        self.write_mmio32(pa, v);
    }
    pub fn w64(&mut self, va: u32, v: u64) {
        let off = va.wrapping_sub(0x8000_0000);
        if off < RDRAM_SIZE_U32 {
            let p = (off & 0x007F_FFF8) as usize;
            let b = u64::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            self.rdram[p + 2] = b[2];
            self.rdram[p + 3] = b[3];
            self.rdram[p + 4] = b[4];
            self.rdram[p + 5] = b[5];
            self.rdram[p + 6] = b[6];
            self.rdram[p + 7] = b[7];
            return;
        }
        let pa = self.virt_to_phys(va) & !7;
        if pa < RDRAM_SIZE_U32 {
            let p = (pa & 0x007F_FFF8) as usize;
            let b = u64::to_be_bytes(v);
            self.rdram[p] = b[0];
            self.rdram[p + 1] = b[1];
            self.rdram[p + 2] = b[2];
            self.rdram[p + 3] = b[3];
            self.rdram[p + 4] = b[4];
            self.rdram[p + 5] = b[5];
            self.rdram[p + 6] = b[6];
            self.rdram[p + 7] = b[7];
            return;
        }
        self.write_mmio32(pa, (v >> 32) as u32);
        self.write_mmio32(pa.wrapping_add(4), v as u32);
    }

    // Unaligned big-endian loads & stores (MIPS III)
    pub fn lwl(&self, rt: u64, va: u32) -> u64 {
        let aligned = va & !3;
        let shift = (va & 3) * 8;
        let mem = self.r32(aligned);
        let mask = !0u32 << shift;
        let res = (mem << shift) | ((rt as u32) & !mask);
        res as i32 as i64 as u64
    }
    pub fn lwr(&self, rt: u64, va: u32) -> u64 {
        let aligned = va & !3;
        let shift = (3 - (va & 3)) * 8;
        let mem = self.r32(aligned);
        let mask = !0u32 >> shift;
        let res = (mem >> shift) | ((rt as u32) & !mask);
        res as i32 as i64 as u64
    }
    pub fn swl(&mut self, va: u32, val: u32) {
        let aligned = va & !3;
        let shift = (va & 3) * 8;
        let old = self.r32(aligned);
        let mask = !0u32 >> shift;
        self.w32(aligned, (val >> shift) | (old & !mask));
    }
    pub fn swr(&mut self, va: u32, val: u32) {
        let aligned = va & !3;
        let shift = (3 - (va & 3)) * 8;
        let old = self.r32(aligned);
        let mask = !0u32 << shift;
        self.w32(aligned, (val << shift) | (old & !mask));
    }
    pub fn ldl(&self, rt: u64, va: u32) -> u64 {
        let aligned = va & !7;
        let shift = (va & 7) * 8;
        let mem = self.r64(aligned);
        let mask = !0u64 << shift;
        (mem << shift) | (rt & !mask)
    }
    pub fn ldr(&self, rt: u64, va: u32) -> u64 {
        let aligned = va & !7;
        let shift = (7 - (va & 7)) * 8;
        let mem = self.r64(aligned);
        let mask = !0u64 >> shift;
        (mem >> shift) | (rt & !mask)
    }
    pub fn sdl(&mut self, va: u32, val: u64) {
        let aligned = va & !7;
        let shift = (va & 7) * 8;
        let old = self.r64(aligned);
        let mask = !0u64 >> shift;
        self.w64(aligned, (val >> shift) | (old & !mask));
    }
    pub fn sdr(&mut self, va: u32, val: u64) {
        let aligned = va & !7;
        let shift = (7 - (va & 7)) * 8;
        let old = self.r64(aligned);
        let mask = !0u64 << shift;
        self.w64(aligned, (val << shift) | (old & !mask));
    }
    pub fn ll(&mut self, va: u32) -> u64 {
        self.ll_bit = true;
        self.r32(va) as i32 as i64 as u64
    }
    pub fn lld(&mut self, va: u32) -> u64 {
        self.ll_bit = true;
        self.r64(va)
    }
    pub fn sc(&mut self, va: u32, val: u32) -> u64 {
        if self.ll_bit {
            self.w32(va, val);
            self.ll_bit = false;
            1
        } else {
            0
        }
    }
    pub fn scd(&mut self, va: u32, val: u64) -> u64 {
        if self.ll_bit {
            self.w64(va, val);
            self.ll_bit = false;
            1
        } else {
            0
        }
    }

    // -----------------------------------------------------------------------
    // MMIO Dispatch (delegates to io.rs + HLE RSP/RDP)
    // -----------------------------------------------------------------------

    fn read_mmio32(&self, pa: u32) -> u32 {
        let cur_line = (((self.cycles.saturating_sub(self.frame_start_cycles)) * 525)
            / CYCLES_PER_FRAME) as u32;
        self.hw.read32(pa, &self.rom, self.cycles, cur_line & 0x3FE)
    }

    fn write_mmio32(&mut self, pa: u32, val: u32) {
        let sp_started = self.hw.write32(pa, val, &mut *self.rdram, &self.rom, self.cycles);
        if sp_started {
            self.execute_rsp_task();
        }
        self.update_mi_irq();
        self.irq_check = true;
    }

    fn execute_rsp_task(&mut self) {
        // OSTask sits at DMEM 0x0FC0..0x1000 (16 big-endian u32s)
        let task_type = read_be32(&self.hw.sp_dmem, 0x0FC0);
        let data_ptr = read_be32(&self.hw.sp_dmem, 0x0FF0);
        let data_size = read_be32(&self.hw.sp_dmem, 0x0FF4);

        match task_type {
            1 => {
                // M_GFXTASK (Fast3D 2.0D)
                let prev_tris = self.rdp.tris_last_frame;
                let prev_cmds = self.rdp.cmds_last_frame;
                self.gfx_tasks_last_frame += 1;
                self.rsp_gfx.run_task(
                    data_ptr,
                    data_size,
                    &mut *self.rdram,
                    &mut self.rdp,
                );
                let task_tris = (self.rdp.tris_last_frame - prev_tris) as u64;
                let task_cmds = (self.rdp.cmds_last_frame - prev_cmds) as u64;
                // Mark SP halted + broke + task done (SIG2) so audio tasks never need GFX yield
                self.hw.sp_status |= hw::SP_STATUS_HALT | hw::SP_STATUS_BROKE | hw::SP_STATUS_SIG2;
                self.hw.sp_status &= !hw::SP_STATUS_SIG1; // not yielded
                if (self.hw.sp_status & hw::SP_STATUS_INTR_BREAK) != 0 {
                    self.hw.mi_intr |= hw::MI_INTR_SP;
                }
                // Schedule realistic RDP completion latency (~11..14 ms for full-screen tasks,
                // ~1.3 ms for tiny offscreen shadow tasks) so each 60 Hz VI field (16.67 ms)
                // renders 1 full scene + shadow without dropping frames or wasting host CPU on
                // duplicate backbuffer overwrites inside the same VI interval.
                let dp_cycles = if task_tris < 40 && task_cmds < 4 {
                    120_000u64
                } else {
                    (1_050_000 + task_tris * 250 + task_cmds * 1_500).max(1_080_000).min(1_360_000)
                };
                self.dp_event_cycle = self.cycles.saturating_add(dp_cycles);
                if self.dp_event_cycle < self.next_event {
                    self.next_event = self.dp_event_cycle;
                }
            }
            2 => {
                // M_AUDTASK (aspMain ABI1)
                self.aud_tasks_last_frame += 1;
                self.rsp_audio.run_task(
                    data_ptr,
                    data_size,
                    &mut *self.rdram,
                );
                self.hw.sp_status |= hw::SP_STATUS_HALT | hw::SP_STATUS_BROKE | hw::SP_STATUS_SIG2;
                self.hw.sp_status &= !hw::SP_STATUS_SIG1;
                if (self.hw.sp_status & hw::SP_STATUS_INTR_BREAK) != 0 {
                    self.hw.mi_intr |= hw::MI_INTR_SP;
                }
            }
            _ => {
                self.hw.sp_status |= hw::SP_STATUS_HALT | hw::SP_STATUS_BROKE;
                if (self.hw.sp_status & hw::SP_STATUS_INTR_BREAK) != 0 {
                    self.hw.mi_intr |= hw::MI_INTR_SP;
                }
            }
        }
    }
}
pub fn read_be32(buf: &[u8], off: usize) -> u32 {
    if off + 4 <= buf.len() {
        u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
    } else {
        0
    }
}
pub fn write_be32(buf: &mut [u8], off: usize, v: u32) {
    if off + 4 <= buf.len() {
        let b = u32::to_be_bytes(v);
        buf[off] = b[0];
        buf[off + 1] = b[1];
        buf[off + 2] = b[2];
        buf[off + 3] = b[3];
    }
}
