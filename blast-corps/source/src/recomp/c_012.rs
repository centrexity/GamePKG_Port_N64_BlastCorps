// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801FEF6C {
            if v_pc < 0x801FE7F0 {
                if v_pc < 0x801FE404 {
                    if v_pc < 0x801FE1F8 {
                        if v_pc >= 0x801FE008 && v_pc <= 0x801FE09C { f_801fe008(n); }
                        else                         if v_pc >= 0x801FE0A4 && v_pc <= 0x801FE12C { f_801fe0a4(n); }
                        else                         if v_pc >= 0x801FE150 && v_pc <= 0x801FE1E4 { f_801fe150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FE1F8 && v_pc <= 0x801FE224 { f_801fe1f8(n); }
                        else                         if v_pc >= 0x801FE238 && v_pc <= 0x801FE2B8 { f_801fe238(n); }
                        else                         if v_pc >= 0x801FE2E0 && v_pc <= 0x801FE2E0 { f_801fe2e0(n); }
                        else                         if v_pc >= 0x801FE360 && v_pc <= 0x801FE3E0 { f_801fe360(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FE5D0 {
                        if v_pc >= 0x801FE404 && v_pc <= 0x801FE460 { f_801fe404(n); }
                        else                         if v_pc >= 0x801FE484 && v_pc <= 0x801FE4E0 { f_801fe484(n); }
                        else                         if v_pc >= 0x801FE504 && v_pc <= 0x801FE560 { f_801fe504(n); }
                        else                         if v_pc >= 0x801FE584 && v_pc <= 0x801FE584 { f_801fe584(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FE5D0 && v_pc <= 0x801FE5D0 { f_801fe5d0(n); }
                        else                         if v_pc >= 0x801FE650 && v_pc <= 0x801FE650 { f_801fe650(n); }
                        else                         if v_pc >= 0x801FE6D0 && v_pc <= 0x801FE750 { f_801fe6d0(n); }
                        else                         if v_pc >= 0x801FE760 && v_pc <= 0x801FE7E4 { f_801fe760(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FEB6C {
                    if v_pc < 0x801FE958 {
                        if v_pc >= 0x801FE7F0 && v_pc <= 0x801FE868 { f_801fe7f0(n); }
                        else                         if v_pc >= 0x801FE870 && v_pc <= 0x801FE8CC { f_801fe870(n); }
                        else                         if v_pc >= 0x801FE8D4 && v_pc <= 0x801FE950 { f_801fe8d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FE958 && v_pc <= 0x801FE9BC { f_801fe958(n); }
                        else                         if v_pc >= 0x801FE9C4 && v_pc <= 0x801FEA6C { f_801fe9c4(n); }
                        else                         if v_pc >= 0x801FEA78 && v_pc <= 0x801FEAFC { f_801fea78(n); }
                        else                         if v_pc >= 0x801FEB18 && v_pc <= 0x801FEB68 { f_801feb18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FECEC {
                        if v_pc >= 0x801FEB6C && v_pc <= 0x801FEB9C { f_801feb6c(n); }
                        else                         if v_pc >= 0x801FEBA4 && v_pc <= 0x801FEBF4 { f_801feba4(n); }
                        else                         if v_pc >= 0x801FEBFC && v_pc <= 0x801FEC34 { f_801febfc(n); }
                        else                         if v_pc >= 0x801FEC48 && v_pc <= 0x801FECC0 { f_801fec48(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FECEC && v_pc <= 0x801FED78 { f_801fecec(n); }
                        else                         if v_pc >= 0x801FED94 && v_pc <= 0x801FEE24 { f_801fed94(n); }
                        else                         if v_pc >= 0x801FEE40 && v_pc <= 0x801FEEAC { f_801fee40(n); }
                        else                         if v_pc >= 0x801FEEC8 && v_pc <= 0x801FEF50 { f_801feec8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801FF77C {
                if v_pc < 0x801FF33C {
                    if v_pc < 0x801FF148 {
                        if v_pc >= 0x801FEF6C && v_pc <= 0x801FEFEC { f_801fef6c(n); }
                        else                         if v_pc >= 0x801FF008 && v_pc <= 0x801FF0A8 { f_801ff008(n); }
                        else                         if v_pc >= 0x801FF0B0 && v_pc <= 0x801FF138 { f_801ff0b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FF148 && v_pc <= 0x801FF1A0 { f_801ff148(n); }
                        else                         if v_pc >= 0x801FF1E8 && v_pc <= 0x801FF268 { f_801ff1e8(n); }
                        else                         if v_pc >= 0x801FF288 && v_pc <= 0x801FF288 { f_801ff288(n); }
                        else                         if v_pc >= 0x801FF2BC && v_pc <= 0x801FF2BC { f_801ff2bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FF508 {
                        if v_pc >= 0x801FF33C && v_pc <= 0x801FF33C { f_801ff33c(n); }
                        else                         if v_pc >= 0x801FF3BC && v_pc <= 0x801FF41C { f_801ff3bc(n); }
                        else                         if v_pc >= 0x801FF424 && v_pc <= 0x801FF424 { f_801ff424(n); }
                        else                         if v_pc >= 0x801FF4A4 && v_pc <= 0x801FF500 { f_801ff4a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FF508 && v_pc <= 0x801FF508 { f_801ff508(n); }
                        else                         if v_pc >= 0x801FF588 && v_pc <= 0x801FF5FC { f_801ff588(n); }
                        else                         if v_pc >= 0x801FF634 && v_pc <= 0x801FF6AC { f_801ff634(n); }
                        else                         if v_pc >= 0x801FF6E4 && v_pc <= 0x801FF768 { f_801ff6e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FFC00 {
                    if v_pc < 0x801FF9F0 {
                        if v_pc >= 0x801FF77C && v_pc <= 0x801FF814 { f_801ff77c(n); }
                        else                         if v_pc >= 0x801FF81C && v_pc <= 0x801FF8B4 { f_801ff81c(n); }
                        else                         if v_pc >= 0x801FF8C0 && v_pc <= 0x801FF954 { f_801ff8c0(n); }
                        else                         if v_pc >= 0x801FF96C && v_pc <= 0x801FF9E8 { f_801ff96c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FF9F0 && v_pc <= 0x801FFA54 { f_801ff9f0(n); }
                        else                         if v_pc >= 0x801FFA84 && v_pc <= 0x801FFB18 { f_801ffa84(n); }
                        else                         if v_pc >= 0x801FFB20 && v_pc <= 0x801FFBB0 { f_801ffb20(n); }
                        else                         if v_pc >= 0x801FFBC4 && v_pc <= 0x801FFBD8 { f_801ffbc4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FFE58 {
                        if v_pc >= 0x801FFC00 && v_pc <= 0x801FFC00 { f_801ffc00(n); }
                        else                         if v_pc >= 0x801FFC7C && v_pc <= 0x801FFCFC { f_801ffc7c(n); }
                        else                         if v_pc >= 0x801FFD1C && v_pc <= 0x801FFD7C { f_801ffd1c(n); }
                        else                         if v_pc >= 0x801FFDAC && v_pc <= 0x801FFE44 { f_801ffdac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FFE58 && v_pc <= 0x801FFEA4 { f_801ffe58(n); }
                        else                         if v_pc >= 0x801FFEA8 && v_pc <= 0x801FFF28 { f_801ffea8(n); }
                        else                         if v_pc >= 0x801FFF3C && v_pc <= 0x801FFFC0 { f_801fff3c(n); }
                        else                         if v_pc >= 0x801FFFEC && v_pc <= 0x801FFFF4 { f_801fffec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801FE008 || nxt > 0x801FFFF4 { return; }
    }
}

pub fn f_801fe008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE008 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FE018 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                cur_pc = 0x801FE020;
            }
            0x801FE020 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x54D0), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x801FE04C;
            }
            0x801FE04C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FE098;
                } else {
                    cur_pc = 0x801FE078;
                }
            }
            0x801FE078 => {
                cyc += 6;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE098;
                } else {
                    cur_pc = 0x801FE090;
                }
            }
            0x801FE090 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FE09C;
                } else {
                    cur_pc = 0x801FE098;
                }
            }
            0x801FE098 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FE09C;
            }
            0x801FE09C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE210; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE0A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE0A4 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[12] = n.r8((n.r[14] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE17C; return;
                } else {
                    cur_pc = 0x801FE0F4;
                }
            }
            0x801FE0F4 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x54D0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE150; return;
                } else {
                    cur_pc = 0x801FE11C;
                }
            }
            0x801FE11C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FE124u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x801FE760; return;
            }
            0x801FE124 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE150; return;
                } else {
                    cur_pc = 0x801FE12C;
                }
            }
            0x801FE12C => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x54D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x18), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x801FE150; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE150 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801FE17C;
                } else {
                    cur_pc = 0x801FE164;
                }
            }
            0x801FE164 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[14] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE0F4; return;
                } else {
                    cur_pc = 0x801FE17C;
                }
            }
            0x801FE17C => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE210; return;
                } else {
                    cur_pc = 0x801FE194;
                }
            }
            0x801FE194 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x54D0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x54)) as u64;
                n.r[14] = ((n.r[10] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[12] = n.r[9] & n.r[14];
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE1E4;
                } else {
                    cur_pc = 0x801FE1C0;
                }
            }
            0x801FE1C0 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE1E4;
                } else {
                    cur_pc = 0x801FE1DC;
                }
            }
            0x801FE1DC => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x18), n.r[9] as u8);
                cur_pc = 0x801FE1E4;
            }
            0x801FE1E4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE210; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE1F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE1F8 => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE194; return;
                } else {
                    cur_pc = 0x801FE210;
                }
            }
            0x801FE210 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE04C; return;
                } else {
                    cur_pc = 0x801FE224;
                }
            }
            0x801FE224 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe238(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE238 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[24] = n.r[24] | 0x1001u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0x10000u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.r[14] = 0x100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xC180000u64;
                n.r[10] = n.r[10] | 0x2048u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                cur_pc = 0x801FE2B8;
            }
            0x801FE2B8 => {
                cyc += 10;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE404; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE2E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe2e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE2E0 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80000000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0x3860000u64;
                n.r[11] = n.r[11] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE3A8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE360 => {
                cyc += 33;
                n.r[11] = 0x3880000u64;
                n.r[11] = n.r[11] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE3A8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB7000000u64;
                n.r[12] = 0x20000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x2204u64;
                n.r[24] = 0xFFFFFFFFFC260000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0xA024u64;
                n.r[8] = 0x1FFC0000u64;
                cur_pc = 0x801FE3E0;
            }
            0x801FE3E0 => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x93FCu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE460; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE404; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe404(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE404 => {
                cyc += 24;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB7000000u64;
                n.r[14] = 0x20000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x2204u64;
                n.r[8] = 0xFFFFFFFFFC260000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0xA1FFu64;
                n.r[10] = 0x1FFC0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x927Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x801FE460;
            }
            0x801FE460 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE484; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe484(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE484 => {
                cyc += 24;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x570C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0x20000u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                cur_pc = 0x801FE4E0;
            }
            0x801FE4E0 => {
                cyc += 10;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x54DF)) as u64;
                n.cycles = cyc; n.pc = 0x801FE504; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe504(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE504 => {
                cyc += 24;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r[13] & 0xFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x54DF)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[13] = n.r[12] & 0xFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x801FE560;
            }
            0x801FE560 => {
                cyc += 10;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x5704)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB8000000u64;
                n.cycles = cyc; n.pc = 0x801FE584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe584(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE584 => {
                cyc += 19;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x5700)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe5d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE5D0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB6000000u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe650(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE650 => {
                cyc += 33;
                n.r[14] = 0x204u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = 0xF0A0000u64;
                n.r[10] = n.r[10] | 0x7008u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFCFF0000u64;
                n.r[14] = n.r[14] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFC0000u64;
                n.r[24] = n.r[24] | 0xF279u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE6D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe6d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE6D0 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = 0x2000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5708)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[10] as u32);
                n.r[13] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                cur_pc = 0x801FE750;
            }
            0x801FE750 => {
                cyc += 4;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE760 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[14] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                cur_pc = 0x801FE778;
            }
            0x801FE778 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE7E4;
                } else {
                    cur_pc = 0x801FE7AC;
                }
            }
            0x801FE7AC => {
                cyc += 8;
                n.r[11] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = n.r[13] & 0x81u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = if (n.r[4] as i64) < (43i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801FE7DC;
                } else {
                    cur_pc = 0x801FE7CC;
                }
            }
            0x801FE7CC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[4] as i64) < (47i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801FE7E4;
                } else {
                    cur_pc = 0x801FE7D4;
                }
            }
            0x801FE7D4 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE7E4;
                } else {
                    cur_pc = 0x801FE7DC;
                }
            }
            0x801FE7DC => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[24] as u8);
                cur_pc = 0x801FE7E4;
            }
            0x801FE7E4 => {
                cyc += 3;
                n.r[1] = 0xAu64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE834; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE7F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe7f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE7F0 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B3F)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801FE820;
                } else {
                    cur_pc = 0x801FE810;
                }
            }
            0x801FE810 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE820;
                } else {
                    cur_pc = 0x801FE818;
                }
            }
            0x801FE818 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FE824;
                } else {
                    cur_pc = 0x801FE820;
                }
            }
            0x801FE820 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801FE824;
            }
            0x801FE824 => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE834;
                } else {
                    cur_pc = 0x801FE82C;
                }
            }
            0x801FE82C => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[10] as u8);
                cur_pc = 0x801FE834;
            }
            0x801FE834 => {
                cyc += 3;
                n.r[1] = 0xFu64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE884; return;
                } else {
                    cur_pc = 0x801FE840;
                }
            }
            0x801FE840 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B24)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE870; return;
                } else {
                    cur_pc = 0x801FE860;
                }
            }
            0x801FE860 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE870; return;
                } else {
                    cur_pc = 0x801FE868;
                }
            }
            0x801FE868 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE870; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe870(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE870 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801FE874;
            }
            0x801FE874 => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE884;
                } else {
                    cur_pc = 0x801FE87C;
                }
            }
            0x801FE87C => {
                cyc += 3;
                n.r[13] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[13] as u8);
                cur_pc = 0x801FE884;
            }
            0x801FE884 => {
                cyc += 3;
                n.r[1] = 0x3Au64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE8D4; return;
                } else {
                    cur_pc = 0x801FE890;
                }
            }
            0x801FE890 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4B3D)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801FE8C0;
                } else {
                    cur_pc = 0x801FE8B0;
                }
            }
            0x801FE8B0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE8C0;
                } else {
                    cur_pc = 0x801FE8B8;
                }
            }
            0x801FE8B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FE8C4;
                } else {
                    cur_pc = 0x801FE8C0;
                }
            }
            0x801FE8C0 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801FE8C4;
            }
            0x801FE8C4 => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE8D4; return;
                } else {
                    cur_pc = 0x801FE8CC;
                }
            }
            0x801FE8CC => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x801FE8D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe8d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE8D4 => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FE924;
                } else {
                    cur_pc = 0x801FE8E0;
                }
            }
            0x801FE8E0 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4B0F)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801FE910;
                } else {
                    cur_pc = 0x801FE900;
                }
            }
            0x801FE900 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FE910;
                } else {
                    cur_pc = 0x801FE908;
                }
            }
            0x801FE908 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FE914;
                } else {
                    cur_pc = 0x801FE910;
                }
            }
            0x801FE910 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801FE914;
            }
            0x801FE914 => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE924;
                } else {
                    cur_pc = 0x801FE91C;
                }
            }
            0x801FE91C => {
                cyc += 3;
                n.r[15] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[15] as u8);
                cur_pc = 0x801FE924;
            }
            0x801FE924 => {
                cyc += 3;
                n.r[1] = 0x10u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE974; return;
                } else {
                    cur_pc = 0x801FE930;
                }
            }
            0x801FE930 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4B1B)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE960; return;
                } else {
                    cur_pc = 0x801FE950;
                }
            }
            0x801FE950 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE960; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE958; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE958 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FE964;
                } else {
                    cur_pc = 0x801FE960;
                }
            }
            0x801FE960 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801FE964;
            }
            0x801FE964 => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE974;
                } else {
                    cur_pc = 0x801FE96C;
                }
            }
            0x801FE96C => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[24] as u8);
                cur_pc = 0x801FE974;
            }
            0x801FE974 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE980;
                } else {
                    cur_pc = 0x801FE97C;
                }
            }
            0x801FE97C => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                cur_pc = 0x801FE980;
            }
            0x801FE980 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FE990 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                cur_pc = 0x801FE9A0;
            }
            0x801FE9A0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.r[1] = 0x10000000u64;
                n.r[24] = n.r[14] & 0x800u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[16] as u32);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FE9C4; return;
                } else {
                    cur_pc = 0x801FE9BC;
                }
            }
            0x801FE9BC => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEAD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FE9C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fe9c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FE9C4 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5484)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x801FE9EC;
                } else {
                    cur_pc = 0x801FE9D4;
                }
            }
            0x801FE9D4 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFAB7C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FE9ECu64;
                n.r[5] = 0x73u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801FE9EC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEAD8; return;
                } else {
                    cur_pc = 0x801FEA00;
                }
            }
            0x801FEA00 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FEA14u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801FEA14 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x60A8)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801FEA44;
                } else {
                    cur_pc = 0x801FEA24;
                }
            }
            0x801FEA24 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x59C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FEA44u64;
                n.r[7] = 0x3Eu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801FEA44 => {
                cyc += 10;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[11];
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5490), n.r[16] as u8);
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEAAC; return;
                } else {
                    cur_pc = 0x801FEA6C;
                }
            }
            0x801FEA6C => {
                cyc += 3;
                n.r[1] = 0x10000000u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEAAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEA78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fea78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEA78 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x5490)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x801FEA90;
                } else {
                    cur_pc = 0x801FEA88;
                }
            }
            0x801FEA88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FEA90u64;
                n.cycles = cyc; n.pc = 0x801EA278; return;
            }
            0x801FEA90 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x8000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x801FEAC4;
                } else {
                    cur_pc = 0x801FEAAC;
                }
            }
            0x801FEAAC => {
                cyc += 7;
                n.r[8] = 0x20u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                cur_pc = 0x801FEAC4;
            }
            0x801FEAC4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801FEAD0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5484)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x801FEAD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FEAD8u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x801FEAD8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44EA)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF18C; return;
                } else {
                    cur_pc = 0x801FEAE8;
                }
            }
            0x801FEAE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FEAFCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x801FEAFC => {
                cyc += 7;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FEB18u64;
                n.r[6] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801feb18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEB18 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x80u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEBB4; return;
                } else {
                    cur_pc = 0x801FEB38;
                }
            }
            0x801FEB38 => {
                cyc += 3;
                n.r[1] = if n.r[10] < 0x81u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FEB48;
                } else {
                    cur_pc = 0x801FEB44;
                }
            }
            0x801FEB44 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEBB4; return;
                } else {
                    cur_pc = 0x801FEB4C;
                }
            }
            0x801FEB48 => {
                cyc += 2;
                n.r[1] = 0x400u64;
                cur_pc = 0x801FEB4C;
            }
            0x801FEB4C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEB58;
                } else {
                    cur_pc = 0x801FEB54;
                }
            }
            0x801FEB54 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF008; return;
                } else {
                    cur_pc = 0x801FEB5C;
                }
            }
            0x801FEB58 => {
                cyc += 2;
                n.r[1] = 0x10000u64;
                cur_pc = 0x801FEB5C;
            }
            0x801FEB5C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEB68;
                } else {
                    cur_pc = 0x801FEB64;
                }
            }
            0x801FEB64 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF0CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEB6C; return;
                }
            }
            0x801FEB68 => {
                cyc += 2;
                n.r[1] = 0x40000u64;
                n.cycles = cyc; n.pc = 0x801FEB6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801feb6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEB6C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEB78;
                } else {
                    cur_pc = 0x801FEB74;
                }
            }
            0x801FEB74 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF0A8; return;
                } else {
                    cur_pc = 0x801FEB7C;
                }
            }
            0x801FEB78 => {
                cyc += 2;
                n.r[1] = 0x400000u64;
                cur_pc = 0x801FEB7C;
            }
            0x801FEB7C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEB88;
                } else {
                    cur_pc = 0x801FEB84;
                }
            }
            0x801FEB84 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF0E0; return;
                } else {
                    cur_pc = 0x801FEB8C;
                }
            }
            0x801FEB88 => {
                cyc += 2;
                n.r[1] = 0x1000000u64;
                cur_pc = 0x801FEB8C;
            }
            0x801FEB8C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEB98;
                } else {
                    cur_pc = 0x801FEB94;
                }
            }
            0x801FEB94 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF110; return;
                } else {
                    cur_pc = 0x801FEB9C;
                }
            }
            0x801FEB98 => {
                cyc += 2;
                n.r[1] = 0x40000000u64;
                cur_pc = 0x801FEB9C;
            }
            0x801FEB9C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEBAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEBA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801feba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEBA4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF124; return;
                } else {
                    cur_pc = 0x801FEBAC;
                }
            }
            0x801FEBAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF168; return;
                } else {
                    cur_pc = 0x801FEBB4;
                }
            }
            0x801FEBB4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x801FEBCC;
                } else {
                    cur_pc = 0x801FEBC4;
                }
            }
            0x801FEBC4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEE98; return;
                } else {
                    cur_pc = 0x801FEBCC;
                }
            }
            0x801FEBCC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    cur_pc = 0x801FEBDC;
                } else {
                    cur_pc = 0x801FEBD4;
                }
            }
            0x801FEBD4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEC34; return;
                } else {
                    cur_pc = 0x801FEBDC;
                }
            }
            0x801FEBDC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    cur_pc = 0x801FEBEC;
                } else {
                    cur_pc = 0x801FEBE4;
                }
            }
            0x801FEBE4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEDF0; return;
                } else {
                    cur_pc = 0x801FEBEC;
                }
            }
            0x801FEBEC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEBFC; return;
                } else {
                    cur_pc = 0x801FEBF4;
                }
            }
            0x801FEBF4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FED58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEBFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801febfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEBFC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x801FEC08;
                } else {
                    cur_pc = 0x801FEC04;
                }
            }
            0x801FEC04 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEE98; return;
                } else {
                    cur_pc = 0x801FEC0C;
                }
            }
            0x801FEC08 => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x801FEC0C;
            }
            0x801FEC0C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEC18;
                } else {
                    cur_pc = 0x801FEC14;
                }
            }
            0x801FEC14 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FED08; return;
                } else {
                    cur_pc = 0x801FEC1C;
                }
            }
            0x801FEC18 => {
                cyc += 2;
                n.r[1] = 0x80u64;
                cur_pc = 0x801FEC1C;
            }
            0x801FEC1C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEC2C;
                } else {
                    cur_pc = 0x801FEC24;
                }
            }
            0x801FEC24 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEE40; return;
                } else {
                    cur_pc = 0x801FEC2C;
                }
            }
            0x801FEC2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF168; return;
                } else {
                    cur_pc = 0x801FEC34;
                }
            }
            0x801FEC34 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEC74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEC48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fec48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEC48 => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF801FEC6Cu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FEC6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEC74;
                }
            }
            0x801FEC74 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x130)) as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FECAC;
                } else {
                    cur_pc = 0x801FEC90;
                }
            }
            0x801FEC90 => {
                cyc += 7;
                n.r[10] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x2000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FECAC;
                }
            }
            0x801FECAC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x54B0)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FECEC; return;
                } else {
                    cur_pc = 0x801FECC0;
                }
            }
            0x801FECC0 => {
                cyc += 11;
                n.w8((n.r[1] as u32).wrapping_sub(0x5490), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3ABF), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x8000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FECEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fecec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FECEC => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x800000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FED08;
                }
            }
            0x801FED08 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FED1C;
                }
            }
            0x801FED1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FED24u64;
                n.cycles = cyc; n.pc = 0x801F73FC; return;
            }
            0x801FED24 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FED2C;
                }
            }
            0x801FED2C => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0x40u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x548C), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FED58;
                }
            }
            0x801FED58 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FED94; return;
                } else {
                    cur_pc = 0x801FED6C;
                }
            }
            0x801FED6C => {
                cyc += 3;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF801FED78u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FED78 => {
                cyc += 7;
                n.r[14] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x200000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FED94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fed94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FED94 => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[24] as u8);
                n.r[25] = n.r[24] & 0xFFu64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FEDD4;
                } else {
                    cur_pc = 0x801FEDB8;
                }
            }
            0x801FEDB8 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x100000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEDD4;
                }
            }
            0x801FEDD4 => {
                cyc += 7;
                n.r[10] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x200000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEDF0;
                }
            }
            0x801FEDF0 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEE18;
                } else {
                    cur_pc = 0x801FEE04;
                }
            }
            0x801FEE04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801FEE18u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EA108; return;
            }
            0x801FEE18 => {
                cyc += 3;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF801FEE24u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FEE24 => {
                cyc += 7;
                n.r[14] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x800000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEE40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fee40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEE40 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEE7C;
                } else {
                    cur_pc = 0x801FEE54;
                }
            }
            0x801FEE54 => {
                cyc += 10;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x548C)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[25] = n.r[5] | 0x5u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF801FEE7Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801FEE7C => {
                cyc += 7;
                n.r[8] = 0x100u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEE98;
                }
            }
            0x801FEE98 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEEC8; return;
                } else {
                    cur_pc = 0x801FEEAC;
                }
            }
            0x801FEEAC => {
                cyc += 7;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x4000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEEC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801feec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEEC8 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[16] = n.r[13];
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801FEF34;
                } else {
                    cur_pc = 0x801FEF10;
                }
            }
            0x801FEF10 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x801FEF50;
                } else {
                    cur_pc = 0x801FEF1C;
                }
            }
            0x801FEF1C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEF6C; return;
                } else {
                    cur_pc = 0x801FEF24;
                }
            }
            0x801FEF24 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FEFEC; return;
                } else {
                    cur_pc = 0x801FEF2C;
                }
            }
            0x801FEF2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEF34;
                }
            }
            0x801FEF34 => {
                cyc += 7;
                n.r[14] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x4000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEF50;
                }
            }
            0x801FEF50 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x40u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FEF6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fef6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FEF6C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[8] = n.r[11] & 0x81u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x801FEFD0;
                } else {
                    cur_pc = 0x801FEF80;
                }
            }
            0x801FEF80 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEFB4;
                } else {
                    cur_pc = 0x801FEF88;
                }
            }
            0x801FEF88 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x801FEFB4;
                } else {
                    cur_pc = 0x801FEFA0;
                }
            }
            0x801FEFA0 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FEFB4;
                } else {
                    cur_pc = 0x801FEFA8;
                }
            }
            0x801FEFA8 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x35A0), n.r[9] as u8);
                cur_pc = 0x801FEFB4;
            }
            0x801FEFB4 => {
                cyc += 7;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x20000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEFD0;
                }
            }
            0x801FEFD0 => {
                cyc += 7;
                n.r[14] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x2000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FEFEC;
                }
            }
            0x801FEFEC => {
                cyc += 7;
                n.r[24] = 0x400u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF008 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FF02C;
                } else {
                    cur_pc = 0x801FF01C;
                }
            }
            0x801FF01C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE9)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[10] as u8);
                cur_pc = 0x801FF02C;
            }
            0x801FF02C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE9)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[11] == n.r[9];
                if b_taken {
                    cur_pc = 0x801FF068;
                } else {
                    cur_pc = 0x801FF044;
                }
            }
            0x801FF044 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AEA)) as u64;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    cur_pc = 0x801FF068;
                } else {
                    cur_pc = 0x801FF054;
                }
            }
            0x801FF054 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FF08C;
                } else {
                    cur_pc = 0x801FF068;
                }
            }
            0x801FF068 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x57D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x57CC)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF08C;
                }
            }
            0x801FF08C => {
                cyc += 7;
                n.r[24] = 0x1000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF0A8;
                }
            }
            0x801FF0A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FF0B0u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF0B0 => {
                cyc += 7;
                n.r[8] = 0x80000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF0CC;
                }
            }
            0x801FF0CC => {
                cyc += 3;
                n.r[4] = 0x200000u64;
                n.r[31] = 0xFFFFFFFF801FF0D8u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x801FF0D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF0E0;
                }
            }
            0x801FF0E0 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF0F4;
                }
            }
            0x801FF0F4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801FF108u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EA108; return;
            }
            0x801FF108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF110;
                }
            }
            0x801FF110 => {
                cyc += 3;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF801FF11Cu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FF11C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF174; return;
                } else {
                    cur_pc = 0x801FF124;
                }
            }
            0x801FF124 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF150; return;
                } else {
                    cur_pc = 0x801FF138;
                }
            }
            0x801FF138 => {
                cyc += 4;
                n.r[4] = 0x4000000u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801FF148u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff148(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF148 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801FF174;
                } else {
                    cur_pc = 0x801FF150;
                }
            }
            0x801FF150 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x4000u64;
                n.r[31] = 0xFFFFFFFF801FF160u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x801FF160 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801FF174;
                } else {
                    cur_pc = 0x801FF168;
                }
            }
            0x801FF168 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801FF174u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801FF174 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44EA)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x548A), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EA), 0u64 as u16);
                cur_pc = 0x801FF18C;
            }
            0x801FF18C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F80), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF801FF1A0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F7C), 0u32);
                n.cycles = cyc; n.pc = 0x802A5720; return;
            }
            0x801FF1A0 => {
                cyc += 18;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[14] = n.lo;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF1E8u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff1e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF1E8 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r[8] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[9] as u8);
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[10] = n.r[9] & 0xFFu64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x6u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x806u64;
                n.r[11] = n.lo;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x801FF268;
            }
            0x801FF268 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.multu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.lo;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF288u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff288(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF288 => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBC000000u64;
                n.r[8] = n.r[8] | 0x406u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801FF2BCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff2bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF2BC => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.r[24] = 0x1000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0x1000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x404u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = 0x3u64;
                n.r[1] = 0xFFFFFFFF88000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0xC04u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801FF33C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff33c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF33C => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = 0x3u64;
                n.r[1] = n.r[1] | 0x80u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBC000000u64;
                n.r[25] = n.r[25] | 0x1404u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFDu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x1C04u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFDu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.cycles = cyc; n.pc = 0x801FF3BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff3bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF3BC => {
                cyc += 24;
                n.r[9] = n.r[9] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[11] = 0x300000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF424; return;
                } else {
                    cur_pc = 0x801FF41C;
                }
            }
            0x801FF41C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF4E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF424; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff424(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF424 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFE000000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFF100000u64;
                n.r[14] = n.r[14] | 0x13Fu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFC0000u64;
                n.r[24] = n.r[24] | 0xFFFCu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF64B0000u64;
                n.r[13] = n.r[13] | 0x280u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FF4A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff4a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF4A4 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = 0x370000u64;
                n.r[9] = n.r[9] | 0x1B8u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF5B8; return;
                } else {
                    cur_pc = 0x801FF4E0;
                }
            }
            0x801FF4E0 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[1] = 0x40000000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF508; return;
                } else {
                    cur_pc = 0x801FF500;
                }
            }
            0x801FF500 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF5B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF508; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff508(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF508 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFE000000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFF100000u64;
                n.r[24] = n.r[24] | 0x13Fu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFC0000u64;
                n.r[12] = n.r[12] | 0xFFFCu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF64F0000u64;
                n.r[11] = n.r[11] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FF588; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF588 => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801FF5B8;
            }
            0x801FF5B8 => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF100000u64;
                n.r[10] = n.r[10] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[9] as u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF5FCu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259450; return;
            }
            0x801FF5FC => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF634u64;
                n.cycles = cyc; n.pc = 0x80200BE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF634 => {
                cyc += 28;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0xC0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & n.r[1];
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801FF6AC;
                } else {
                    cur_pc = 0x801FF6A4;
                }
            }
            0x801FF6A4 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF6E8; return;
                } else {
                    cur_pc = 0x801FF6AC;
                }
            }
            0x801FF6AC => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[9] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = n.lo;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF6E4u64;
                n.cycles = cyc; n.pc = 0x8026BBD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff6e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF6E4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FF6E8;
            }
            0x801FF6E8 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x40000u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF77C; return;
                } else {
                    cur_pc = 0x801FF700;
                }
            }
            0x801FF700 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF77C; return;
                } else {
                    cur_pc = 0x801FF708;
                }
            }
            0x801FF708 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x801FF72C;
                } else {
                    cur_pc = 0x801FF718;
                }
            }
            0x801FF718 => {
                cyc += 3;
                n.r[4] = 0x27u64;
                n.r[31] = 0xFFFFFFFF801FF724u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80262008; return;
            }
            0x801FF724 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FF72Cu64;
                n.r[4] = 0xFu64;
                n.cycles = cyc; n.pc = 0x80260EE0; return;
            }
            0x801FF72C => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E2)) as i16 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF77C; return;
                } else {
                    cur_pc = 0x801FF73C;
                }
            }
            0x801FF73C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF77C; return;
                } else {
                    cur_pc = 0x801FF750;
                }
            }
            0x801FF750 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[12] as u8);
                n.r[31] = 0xFFFFFFFF801FF768u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x801E8DCC; return;
            }
            0x801FF768 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x628)) as i32 as i64 as u64;
                n.r[24] = n.r[9] | 0x20u64;
                n.w32((n.r[13] as u32).wrapping_add(0x628), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801FF77C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF77C => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF818D0000u64;
                n.r[1] = n.r[1] | 0x400u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x1AFB0000u64;
                n.r[1] = n.r[1] | 0x8080u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x801FF7B0;
                } else {
                    cur_pc = 0x801FF7A8;
                }
            }
            0x801FF7A8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801FF7E8;
                } else {
                    cur_pc = 0x801FF7B0;
                }
            }
            0x801FF7B0 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[25] as u32, n.r[1] as u32);
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[6] = 0xC2u64;
                n.r[10] = n.lo;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF7E4u64;
                n.cycles = cyc; n.pc = 0x801E9718; return;
            }
            0x801FF7E4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FF7E8;
            }
            0x801FF7E8 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF898C0000u64;
                n.r[1] = n.r[1] | 0xFE3u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[12] & n.r[1];
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x13F70000u64;
                n.r[1] = n.r[1] | 0x8002u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF81C; return;
                } else {
                    cur_pc = 0x801FF814;
                }
            }
            0x801FF814 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF85C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF81C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff81c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF81C => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[6] = n.r[14];
                n.r[15] = n.lo;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF858u64;
                n.cycles = cyc; n.pc = 0x8025C878; return;
            }
            0x801FF858 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FF85C;
            }
            0x801FF85C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[1] = 0x410000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & n.r[1];
                if b_taken {
                    cur_pc = 0x801FF884;
                } else {
                    cur_pc = 0x801FF87C;
                }
            }
            0x801FF87C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF8E4; return;
                } else {
                    cur_pc = 0x801FF884;
                }
            }
            0x801FF884 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7F), n.r[9] as u8);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x130)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x7F)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0xFFu64;
                let b_taken = n.r[8] == n.r[14];
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF8E4; return;
                } else {
                    cur_pc = 0x801FF8B4;
                }
            }
            0x801FF8B4 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF8D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF8C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff8c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF8C0 => {
                cyc += 3;
                n.r[4] = n.r[15] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF801FF8CCu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FF8CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801FF8E4;
                } else {
                    cur_pc = 0x801FF8D4;
                }
            }
            0x801FF8D4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[31] = 0xFFFFFFFF801FF8E4u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801FF8E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FF8ECu64;
                n.cycles = cyc; n.pc = 0x8028A3E4; return;
            }
            0x801FF8EC => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[1] = 0x40000000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & n.r[1];
                if b_taken {
                    cur_pc = 0x801FF914;
                } else {
                    cur_pc = 0x801FF90C;
                }
            }
            0x801FF90C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x801FF954;
                } else {
                    cur_pc = 0x801FF914;
                }
            }
            0x801FF914 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[9] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[6] = n.r[9];
                n.r[24] = n.lo;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF950u64;
                n.cycles = cyc; n.pc = 0x801ED800; return;
            }
            0x801FF950 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FF954;
            }
            0x801FF954 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x10000u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF988; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF96C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff96c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF96C => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801FF988;
                } else {
                    cur_pc = 0x801FF974;
                }
            }
            0x801FF974 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF984u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201364; return;
            }
            0x801FF984 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FF988;
            }
            0x801FF988 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FF9C0u64;
                n.cycles = cyc; n.pc = 0x8024C404; return;
            }
            0x801FF9C0 => {
                cyc += 10;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF88000000u64;
                n.r[1] = n.r[1] | 0x80u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FF9F0; return;
                } else {
                    cur_pc = 0x801FF9E8;
                }
            }
            0x801FF9E8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFAB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FF9F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ff9f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FF9F0 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFA28u64;
                n.cycles = cyc; n.pc = 0x801EC770; return;
            }
            0x801FFA28 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFAB0; return;
                } else {
                    cur_pc = 0x801FFA40;
                }
            }
            0x801FFA40 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFAB0; return;
                } else {
                    cur_pc = 0x801FFA54;
                }
            }
            0x801FFA54 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFA84u64;
                n.cycles = cyc; n.pc = 0x801F51C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffa84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFA84 => {
                cyc += 12;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x801FFAB0;
            }
            0x801FFAB0 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFB34; return;
                } else {
                    cur_pc = 0x801FFAC8;
                }
            }
            0x801FFAC8 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFB34; return;
                } else {
                    cur_pc = 0x801FFAD0;
                }
            }
            0x801FFAD0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A64)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801FFAF0;
                } else {
                    cur_pc = 0x801FFAE0;
                }
            }
            0x801FFAE0 => {
                cyc += 4;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A64), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFB34; return;
                } else {
                    cur_pc = 0x801FFAF0;
                }
            }
            0x801FFAF0 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E2)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFB34; return;
                } else {
                    cur_pc = 0x801FFB04;
                }
            }
            0x801FFB04 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFB34; return;
                } else {
                    cur_pc = 0x801FFB18;
                }
            }
            0x801FFB18 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FFB20u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffb20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFB20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Cu64;
                n.r[31] = 0xFFFFFFFF801FFB34u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801FFB34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FFB3Cu64;
                n.cycles = cyc; n.pc = 0x8028A470; return;
            }
            0x801FFB3C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x8000u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x801FFB64;
                } else {
                    cur_pc = 0x801FFB54;
                }
            }
            0x801FFB54 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801FFB64;
                } else {
                    cur_pc = 0x801FFB5C;
                }
            }
            0x801FFB5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FFB64u64;
                n.cycles = cyc; n.pc = 0x802862DC; return;
            }
            0x801FFB64 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF88000000u64;
                n.r[1] = n.r[1] | 0x80u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x801FFB90;
                } else {
                    cur_pc = 0x801FFB88;
                }
            }
            0x801FFB88 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFD1C; return;
                } else {
                    cur_pc = 0x801FFB90;
                }
            }
            0x801FFB90 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.divu(n.r[25] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[1] = if n.r[12] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFD1C; return;
                } else {
                    cur_pc = 0x801FFBB0;
                }
            }
            0x801FFBB0 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFD1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FFBC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffbc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFBC4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFD1C; return;
                } else {
                    cur_pc = 0x801FFBD8;
                }
            }
            0x801FFBD8 => {
                cyc += 10;
                n.r[8] = 0x118u64;
                n.r[9] = 0x8Cu64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5F4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFAB72)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFC00u64;
                n.r[6] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffc00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFC00 => {
                cyc += 31;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0x1Au64;
                n.r[24] = 0x16u64;
                n.r[15] = n.lo;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFAB72)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF801FFC7Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffc7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFC7C => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = 0xFFu64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[10] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[24] = 0x12u64;
                n.r[14] = n.lo;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[14] = 0xFFu64;
                n.r[8] = 0x12u64;
                n.r[9] = 0x1u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFAB72)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.r[6] = 0u64;
                cur_pc = 0x801FFCFC;
            }
            0x801FFCFC => {
                cyc += 8;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF801FFD1Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffd1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFD1C => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r[12] & 0x400u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801FFD40;
                } else {
                    cur_pc = 0x801FFD38;
                }
            }
            0x801FFD38 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x801FFD7C;
                } else {
                    cur_pc = 0x801FFD40;
                }
            }
            0x801FFD40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FFD48u64;
                n.cycles = cyc; n.pc = 0x801F803C; return;
            }
            0x801FFD48 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFD78u64;
                n.cycles = cyc; n.pc = 0x801F8440; return;
            }
            0x801FFD78 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FFD7C;
            }
            0x801FFD7C => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFDACu64;
                n.cycles = cyc; n.pc = 0x80259C24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffdac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFDAC => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[12] as u32, n.r[1] as u32);
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFDDCu64;
                n.cycles = cyc; n.pc = 0x80274BF0; return;
            }
            0x801FFDDC => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xC0000u64;
                n.r[14] = n.r[8] & n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801FFE44;
                } else {
                    cur_pc = 0x801FFE00;
                }
            }
            0x801FFE00 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x801FFE44;
                } else {
                    cur_pc = 0x801FFE08;
                }
            }
            0x801FFE08 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[25] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.r[5] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFE40u64;
                n.cycles = cyc; n.pc = 0x8026BBD0; return;
            }
            0x801FFE40 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                cur_pc = 0x801FFE44;
            }
            0x801FFE44 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFEA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FFE58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffe58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFE58 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xBu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFEA8; return;
                } else {
                    cur_pc = 0x801FFE6C;
                }
            }
            0x801FFE6C => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FFEA4u64;
                n.cycles = cyc; n.pc = 0x801EAA7C; return;
            }
            0x801FFEA4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801FFEA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ffea8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFEA8 => {
                cyc += 32;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE9000000u64;
                n.r[24] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x20000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[13] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), 0u32);
                n.r[25] = n.lo;
                cur_pc = 0x801FFF24;
            }
            0x801FFF24 => {
                cyc += 2;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801FFF28;
            }
            0x801FFF28 => {
                cyc += 5;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as i32) >> 3) as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFF70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FFF3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fff3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFF3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801FFF50u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801FFF50 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FFF3C; return; }
                    cur_pc = 0x801FFF3C;
                } else {
                    cur_pc = 0x801FFF70;
                }
            }
            0x801FFF70 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), 0u32);
                n.r[10] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FFFC0;
                } else {
                    cur_pc = 0x801FFF90;
                }
            }
            0x801FFF90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FFF98u64;
                n.cycles = cyc; n.pc = 0x802A57AC; return;
            }
            0x801FFF98 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FFF90; return; }
                    cur_pc = 0x801FFF90;
                } else {
                    cur_pc = 0x801FFFC0;
                }
            }
            0x801FFFC0 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF81D90000u64;
                n.r[1] = n.r[1] | 0x8365u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF83B20000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FFFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FFFEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fffec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FFFEC => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x801FFFF4;
                }
            }
            0x801FFFF4 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

