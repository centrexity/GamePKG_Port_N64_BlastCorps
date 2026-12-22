// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801ED064 {
            if v_pc < 0x801EC84C {
                if v_pc < 0x801EC3E8 {
                    if v_pc < 0x801EC1B4 {
                        if v_pc >= 0x801EC02C && v_pc <= 0x801EC09C { f_801ec02c(n); }
                        else                         if v_pc >= 0x801EC0AC && v_pc <= 0x801EC0AC { f_801ec0ac(n); }
                        else                         if v_pc >= 0x801EC12C && v_pc <= 0x801EC1AC { f_801ec12c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EC1B4 && v_pc <= 0x801EC234 { f_801ec1b4(n); }
                        else                         if v_pc >= 0x801EC24C && v_pc <= 0x801EC2A4 { f_801ec24c(n); }
                        else                         if v_pc >= 0x801EC2B0 && v_pc <= 0x801EC30C { f_801ec2b0(n); }
                        else                         if v_pc >= 0x801EC344 && v_pc <= 0x801EC3D4 { f_801ec344(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EC5B4 {
                        if v_pc >= 0x801EC3E8 && v_pc <= 0x801EC46C { f_801ec3e8(n); }
                        else                         if v_pc >= 0x801EC494 && v_pc <= 0x801EC4FC { f_801ec494(n); }
                        else                         if v_pc >= 0x801EC514 && v_pc <= 0x801EC5AC { f_801ec514(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EC5B4 && v_pc <= 0x801EC644 { f_801ec5b4(n); }
                        else                         if v_pc >= 0x801EC664 && v_pc <= 0x801EC6F0 { f_801ec664(n); }
                        else                         if v_pc >= 0x801EC6F8 && v_pc <= 0x801EC770 { f_801ec6f8(n); }
                        else                         if v_pc >= 0x801EC79C && v_pc <= 0x801EC844 { f_801ec79c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801ECBC4 {
                    if v_pc < 0x801EC98C {
                        if v_pc >= 0x801EC84C && v_pc <= 0x801EC8B8 { f_801ec84c(n); }
                        else                         if v_pc >= 0x801EC8CC && v_pc <= 0x801EC934 { f_801ec8cc(n); }
                        else                         if v_pc >= 0x801EC94C && v_pc <= 0x801EC94C { f_801ec94c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EC98C && v_pc <= 0x801ECA0C { f_801ec98c(n); }
                        else                         if v_pc >= 0x801ECA18 && v_pc <= 0x801ECAA4 { f_801eca18(n); }
                        else                         if v_pc >= 0x801ECAAC && v_pc <= 0x801ECB18 { f_801ecaac(n); }
                        else                         if v_pc >= 0x801ECB2C && v_pc <= 0x801ECB98 { f_801ecb2c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801ECE24 {
                        if v_pc >= 0x801ECBC4 && v_pc <= 0x801ECC6C { f_801ecbc4(n); }
                        else                         if v_pc >= 0x801ECC78 && v_pc <= 0x801ECCF8 { f_801ecc78(n); }
                        else                         if v_pc >= 0x801ECD1C && v_pc <= 0x801ECD6C { f_801ecd1c(n); }
                        else                         if v_pc >= 0x801ECDA0 && v_pc <= 0x801ECE1C { f_801ecda0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801ECE24 && v_pc <= 0x801ECE9C { f_801ece24(n); }
                        else                         if v_pc >= 0x801ECEA4 && v_pc <= 0x801ECF20 { f_801ecea4(n); }
                        else                         if v_pc >= 0x801ECF40 && v_pc <= 0x801ECFCC { f_801ecf40(n); }
                        else                         if v_pc >= 0x801ECFE8 && v_pc <= 0x801ED05C { f_801ecfe8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801ED84C {
                if v_pc < 0x801ED42C {
                    if v_pc < 0x801ED204 {
                        if v_pc >= 0x801ED064 && v_pc <= 0x801ED10C { f_801ed064(n); }
                        else                         if v_pc >= 0x801ED114 && v_pc <= 0x801ED178 { f_801ed114(n); }
                        else                         if v_pc >= 0x801ED19C && v_pc <= 0x801ED1E4 { f_801ed19c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801ED204 && v_pc <= 0x801ED204 { f_801ed204(n); }
                        else                         if v_pc >= 0x801ED250 && v_pc <= 0x801ED2F0 { f_801ed250(n); }
                        else                         if v_pc >= 0x801ED2F8 && v_pc <= 0x801ED390 { f_801ed2f8(n); }
                        else                         if v_pc >= 0x801ED3A0 && v_pc <= 0x801ED400 { f_801ed3a0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801ED5F0 {
                        if v_pc >= 0x801ED42C && v_pc <= 0x801ED4B8 { f_801ed42c(n); }
                        else                         if v_pc >= 0x801ED4C0 && v_pc <= 0x801ED540 { f_801ed4c0(n); }
                        else                         if v_pc >= 0x801ED56C && v_pc <= 0x801ED5B8 { f_801ed56c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801ED5F0 && v_pc <= 0x801ED638 { f_801ed5f0(n); }
                        else                         if v_pc >= 0x801ED658 && v_pc <= 0x801ED6EC { f_801ed658(n); }
                        else                         if v_pc >= 0x801ED704 && v_pc <= 0x801ED790 { f_801ed704(n); }
                        else                         if v_pc >= 0x801ED7A0 && v_pc <= 0x801ED838 { f_801ed7a0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801EDC98 {
                    if v_pc < 0x801EDA28 {
                        if v_pc >= 0x801ED84C && v_pc <= 0x801ED8A4 { f_801ed84c(n); }
                        else                         if v_pc >= 0x801ED8EC && v_pc <= 0x801ED978 { f_801ed8ec(n); }
                        else                         if v_pc >= 0x801ED988 && v_pc <= 0x801EDA10 { f_801ed988(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EDA28 && v_pc <= 0x801EDAB8 { f_801eda28(n); }
                        else                         if v_pc >= 0x801EDAC8 && v_pc <= 0x801EDB40 { f_801edac8(n); }
                        else                         if v_pc >= 0x801EDB58 && v_pc <= 0x801EDBFC { f_801edb58(n); }
                        else                         if v_pc >= 0x801EDC04 && v_pc <= 0x801EDC74 { f_801edc04(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EDE80 {
                        if v_pc >= 0x801EDC98 && v_pc <= 0x801EDCE0 { f_801edc98(n); }
                        else                         if v_pc >= 0x801EDD10 && v_pc <= 0x801EDD50 { f_801edd10(n); }
                        else                         if v_pc >= 0x801EDDBC && v_pc <= 0x801EDE10 { f_801eddbc(n); }
                        else                         if v_pc >= 0x801EDE18 && v_pc <= 0x801EDE78 { f_801ede18(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EDE80 && v_pc <= 0x801EDEE8 { f_801ede80(n); }
                        else                         if v_pc >= 0x801EDF20 && v_pc <= 0x801EDF50 { f_801edf20(n); }
                        else                         if v_pc >= 0x801EDF70 && v_pc <= 0x801EDFF0 { f_801edf70(n); }
                        else                         if v_pc >= 0x801EDFF8 && v_pc <= 0x801EDFF8 { f_801edff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801EC02C || nxt > 0x801EDFF8 { return; }
    }
}

pub fn f_801ec02c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC02C => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EC034;
            }
            0x801EC034 => {
                cyc += 12;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[1] = 0x3u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x592C)) as i16 as i64 as u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[9] = n.lo;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[11] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EC06C;
                } else {
                    cur_pc = 0x801EC064;
                }
            }
            0x801EC064 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EC06C;
            }
            0x801EC06C => {
                cyc += 8;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[13] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EC094;
                } else {
                    cur_pc = 0x801EC08C;
                }
            }
            0x801EC08C => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EC094;
            }
            0x801EC094 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EC09Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x801EC09C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EC0ACu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec0ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC0AC => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[8] = 0x4700000u64;
                n.r[8] = n.r[8] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1D80)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.r[12] = 0x280000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x323Cu64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[15] = 0x280000u64;
                n.r[15] = n.r[15] | 0x3C46u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801EC12C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec12c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC12C => {
                cyc += 30;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[24] = 0xA14u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x54C0)) as i16 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC1B4; return;
                } else {
                    cur_pc = 0x801EC1A4;
                }
            }
            0x801EC1A4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC24C; return;
                } else {
                    cur_pc = 0x801EC1AC;
                }
            }
            0x801EC1AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC24C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC1B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec1b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC1B4 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5454));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5450));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x12E8));
                n.fpu_s(1, 10, 18, 16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_s(33, 8, 10, 0);
                n.fpu_d(2, 6, 8, 4);
                n.fpu_d(0, 10, 18, 6);
                n.fpu_d(32, 8, 10, 0);
                n.fpu_s(13, 4, 8, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5450));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.fpu_mfc1(4);
                n.w16((n.r[24] as u32).wrapping_add(0x2), n.r[11] as u16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5460));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x545C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x12E0));
                n.fpu_s(1, 6, 16, 18);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 16, 18, 0);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(2, 4, 10, 8);
                n.fpu_d(0, 6, 16, 4);
                n.fpu_d(32, 10, 6, 0);
                cur_pc = 0x801EC234;
            }
            0x801EC234 => {
                cyc += 7;
                n.fpu_s(13, 8, 10, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x545C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.fpu_mfc1(8);
                n.w32((n.r[1] as u32).wrapping_add(0x54C4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801EC24C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec24c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC24C => {
                cyc += 15;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x68));
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EC288 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[14] = 0x3u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w8(n.r[15] as u32, n.r[14] as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                cur_pc = 0x801EC2A4;
            }
            0x801EC2A4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1), n.r[4] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x801EC2B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec2b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC2B0 => {
                cyc += 21;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x4u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[25] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x32u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5908), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5910), 0u64 as u16);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EC2B0; return; }
                    cur_pc = 0x801EC2B0;
                } else {
                    cur_pc = 0x801EC304;
                }
            }
            0x801EC304 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EC30C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF82D8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82E4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[6] = 0x4u64;
                n.r[7] = 0x2u64;
                n.r[31] = 0xFFFFFFFF801EC344u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC344 => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5914), n.r[2] as u8);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82E8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x2u64;
                n.r[31] = 0xFFFFFFFF801EC378u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801EC378 => {
                cyc += 19;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.w8(n.r[24] as u32, n.r[15] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[25] as u8);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EC3CC;
                } else {
                    cur_pc = 0x801EC3C4;
                }
            }
            0x801EC3C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    cur_pc = 0x801EC3D4;
                } else {
                    cur_pc = 0x801EC3CC;
                }
            }
            0x801EC3CC => {
                cyc += 3;
                n.r[12] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                cur_pc = 0x801EC3D4;
            }
            0x801EC3D4 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC454; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC3E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec3e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC3E8 => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5908), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5910), 0u64 as u16);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EC3E8; return; }
                    cur_pc = 0x801EC3E8;
                } else {
                    cur_pc = 0x801EC454;
                }
            }
            0x801EC454 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EC464 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801EC46C;
            }
            0x801EC46C => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x3u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[14] as u8);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EC46C; return; }
                    cur_pc = 0x801EC46C;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC494; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec494(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC494 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EC49C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                let b_taken = n.r[15] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x801EC4E0;
                } else {
                    cur_pc = 0x801EC4CC;
                }
            }
            0x801EC4CC => {
                cyc += 6;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0x3u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[24] as u8);
                cur_pc = 0x801EC4E0;
            }
            0x801EC4E0 => {
                cyc += 7;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x5900)) as u64;
                n.r[1] = if n.r[9] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC4FC;
                }
            }
            0x801EC4FC => {
                cyc += 6;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[1] as u32).wrapping_sub(0x12D8)) as i32 as i64 as u64;
                let j_tgt = n.r[9] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC514 => {
                cyc += 15;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5908)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5908)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC550;
                }
            }
            0x801EC550 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x5902)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[9] as u8);
                n.r[1] = 0x5u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EC598;
                } else {
                    cur_pc = 0x801EC57C;
                }
            }
            0x801EC57C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xEAu64;
                n.r[31] = 0xFFFFFFFF801EC590u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EC590 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC598;
                }
            }
            0x801EC598 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xE6u64;
                n.r[31] = 0xFFFFFFFF801EC5ACu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EC5AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC5B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec5b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC5B4 => {
                cyc += 15;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5908)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[8] as u32);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[24] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5908)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC5F0;
                }
            }
            0x801EC5F0 => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC600;
                }
            }
            0x801EC600 => {
                cyc += 17;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[13] as u16);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[10] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    cur_pc = 0x801EC644;
                }
            }
            0x801EC644 => {
                cyc += 8;
                n.r[14] = 0xFFu64;
                n.w16(n.r[9] as u32, n.r[14] as u16);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0x2u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5900), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC664; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec664(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC664 => {
                cyc += 16;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[12] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[9] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x801EC6A8;
                } else {
                    cur_pc = 0x801EC6A4;
                }
            }
            0x801EC6A4 => {
                cyc += 2;
                n.w16(n.r[8] as u32, 0u64 as u16);
                cur_pc = 0x801EC6A8;
            }
            0x801EC6A8 => {
                cyc += 6;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x5900)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801EC6C8;
                } else {
                    cur_pc = 0x801EC6C0;
                }
            }
            0x801EC6C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC760; return;
                } else {
                    cur_pc = 0x801EC6C8;
                }
            }
            0x801EC6C8 => {
                cyc += 7;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x5u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x5902)) as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EC6F0;
                } else {
                    cur_pc = 0x801EC6E4;
                }
            }
            0x801EC6E4 => {
                cyc += 3;
                n.r[10] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC6F8; return;
                } else {
                    cur_pc = 0x801EC6F0;
                }
            }
            0x801EC6F0 => {
                cyc += 3;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x801EC6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec6f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC6F8 => {
                cyc += 24;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x5u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x5902)) as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[1] = 0x3F800000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x5914)) as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x5910)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.hi;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF801EC758u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801EC758 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x801EC760;
            }
            0x801EC760 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EC770 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801EC79Cu64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec79c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC79C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EC7FC;
                } else {
                    cur_pc = 0x801EC7B4;
                }
            }
            0x801EC7B4 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = 0x5Cu64;
                n.r[6] = 0x68u64;
                n.r[31] = 0xFFFFFFFF801EC7C8u64;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x801EC49C; return;
            }
            0x801EC7C8 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC92C; return;
                } else {
                    cur_pc = 0x801EC7E0;
                }
            }
            0x801EC7E0 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = 0xA8u64;
                n.r[6] = 0x68u64;
                n.r[31] = 0xFFFFFFFF801EC7F4u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EC49C; return;
            }
            0x801EC7F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC92C; return;
                } else {
                    cur_pc = 0x801EC7FC;
                }
            }
            0x801EC7FC => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EC820;
                } else {
                    cur_pc = 0x801EC814;
                }
            }
            0x801EC814 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC8B8; return;
                } else {
                    cur_pc = 0x801EC820;
                }
            }
            0x801EC820 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[13] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC84C; return;
                } else {
                    cur_pc = 0x801EC844;
                }
            }
            0x801EC844 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC850; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC84C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec84c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC84C => {
                cyc += 2;
                n.r[16] = 0x3u64;
                cur_pc = 0x801EC850;
            }
            0x801EC850 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EC8A4;
                } else {
                    cur_pc = 0x801EC86C;
                }
            }
            0x801EC86C => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[9] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EC898;
                } else {
                    cur_pc = 0x801EC890;
                }
            }
            0x801EC890 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x4u64;
                if b_taken {
                    cur_pc = 0x801EC89C;
                } else {
                    cur_pc = 0x801EC898;
                }
            }
            0x801EC898 => {
                cyc += 2;
                n.r[17] = 0x3u64;
                cur_pc = 0x801EC89C;
            }
            0x801EC89C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[17] as u8);
                if b_taken {
                    cur_pc = 0x801EC8B8;
                } else {
                    cur_pc = 0x801EC8A4;
                }
            }
            0x801EC8A4 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5902)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[12] as u8);
                cur_pc = 0x801EC8B8;
            }
            0x801EC8B8 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = 0x82u64;
                n.r[6] = 0x68u64;
                n.r[31] = 0xFFFFFFFF801EC8CCu64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EC49C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec8cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC8CC => {
                cyc += 16;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x5914)) as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[6] = 0x2Eu64;
                n.r[7] = 0x6Cu64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[8] = ((n.r[25] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EC914;
                } else {
                    cur_pc = 0x801EC90C;
                }
            }
            0x801EC90C => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801EC914;
            }
            0x801EC914 => {
                cyc += 5;
                n.r[1] = 0x3F400000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801EC928u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801EC928 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                cur_pc = 0x801EC92C;
            }
            0x801EC92C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EC934u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            0x801EC934 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECA18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC94C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec94c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC94C => {
                cyc += 16;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5470)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x7034)) as u64;
                n.r[31] = 0xFFFFFFFF801EC98Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ec98c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EC98C => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5470)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x5), 0u64 as u8);
                n.r[25] = 0x29u64;
                n.r[8] = 0x7Du64;
                n.r[9] = 0x10u64;
                n.r[10] = 0x10u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0xFFu64;
                n.r[11] = 0xB4u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x5910)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = 0x78u64;
                n.r[24] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5470)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                cur_pc = 0x801ECA0C;
            }
            0x801ECA0C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF801ECA18u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eca18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECA18 => {
                cyc += 14;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ECA50 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                cur_pc = 0x801ECA74;
            }
            0x801ECA74 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801ECAA0;
                } else {
                    cur_pc = 0x801ECA80;
                }
            }
            0x801ECA80 => {
                cyc += 6;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801ECAA0;
                } else {
                    cur_pc = 0x801ECA98;
                }
            }
            0x801ECA98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ECAA4;
                } else {
                    cur_pc = 0x801ECAA0;
                }
            }
            0x801ECAA0 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801ECAA4;
            }
            0x801ECAA4 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECAC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ECAAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecaac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECAAC => {
                cyc += 5;
                n.r[14] = 0x0u64;
                n.r[15] = 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x801ECB08;
                } else {
                    cur_pc = 0x801ECAC0;
                }
            }
            0x801ECAC0 => {
                cyc += 9;
                n.r[13] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x706C)) as u64;
                n.r[8] = n.r[24] & 0x81u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801ECAF8;
                } else {
                    cur_pc = 0x801ECAE4;
                }
            }
            0x801ECAE4 => {
                cyc += 5;
                n.r[10] = 0x0u64;
                n.r[11] = 0x800u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801ECB08;
                } else {
                    cur_pc = 0x801ECAF8;
                }
            }
            0x801ECAF8 => {
                cyc += 5;
                n.r[12] = 0x0u64;
                n.r[13] = 0x20000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[12] as u32);
                cur_pc = 0x801ECB08;
            }
            0x801ECB08 => {
                cyc += 4;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ECB18 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF801ECB2Cu64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x801FE018; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecb2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECB2C => {
                cyc += 16;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A87), 0u64 as u8);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D5), 0u64 as u8);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801ECB8C;
                } else {
                    cur_pc = 0x801ECB6C;
                }
            }
            0x801ECB6C => {
                cyc += 6;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801ECB8C;
                } else {
                    cur_pc = 0x801ECB84;
                }
            }
            0x801ECB84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ECB90;
                } else {
                    cur_pc = 0x801ECB8C;
                }
            }
            0x801ECB8C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801ECB90;
            }
            0x801ECB90 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECC30; return;
                } else {
                    cur_pc = 0x801ECB98;
                }
            }
            0x801ECB98 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[25] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECBEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ECBC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecbc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECBC4 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[10] | 0xCu64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[15] | n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ECBECu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECBEC => {
                cyc += 15;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = n.r[12] | 0x8u64;
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[13] | n.r[9];
                n.r[1] = 0x1000000u64;
                n.r[14] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[31] = 0xFFFFFFFF801ECC28u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECC28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECC78; return;
                } else {
                    cur_pc = 0x801ECC30;
                }
            }
            0x801ECC30 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[24] | 0x16u64;
                n.r[8] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[15] | n.r[8];
                n.r[1] = 0x1000000u64;
                n.r[12] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[31] = 0xFFFFFFFF801ECC6Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECC6C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF801ECC78u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801F8354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecc78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECC78 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ECC8C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x801ECC9C;
            }
            0x801ECC9C => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECE78; return;
                } else {
                    cur_pc = 0x801ECCB4;
                }
            }
            0x801ECCB4 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801ECCD4;
                } else {
                    cur_pc = 0x801ECCC0;
                }
            }
            0x801ECCC0 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF801ECCCCu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x801ECCCC => {
                cyc += 3;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                cur_pc = 0x801ECCD4;
            }
            0x801ECCD4 => {
                cyc += 9;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[9] = n.r[5] | 0x14u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF801ECCF8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECCF8 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x3AC4)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEBBC)) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF801ECD1Cu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecd1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECD1C => {
                cyc += 20;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3AC4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r[25] | 0x7u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[8] | n.r[9];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801ECD6Cu64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AF8), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECD6C => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AC4)) as u64;
                n.r[24] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[13] | 0x9u64;
                n.r[5] = n.r[15] | n.r[24];
                n.r[31] = 0xFFFFFFFF801ECDA0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECDA0 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3AC4)) as u64;
                n.r[11] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[9] | 0xBu64;
                n.r[5] = n.r[12] | n.r[11];
                n.r[31] = 0xFFFFFFFF801ECDD4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECDD4 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3AC0)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECE24; return;
                } else {
                    cur_pc = 0x801ECDE4;
                }
            }
            0x801ECDE4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECE24; return;
                } else {
                    cur_pc = 0x801ECDF8;
                }
            }
            0x801ECDF8 => {
                cyc += 9;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r[14] | 0xDu64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[8] | n.r[9];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ECE1Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECE1C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC0), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x801ECE24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ece24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECE24 => {
                cyc += 12;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[12] = n.r[5] | 0x15u64;
                n.r[5] = n.r[12];
                n.r[11] = n.r[5] | n.r[1];
                n.r[5] = n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ECE54u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ECE54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801ECE68u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801ECE68 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC4), 0u64 as u8);
                cur_pc = 0x801ECE78;
            }
            0x801ECE78 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECC9C; return;
                } else {
                    cur_pc = 0x801ECE8C;
                }
            }
            0x801ECE8C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ECE9C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x801ECEA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECEA4 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[9] = n.r[8] & 0x81u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECF40; return;
                } else {
                    cur_pc = 0x801ECED0;
                }
            }
            0x801ECED0 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[12] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801ECF20;
                } else {
                    cur_pc = 0x801ECEF4;
                }
            }
            0x801ECEF4 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x801ECF20;
                } else {
                    cur_pc = 0x801ECF0C;
                }
            }
            0x801ECF0C => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801ECF20;
                } else {
                    cur_pc = 0x801ECF14;
                }
            }
            0x801ECF14 => {
                cyc += 3;
                n.r[13] = 0x80u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[25] as u32, n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECF40; return;
                } else {
                    cur_pc = 0x801ECF20;
                }
            }
            0x801ECF20 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0x1u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x706C), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x801ECF40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecf40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECF40 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ECEA4; return;
                } else {
                    cur_pc = 0x801ECF54;
                }
            }
            0x801ECF54 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ECF5C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                cur_pc = 0x801ECF64;
            }
            0x801ECF64 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF849C)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[8] as u32, n.r[1] as u32);
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x4), n.r[1] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as u64;
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ECFCCu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            0x801ECFCC => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED008; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ECFE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ecfe8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ECFE8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEC20)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEC08)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEBDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED008u64;
                n.r[7] = 0x568u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801ED008 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x30), 0u64 as u8);
                cur_pc = 0x801ED00C;
            }
            0x801ED00C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801ED058;
                } else {
                    cur_pc = 0x801ED038;
                }
            }
            0x801ED038 => {
                cyc += 6;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801ED058;
                } else {
                    cur_pc = 0x801ED050;
                }
            }
            0x801ED050 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ED05C;
                } else {
                    cur_pc = 0x801ED058;
                }
            }
            0x801ED058 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801ED05C;
            }
            0x801ED05C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED1CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED064; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed064(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED064 => {
                cyc += 11;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[24] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED1CC; return;
                } else {
                    cur_pc = 0x801ED090;
                }
            }
            0x801ED090 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED1CC; return;
                } else {
                    cur_pc = 0x801ED098;
                }
            }
            0x801ED098 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED1CC; return;
                } else {
                    cur_pc = 0x801ED0A0;
                }
            }
            0x801ED0A0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED1CC; return;
                } else {
                    cur_pc = 0x801ED0A8;
                }
            }
            0x801ED0A8 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3AC4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                let b_taken = n.r[25] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED114; return;
                } else {
                    cur_pc = 0x801ED0CC;
                }
            }
            0x801ED0CC => {
                cyc += 11;
                n.r[11] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = n.r[11] | 0x8u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[10] | n.r[13];
                n.r[1] = 0x1000000u64;
                n.r[15] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF801ED0F8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ED0F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801ED10Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801ED10C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED134; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED114; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed114(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED114 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED134u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            0x801ED134 => {
                cyc += 17;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8C44)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEC2C)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[15] as u16);
                n.r[31] = 0xFFFFFFFF801ED178u64;
                n.r[6] = n.r[15];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801ED178 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[24] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4B81)) as u64;
                n.r[31] = 0xFFFFFFFF801ED19Cu64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.cycles = cyc; n.pc = 0x801EF2BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed19c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED19C => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x31), n.r[2] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x18), n.r[25] as u8);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_sub(0x1)) as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_sub(0x1), n.r[9] as u8);
                cur_pc = 0x801ED1CC;
            }
            0x801ED1CC => {
                cyc += 6;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = n.r[14] & 0xFFu64;
                n.r[1] = if (n.r[11] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED00C; return;
                } else {
                    cur_pc = 0x801ED1E4;
                }
            }
            0x801ED1E4 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED204u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed204(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED204 => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), 0u32);
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x3C)) as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = n.r8(n.r[10] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[6] = n.r[9];
                n.r[5] = n.r[15];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEC44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801ED250u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed250(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED250 => {
                cyc += 33;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[11] as u32) as u64;
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0xA), n.r[25] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0xCu64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x3C)) as u64;
                n.r[12] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEC58)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[9] = n.lo;
                n.r[10] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3F), n.r[10] as u8);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0xC)) as u64;
                n.r[13] = n.r[10] & 0xFFu64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0xC), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF801ED2D4u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801ED2D4 => {
                cyc += 7;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[11] = 0x140u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.r[12] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[9] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED2F8; return;
                } else {
                    cur_pc = 0x801ED2F0;
                }
            }
            0x801ED2F0 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801ED2F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed2f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED2F8 => {
                cyc += 3;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801ED390;
                } else {
                    cur_pc = 0x801ED304;
                }
            }
            0x801ED304 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x14AC)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0x33u64;
                n.r[12] = n.r[11] | 0x100u64;
                n.w16((n.r[8] as u32).wrapping_add(0x14AC), n.r[12] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2AE2), n.r[15] as u16);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2AD0), n.r[24] as u8);
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x801ED384;
            }
            0x801ED384 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801ED304; return; }
                    cur_pc = 0x801ED304;
                } else {
                    cur_pc = 0x801ED390;
                }
            }
            0x801ED390 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED3FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED3A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed3a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED3A0 => {
                cyc += 23;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0x14AC)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFEFFu64;
                n.r[12] = n.r[25] & n.r[1];
                n.w16((n.r[13] as u32).wrapping_add(0x14AC), n.r[12] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2AD0), 0u64 as u8);
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801ED3A0; return; }
                    cur_pc = 0x801ED3A0;
                } else {
                    cur_pc = 0x801ED3FC;
                }
            }
            0x801ED3FC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x801ED400;
            }
            0x801ED400 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5480)) as i32 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEC64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED42Cu64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x42)) as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed42c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED42C => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5480)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2B48), n.r[11] as u32);
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED400; return;
                } else {
                    cur_pc = 0x801ED46C;
                }
            }
            0x801ED46C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ED480 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801ED488;
            }
            0x801ED488 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x20u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801ED488; return; }
                    cur_pc = 0x801ED488;
                } else {
                    cur_pc = 0x801ED4B0;
                }
            }
            0x801ED4B0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ED4B8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801ED4C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed4c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED4C0 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[8] = n.r16((n.r[25] as u32).wrapping_add(0xA)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED500u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            0x801ED500 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x801ED53C;
                } else {
                    cur_pc = 0x801ED51C;
                }
            }
            0x801ED51C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFECB8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFECA0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEC74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED53Cu64;
                n.r[7] = 0x5C0u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801ED53C => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x26), 0u64 as u8);
                cur_pc = 0x801ED540;
            }
            0x801ED540 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED58C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED56C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed56c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED56C => {
                cyc += 6;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801ED58C;
                } else {
                    cur_pc = 0x801ED584;
                }
            }
            0x801ED584 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ED590;
                } else {
                    cur_pc = 0x801ED58C;
                }
            }
            0x801ED58C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801ED590;
            }
            0x801ED590 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED6EC; return;
                } else {
                    cur_pc = 0x801ED598;
                }
            }
            0x801ED598 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED6EC; return;
                } else {
                    cur_pc = 0x801ED5A8;
                }
            }
            0x801ED5A8 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED6EC; return;
                } else {
                    cur_pc = 0x801ED5B0;
                }
            }
            0x801ED5B0 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED6EC; return;
                } else {
                    cur_pc = 0x801ED5B8;
                }
            }
            0x801ED5B8 => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3AC4)) as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[10];
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED638; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED5F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed5f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED5F0 => {
                cyc += 11;
                n.r[8] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = n.r[8] | 0x8u64;
                n.r[12] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[11] | n.r[12];
                n.r[1] = 0x1000000u64;
                n.r[25] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF801ED61Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801ED61C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801ED630u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801ED630 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED658; return;
                } else {
                    cur_pc = 0x801ED638;
                }
            }
            0x801ED638 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED658u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED658 => {
                cyc += 23;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x92)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[13] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[11] as u32).wrapping_add(0x91)) as u64;
                n.r[24] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF801ED6B4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EF2BC; return;
            }
            0x801ED6B4 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[2] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                n.w8((n.r[13] as u32).wrapping_add(0x18), n.r[25] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x801ED6EC;
                } else {
                    cur_pc = 0x801ED6DC;
                }
            }
            0x801ED6DC => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0xA), n.r[8] as u16);
                cur_pc = 0x801ED6EC;
            }
            0x801ED6EC => {
                cyc += 6;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = n.r[11] & 0xFFu64;
                n.r[1] = if (n.r[14] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED704; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed704(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED704 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4EF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801ED724u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801ED480; return;
            }
            0x801ED724 => {
                cyc += 20;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), 0u32);
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = 0xCu64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFECC4)) as i32 as i64 as u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[11] as u8);
                n.r[14] = n.r8((n.r[24] as u32).wrapping_add(0xC)) as u64;
                n.r[9] = n.r[11] & 0xFFu64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xC), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF801ED774u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801ED774 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ED790 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF801ED7A0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x801F4E70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed7a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED7A0 => {
                cyc += 24;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5960), 0u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5964), 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5968));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), 0u64 as u16);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AFC)) as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x5978), n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801ED800 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x8000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED874; return;
                } else {
                    cur_pc = 0x801ED838;
                }
            }
            0x801ED838 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[8] = n.r[25] & 0x8000u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED84C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed84c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED84C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x5D98)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801ED874;
                } else {
                    cur_pc = 0x801ED85C;
                }
            }
            0x801ED85C => {
                cyc += 7;
                n.r[10] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5960), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0x3u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5964), n.r[11] as u32);
                cur_pc = 0x801ED874;
            }
            0x801ED874 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x5960)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ED8A4;
                } else {
                    cur_pc = 0x801ED884;
                }
            }
            0x801ED884 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED95C; return;
                } else {
                    cur_pc = 0x801ED88C;
                }
            }
            0x801ED88C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED988; return;
                } else {
                    cur_pc = 0x801ED894;
                }
            }
            0x801ED894 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    cur_pc = 0x801ED89C;
                }
            }
            0x801ED89C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    cur_pc = 0x801ED8A4;
                }
            }
            0x801ED8A4 => {
                cyc += 18;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[12] = ((n.r[4] as u32) << 14) as i32 as i64 as u64;
                n.r[4] = n.r[12];
                n.r[13] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.divu(n.r[4] as u32, n.r[1] as u32);
                n.r[14] = n.lo;
                n.r[4] = n.r[14];
                n.r[1] = 0x5Au64;
                n.divu(n.r[4] as u32, n.r[1] as u32);
                n.r[15] = n.lo;
                n.r[4] = n.r[15];
                n.r[31] = 0xFFFFFFFF801ED8ECu64;
                n.cycles = cyc; n.pc = 0x802D9830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed8ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED8EC => {
                cyc += 18;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x1298));
                n.fpu_w(33, 6, 4);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1290));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(2, 10, 6, 8);
                n.fpu_d(3, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x1288));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(62, 0, 8, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    cur_pc = 0x801ED934;
                }
            }
            0x801ED934 => {
                cyc += 10;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x1280));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0x1u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5960), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x91u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5970), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    cur_pc = 0x801ED95C;
                }
            }
            0x801ED95C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5970)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[16] = if n.r[8] < 0x1u64 { 1 } else { 0 };
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5970), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    cur_pc = 0x801ED978;
                }
            }
            0x801ED978 => {
                cyc += 4;
                n.r[10] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5960), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801ED9AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801ED988; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ed988(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801ED988 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x1278));
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x596C));
                cur_pc = 0x801ED9AC;
            }
            0x801ED9AC => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x5964)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801ED9DC;
                } else {
                    cur_pc = 0x801ED9BC;
                }
            }
            0x801ED9BC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x801EDA10;
                } else {
                    cur_pc = 0x801ED9C4;
                }
            }
            0x801ED9C4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDA70; return;
                } else {
                    cur_pc = 0x801ED9CC;
                }
            }
            0x801ED9CC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB00; return;
                } else {
                    cur_pc = 0x801ED9D4;
                }
            }
            0x801ED9D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801ED9DC;
                }
            }
            0x801ED9DC => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801ED9F0;
                }
            }
            0x801ED9F0 => {
                cyc += 8;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5964), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDA10;
                }
            }
            0x801EDA10 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDA38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDA28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eda28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDA28 => {
                cyc += 4;
                n.r[15] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x801EDA4C;
                } else {
                    cur_pc = 0x801EDA38;
                }
            }
            0x801EDA38 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), n.r[25] as u16);
                cur_pc = 0x801EDA4C;
            }
            0x801EDA4C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xC8u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDA60;
                }
            }
            0x801EDA60 => {
                cyc += 4;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5964), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDA70;
                }
            }
            0x801EDA70 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801EDA8C;
                } else {
                    cur_pc = 0x801EDA84;
                }
            }
            0x801EDA84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x801EDAA0;
                } else {
                    cur_pc = 0x801EDA8C;
                }
            }
            0x801EDA8C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5974), n.r[13] as u16);
                cur_pc = 0x801EDAA0;
            }
            0x801EDAA0 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDAC8; return;
                } else {
                    cur_pc = 0x801EDAB8;
                }
            }
            0x801EDAB8 => {
                cyc += 4;
                n.r[24] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDADC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDAC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edac8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDAC8 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), n.r[8] as u16);
                cur_pc = 0x801EDADC;
            }
            0x801EDADC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x122u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDAF0;
                }
            }
            0x801EDAF0 => {
                cyc += 4;
                n.r[10] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5964), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDB00;
                }
            }
            0x801EDB00 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801EDB1C;
                } else {
                    cur_pc = 0x801EDB14;
                }
            }
            0x801EDB14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x801EDB30;
                } else {
                    cur_pc = 0x801EDB1C;
                }
            }
            0x801EDB1C => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5976), n.r[14] as u16);
                cur_pc = 0x801EDB30;
            }
            0x801EDB30 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDB58; return;
                } else {
                    cur_pc = 0x801EDB40;
                }
            }
            0x801EDB40 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x8000000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801EDB58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edb58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDB58 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    cur_pc = 0x801EDB78;
                } else {
                    cur_pc = 0x801EDB68;
                }
            }
            0x801EDB68 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EE180; return;
                } else {
                    cur_pc = 0x801EDB78;
                }
            }
            0x801EDB78 => {
                cyc += 31;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x9Cu64;
                n.r[15] = 0x18u64;
                n.r[24] = 0x1Au64;
                n.r[25] = 0x1Au64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7B48)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7B50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[10] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EDBFC;
                } else {
                    cur_pc = 0x801EDBF4;
                }
            }
            0x801EDBF4 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EDBFC;
            }
            0x801EDBFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EDC04u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edc04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDC04 => {
                cyc += 24;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0x9Du64;
                n.r[12] = 0xCBu64;
                n.r[13] = 0x16u64;
                n.r[14] = 0x16u64;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7B44)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7B4C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EDC6C;
                } else {
                    cur_pc = 0x801EDC64;
                }
            }
            0x801EDC64 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EDC6C;
            }
            0x801EDC6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EDC74u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801EDC74 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7D48)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDD10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDC98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edc98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDC98 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7E40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r8(n.r[14] as u32) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5980), n.r[17] as u8);
                n.r[1] = 0x20u64;
                let b_taken = n.r[17] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EDCE0;
                } else {
                    cur_pc = 0x801EDCD4;
                }
            }
            0x801EDCD4 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[24] as u32);
                cur_pc = 0x801EDCE0;
            }
            0x801EDCE0 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7D48)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EDC98; return; }
                    cur_pc = 0x801EDC98;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDD10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edd10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDD10 => {
                cyc += 16;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7E40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x597F), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDDBC; return;
                } else {
                    cur_pc = 0x801EDD50;
                }
            }
            0x801EDD50 => {
                cyc += 27;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7E40)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5978)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7E40)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5998), n.r[15] as u8);
                n.r[12] = n.r8(n.r[13] as u32) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EDD50; return; }
                    cur_pc = 0x801EDD50;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDDBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eddbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDDBC => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5998), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF801EDDE0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5980)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801EDDE0 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (14i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EDE04;
                } else {
                    cur_pc = 0x801EDDEC;
                }
            }
            0x801EDDEC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801EDDF8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5998)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801EDDF8 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (14i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EDE10;
                } else {
                    cur_pc = 0x801EDE04;
                }
            }
            0x801EDE04 => {
                cyc += 3;
                n.r[25] = 0x1Du64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDE18; return;
                } else {
                    cur_pc = 0x801EDE10;
                }
            }
            0x801EDE10 => {
                cyc += 3;
                n.r[10] = 0x21u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801EDE18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ede18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDE18 => {
                cyc += 22;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0x9Du64;
                n.r[11] = 0x58u64;
                n.r[13] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5980)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[24] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EDE78;
                } else {
                    cur_pc = 0x801EDE70;
                }
            }
            0x801EDE70 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EDE78;
            }
            0x801EDE78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EDE80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ede80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDE80 => {
                cyc += 22;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0x9Du64;
                n.r[14] = 0x76u64;
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5998)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[11] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EDEE0;
                } else {
                    cur_pc = 0x801EDED8;
                }
            }
            0x801EDED8 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EDEE0;
            }
            0x801EDEE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EDEE8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801EDEE8 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7B40)) as i8 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59B0), n.r[24] as u16);
                n.r[14] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDF40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EDF20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edf20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDF20 => {
                cyc += 9;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0xFFFFFFE2)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59B0), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7B40), n.r[11] as u8);
                cur_pc = 0x801EDF40;
            }
            0x801EDF40 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EDF70; return;
                } else {
                    cur_pc = 0x801EDF50;
                }
            }
            0x801EDF50 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7B40)) as i8 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59B0), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7B40), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x801EDF70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edf70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDF70 => {
                cyc += 25;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[24] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[12] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x14u64;
                n.r[10] = 0x1Au64;
                n.r[9] = 0x1Au64;
                n.r[13] = 0x1u64;
                n.r[11] = 0xFFu64;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7B48)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7B50)) as i32 as i64 as u64;
                cur_pc = 0x801EDFD0;
            }
            0x801EDFD0 => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                cur_pc = 0x801EDFF0;
            }
            0x801EDFF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EDFF8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801edff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EDFF8 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x5974)) as i16 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[24] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0xC8u64;
                n.r[9] = 0x16u64;
                n.r[13] = 0x16u64;
                n.r[11] = 0x1u64;
                n.r[12] = 0xFFu64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7B44)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7B4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x801EE078; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

