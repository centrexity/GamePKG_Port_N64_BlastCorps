// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801EF090 {
            if v_pc < 0x801EE808 {
                if v_pc < 0x801EE3F4 {
                    if v_pc < 0x801EE204 {
                        if v_pc >= 0x801EE078 && v_pc <= 0x801EE080 { f_801ee078(n); }
                        else                         if v_pc >= 0x801EE100 && v_pc <= 0x801EE100 { f_801ee100(n); }
                        else                         if v_pc >= 0x801EE180 && v_pc <= 0x801EE1F0 { f_801ee180(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EE204 && v_pc <= 0x801EE2A8 { f_801ee204(n); }
                        else                         if v_pc >= 0x801EE2B4 && v_pc <= 0x801EE348 { f_801ee2b4(n); }
                        else                         if v_pc >= 0x801EE34C && v_pc <= 0x801EE3EC { f_801ee34c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EE5AC {
                        if v_pc >= 0x801EE3F4 && v_pc <= 0x801EE44C { f_801ee3f4(n); }
                        else                         if v_pc >= 0x801EE494 && v_pc <= 0x801EE4F8 { f_801ee494(n); }
                        else                         if v_pc >= 0x801EE52C && v_pc <= 0x801EE52C { f_801ee52c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EE5AC && v_pc <= 0x801EE5AC { f_801ee5ac(n); }
                        else                         if v_pc >= 0x801EE62C && v_pc <= 0x801EE6AC { f_801ee62c(n); }
                        else                         if v_pc >= 0x801EE6D0 && v_pc <= 0x801EE75C { f_801ee6d0(n); }
                        else                         if v_pc >= 0x801EE77C && v_pc <= 0x801EE800 { f_801ee77c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801EEC54 {
                    if v_pc < 0x801EE9FC {
                        if v_pc >= 0x801EE808 && v_pc <= 0x801EE888 { f_801ee808(n); }
                        else                         if v_pc >= 0x801EE8A8 && v_pc <= 0x801EE8FC { f_801ee8a8(n); }
                        else                         if v_pc >= 0x801EE950 && v_pc <= 0x801EE9EC { f_801ee950(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EE9FC && v_pc <= 0x801EEA84 { f_801ee9fc(n); }
                        else                         if v_pc >= 0x801EEA90 && v_pc <= 0x801EEB14 { f_801eea90(n); }
                        else                         if v_pc >= 0x801EEB28 && v_pc <= 0x801EEBB4 { f_801eeb28(n); }
                        else                         if v_pc >= 0x801EEBC8 && v_pc <= 0x801EEC4C { f_801eebc8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EEE28 {
                        if v_pc >= 0x801EEC54 && v_pc <= 0x801EECC0 { f_801eec54(n); }
                        else                         if v_pc >= 0x801EECD4 && v_pc <= 0x801EED48 { f_801eecd4(n); }
                        else                         if v_pc >= 0x801EED7C && v_pc <= 0x801EEE1C { f_801eed7c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EEE28 && v_pc <= 0x801EEEC0 { f_801eee28(n); }
                        else                         if v_pc >= 0x801EEED4 && v_pc <= 0x801EEF30 { f_801eeed4(n); }
                        else                         if v_pc >= 0x801EEF6C && v_pc <= 0x801EF000 { f_801eef6c(n); }
                        else                         if v_pc >= 0x801EF014 && v_pc <= 0x801EF064 { f_801ef014(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801EF800 {
                if v_pc < 0x801EF458 {
                    if v_pc < 0x801EF284 {
                        if v_pc >= 0x801EF090 && v_pc <= 0x801EF138 { f_801ef090(n); }
                        else                         if v_pc >= 0x801EF140 && v_pc <= 0x801EF1C8 { f_801ef140(n); }
                        else                         if v_pc >= 0x801EF1E0 && v_pc <= 0x801EF278 { f_801ef1e0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EF284 && v_pc <= 0x801EF30C { f_801ef284(n); }
                        else                         if v_pc >= 0x801EF320 && v_pc <= 0x801EF380 { f_801ef320(n); }
                        else                         if v_pc >= 0x801EF3C4 && v_pc <= 0x801EF414 { f_801ef3c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EF5D0 {
                        if v_pc >= 0x801EF458 && v_pc <= 0x801EF4C8 { f_801ef458(n); }
                        else                         if v_pc >= 0x801EF4F0 && v_pc <= 0x801EF538 { f_801ef4f0(n); }
                        else                         if v_pc >= 0x801EF59C && v_pc <= 0x801EF59C { f_801ef59c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EF5D0 && v_pc <= 0x801EF5D0 { f_801ef5d0(n); }
                        else                         if v_pc >= 0x801EF650 && v_pc <= 0x801EF650 { f_801ef650(n); }
                        else                         if v_pc >= 0x801EF6D0 && v_pc <= 0x801EF6D0 { f_801ef6d0(n); }
                        else                         if v_pc >= 0x801EF750 && v_pc <= 0x801EF7C8 { f_801ef750(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801EFC14 {
                    if v_pc < 0x801EF9E0 {
                        if v_pc >= 0x801EF800 && v_pc <= 0x801EF880 { f_801ef800(n); }
                        else                         if v_pc >= 0x801EF884 && v_pc <= 0x801EF920 { f_801ef884(n); }
                        else                         if v_pc >= 0x801EF934 && v_pc <= 0x801EF9D8 { f_801ef934(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EF9E0 && v_pc <= 0x801EFA7C { f_801ef9e0(n); }
                        else                         if v_pc >= 0x801EFA90 && v_pc <= 0x801EFB18 { f_801efa90(n); }
                        else                         if v_pc >= 0x801EFB2C && v_pc <= 0x801EFB84 { f_801efb2c(n); }
                        else                         if v_pc >= 0x801EFB98 && v_pc <= 0x801EFC04 { f_801efb98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EFDF8 {
                        if v_pc >= 0x801EFC14 && v_pc <= 0x801EFC94 { f_801efc14(n); }
                        else                         if v_pc >= 0x801EFCA4 && v_pc <= 0x801EFD4C { f_801efca4(n); }
                        else                         if v_pc >= 0x801EFD50 && v_pc <= 0x801EFD78 { f_801efd50(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EFDF8 && v_pc <= 0x801EFE90 { f_801efdf8(n); }
                        else                         if v_pc >= 0x801EFE94 && v_pc <= 0x801EFF10 { f_801efe94(n); }
                        else                         if v_pc >= 0x801EFF14 && v_pc <= 0x801EFF90 { f_801eff14(n); }
                        else                         if v_pc >= 0x801EFF94 && v_pc <= 0x801EFFC0 { f_801eff94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801EE078 || nxt > 0x801EFFC0 { return; }
    }
}

pub fn f_801ee078(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE078 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE080u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801EE080 => {
                cyc += 32;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0xA0u64;
                n.r[9] = 0x55u64;
                n.r[11] = 0x1u64;
                n.r[12] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5980)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801EE100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee100(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE100 => {
                cyc += 32;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x59B0)) as i16 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x5976)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0xA0u64;
                n.r[9] = 0x73u64;
                n.r[11] = 0x1u64;
                n.r[12] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5998)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801EE180u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee180(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE180 => {
                cyc += 23;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0x40280000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5968));
                n.fpu_s(33, 16, 10, 0);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(1, 8, 6, 4);
                n.fpu_d(0, 18, 16, 8);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x5968));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1270));
                n.fpu_s(33, 4, 6, 0);
                n.fpu_d(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801EE1F0;
                } else {
                    cur_pc = 0x801EE1DC;
                }
            }
            0x801EE1DC => {
                cyc += 6;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1268));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(1, 8, 4, 16);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x5968));
                cur_pc = 0x801EE1F0;
            }
            0x801EE1F0 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x42200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EE2B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EE204; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee204(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE204 => {
                cyc += 16;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x457A0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE244u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            0x801EE244 => {
                cyc += 22;
                n.r[1] = 0x43C80000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(10, 0u32);
                n.r[6] = 0x40A00000u64;
                n.r[7] = 0x40E00000u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF801EE29Cu64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            0x801EE29C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE2A8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5998; return;
            }
            0x801EE2A8 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE2B4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee2b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE2B4 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0x41000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.fpu_s(3, 6, 8, 18);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1300)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(6);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF801EE2E4u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x801EE2E4 => {
                cyc += 13;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x83)) as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF82D0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x5968)) as i32 as i64 as u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF801EE318u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801EE318 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x596C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x1260));
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EE34C; return;
                } else {
                    cur_pc = 0x801EE33C;
                }
            }
            0x801EE33C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE348u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4FBC; return;
            }
            0x801EE348 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801EE34C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee34c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE34C => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as i32) >> 3) as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EE390 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EE398 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[15] = n.r[14] ^ 0x1u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x801EE3B4;
            }
            0x801EE3B4 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F80), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7F7C), 0u32);
                n.r[24] = n.lo;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801EE3ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802A5720; return;
            }
            0x801EE3EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE3F4u64;
                n.cycles = cyc; n.pc = 0x8025B2B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee3f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE3F4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[11];
                if b_taken {
                    cur_pc = 0x801EE428;
                } else {
                    cur_pc = 0x801EE408;
                }
            }
            0x801EE408 => {
                cyc += 4;
                n.r[4] = n.r[11] | 0x8000u64;
                n.r[12] = n.r[4] | 0x2000u64;
                n.r[31] = 0xFFFFFFFF801EE418u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x801EE418 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE420u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x801EE420 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x59C0), 0u32);
                cur_pc = 0x801EE428;
            }
            0x801EE428 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x59C0)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EE444;
                } else {
                    cur_pc = 0x801EE43C;
                }
            }
            0x801EE43C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE444u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x801EE444 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE44Cu64;
                n.cycles = cyc; n.pc = 0x80259450; return;
            }
            0x801EE44C => {
                cyc += 18;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE494u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee494(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE494 => {
                cyc += 25;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[10] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[13] = n.r[13] | 0x6u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBC000000u64;
                n.r[8] = n.r[8] | 0x806u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801EE4F8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x801EE4F8 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x406u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801EE52Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee52c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE52C => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0x6000000u64;
                n.r[10] = 0x1000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0x1000000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0x300000u64;
                n.r[1] = 0x20000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFF100000u64;
                n.r[24] = n.r[24] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801EE5AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee5ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE5AC => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF7000000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = 0x10000u64;
                n.r[11] = n.r[11] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801EE62C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee62c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE62C => {
                cyc += 33;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF64F0000u64;
                n.r[15] = n.r[15] | 0xC3BCu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                cur_pc = 0x801EE6AC;
            }
            0x801EE6AC => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[14] = n.lo;
                n.r[5] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE6D0u64;
                n.cycles = cyc; n.pc = 0x8026BBD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee6d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE6D0 => {
                cyc += 30;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE9000000u64;
                n.r[13] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 3) as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EE77C; return;
                } else {
                    cur_pc = 0x801EE748;
                }
            }
            0x801EE748 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801EE75Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801EE75C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EE748; return; }
                    cur_pc = 0x801EE748;
                } else {
                    n.cycles = cyc; n.pc = 0x801EE77C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE77C => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801EE7CC;
                } else {
                    cur_pc = 0x801EE79C;
                }
            }
            0x801EE79C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE7A4u64;
                n.cycles = cyc; n.pc = 0x802A57AC; return;
            }
            0x801EE7A4 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EE79C; return; }
                    cur_pc = 0x801EE79C;
                } else {
                    cur_pc = 0x801EE7CC;
                }
            }
            0x801EE7CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE7D4u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x801EE7D4 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x59C0)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x59C0), n.r[14] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EE800 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801EE808; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee808(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE808 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1584)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1587)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1586)) as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1585)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                cur_pc = 0x801EE880;
            }
            0x801EE880 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1588)) as u64;
                cur_pc = 0x801EE888;
            }
            0x801EE888 => {
                cyc += 8;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEDB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801EE8A8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee8a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE8A8 => {
                cyc += 21;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1595)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1596)) as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x1594)) as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1597)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1598)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x15A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEDF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF801EE8FCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801EE8FC => {
                cyc += 21;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1575)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1576)) as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x1574)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1577)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1578)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x157C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1580)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEE40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF801EE950u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee950(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE950 => {
                cyc += 21;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1565)) as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1566)) as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x1564)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1567)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1568)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x156C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1570)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEE88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF801EE9A4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801EE9A4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEED0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EE9B8u64;
                n.r[5] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801EE9B8 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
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
                    n.cycles = cyc; n.pc = 0x801EEAC8; return;
                } else {
                    cur_pc = 0x801EE9E4;
                }
            }
            0x801EE9E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EE9ECu64;
                n.cycles = cyc; n.pc = 0x802852EC; return;
            }
            0x801EE9EC => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEAB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EE9FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ee9fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EE9FC => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEAB0; return;
                } else {
                    cur_pc = 0x801EEA08;
                }
            }
            0x801EEA08 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x64u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EEA28;
                } else {
                    cur_pc = 0x801EEA18;
                }
            }
            0x801EEA18 => {
                cyc += 4;
                n.r[15] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x801EEA74;
                } else {
                    cur_pc = 0x801EEA28;
                }
            }
            0x801EEA28 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x5Au64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EEA48;
                } else {
                    cur_pc = 0x801EEA38;
                }
            }
            0x801EEA38 => {
                cyc += 4;
                n.r[25] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x801EEA74;
                } else {
                    cur_pc = 0x801EEA48;
                }
            }
            0x801EEA48 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x46u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EEA68;
                } else {
                    cur_pc = 0x801EEA58;
                }
            }
            0x801EEA58 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x801EEA74;
                } else {
                    cur_pc = 0x801EEA68;
                }
            }
            0x801EEA68 => {
                cyc += 4;
                n.r[10] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[10] as u8);
                cur_pc = 0x801EEA74;
            }
            0x801EEA74 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEAA0; return;
                } else {
                    cur_pc = 0x801EEA84;
                }
            }
            0x801EEA84 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801EEA90u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEEDC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eea90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEA90 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0xA)) as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0xA), n.r[14] as u16);
                cur_pc = 0x801EEAA0;
            }
            0x801EEAA0 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1585), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x801EEAB8;
                } else {
                    cur_pc = 0x801EEAB0;
                }
            }
            0x801EEAB0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), 0u64 as u8);
                cur_pc = 0x801EEAB8;
            }
            0x801EEAB8 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1586)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x801EEAE0;
                } else {
                    cur_pc = 0x801EEAC8;
                }
            }
            0x801EEAC8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[31] = 0xFFFFFFFF801EEADCu64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.cycles = cyc; n.pc = 0x801EEDB4; return;
            }
            0x801EEADC => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[2] as u8);
                cur_pc = 0x801EEAE0;
            }
            0x801EEAE0 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEEE8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x27EC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EEB14u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB980)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801EEB14 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEDA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EEB28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eeb28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEB28 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEDA0; return;
                } else {
                    cur_pc = 0x801EEB34;
                }
            }
            0x801EEB34 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    cur_pc = 0x801EEB58;
                } else {
                    cur_pc = 0x801EEB48;
                }
            }
            0x801EEB48 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    cur_pc = 0x801EEB58;
                } else {
                    cur_pc = 0x801EEB50;
                }
            }
            0x801EEB50 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EEB78;
                } else {
                    cur_pc = 0x801EEB58;
                }
            }
            0x801EEB58 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEF30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEF18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEEEC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EEB78u64;
                n.r[7] = 0x5Eu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801EEB78 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[12] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EEBB4;
                } else {
                    cur_pc = 0x801EEBA4;
                }
            }
            0x801EEBA4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x49F0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x14), n.r[24] as u32);
                cur_pc = 0x801EEBB4;
            }
            0x801EEBB4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = if (n.r[9] as i64) < (360i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEC38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EEBC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eebc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEBC8 => {
                cyc += 14;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1586)) as u64;
                n.r[1] = 0x5u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[11] = n.hi;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1596)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF38)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[14] = n.hi;
                n.r[5] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EEC00u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801EEC00 => {
                cyc += 15;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1586)) as u64;
                n.r[1] = 0x5u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[15] = n.hi;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1596)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as u64;
                n.r[25] = n.hi;
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[13] as u16);
                cur_pc = 0x801EEC38;
            }
            0x801EEC38 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0x162u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEC54; return;
                } else {
                    cur_pc = 0x801EEC4C;
                }
            }
            0x801EEC4C => {
                cyc += 3;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0xA), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x801EEC54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eec54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEC54 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xCu64;
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as u64;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0xC)) as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[1] = if (n.r[10] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EEC94;
                } else {
                    cur_pc = 0x801EEC78;
                }
            }
            0x801EEC78 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w8(n.r[13] as u32, n.r[8] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xC), n.r[12] as u8);
                cur_pc = 0x801EEC94;
            }
            0x801EEC94 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x706C)) as u64;
                n.r[25] = n.r[24] & 0x81u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EECD4; return;
                } else {
                    cur_pc = 0x801EECC0;
                }
            }
            0x801EECC0 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1585)) as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x92), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x801EECD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eecd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EECD4 => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1585)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D5)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EED7C; return;
                } else {
                    cur_pc = 0x801EED1C;
                }
            }
            0x801EED1C => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EED7C; return;
                } else {
                    cur_pc = 0x801EED48;
                }
            }
            0x801EED48 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8C44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = n.r8(n.r[25] as u32) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x801EED7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eed7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EED7C => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x18), n.r[10] as u8);
                n.r[31] = 0xFFFFFFFF801EEDA0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8DCC; return;
            }
            0x801EEDA0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EEDB4 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEE5C; return;
                } else {
                    cur_pc = 0x801EEE1C;
                }
            }
            0x801EEE1C => {
                cyc += 3;
                n.r[1] = 0x8000000u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEE5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EEE28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eee28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEE28 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x801EEE5C;
                } else {
                    cur_pc = 0x801EEE34;
                }
            }
            0x801EEE34 => {
                cyc += 4;
                n.r[15] = n.r8(n.r[11] as u32) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EEE5C;
                } else {
                    cur_pc = 0x801EEE44;
                }
            }
            0x801EEE44 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF801EEE50u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80286038; return;
            }
            0x801EEE50 => {
                cyc += 3;
                n.r[16] = n.r[2];
                n.r[31] = 0xFFFFFFFF801EEE5Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x80295A20; return;
            }
            0x801EEE5C => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    cur_pc = 0x801EEE68;
                }
            }
            0x801EEE68 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    cur_pc = 0x801EEE74;
                }
            }
            0x801EEE74 => {
                cyc += 10;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x80u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x801EEEA4;
                } else {
                    cur_pc = 0x801EEE9C;
                }
            }
            0x801EEE9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1585), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    cur_pc = 0x801EEEA4;
                }
            }
            0x801EEEA4 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEED4; return;
                } else {
                    cur_pc = 0x801EEEC0;
                }
            }
            0x801EEEC0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D4)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1585), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EEED4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eeed4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEED4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    cur_pc = 0x801EEEE8;
                }
            }
            0x801EEEE8 => {
                cyc += 15;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D4)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x4EF0)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x801EEF30;
                } else {
                    cur_pc = 0x801EEF24;
                }
            }
            0x801EEF24 => {
                cyc += 3;
                n.r[1] = if n.r[11] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EEF6C; return;
                } else {
                    cur_pc = 0x801EEF30;
                }
            }
            0x801EEF30 => {
                cyc += 16;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D4)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x801EEF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eef6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EEF6C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[10] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EEFC4;
                } else {
                    cur_pc = 0x801EEF88;
                }
            }
            0x801EEF88 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x801EEFC4;
                } else {
                    cur_pc = 0x801EEF94;
                }
            }
            0x801EEF94 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r[10];
                n.r[25] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4B81)) as u64;
                n.r[31] = 0xFFFFFFFF801EEFB8u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.cycles = cyc; n.pc = 0x801EF2BC; return;
            }
            0x801EEFB8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x801EEFD4;
                } else {
                    cur_pc = 0x801EEFC4;
                }
            }
            0x801EEFC4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[8] as u32);
                cur_pc = 0x801EEFD4;
            }
            0x801EEFD4 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF020; return;
                } else {
                    cur_pc = 0x801EEFF0;
                }
            }
            0x801EEFF0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF020; return;
                } else {
                    cur_pc = 0x801EF000;
                }
            }
            0x801EF000 => {
                cyc += 5;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[9] = 0x484u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF028; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EF014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF014 => {
                cyc += 3;
                n.r[12] = 0x584u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x801EF028;
                } else {
                    cur_pc = 0x801EF020;
                }
            }
            0x801EF020 => {
                cyc += 3;
                n.r[10] = 0x480u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                cur_pc = 0x801EF028;
            }
            0x801EF028 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF03Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            0x801EF03C => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEF88)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF058u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801EF058 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF1C8; return;
                } else {
                    cur_pc = 0x801EF064;
                }
            }
            0x801EF064 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x2BC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2BC), n.r[15] as u16);
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x1585)) as u64;
                n.r[31] = 0xFFFFFFFF801EF090u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEF90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef090(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF090 => {
                cyc += 25;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1585)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x22)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x14), n.r[13] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[5] = 0u64;
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x2D)) as u64;
                n.r[7] = n.r8((n.r[8] as u32).wrapping_add(0x2C)) as u64;
                n.r[6] = n.r8((n.r[8] as u32).wrapping_add(0x4)) as u64;
                n.r[25] = n.r[15] | 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[8] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF0F4u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801EF0F4 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1A), n.r[2] as u8);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[13] == n.r[9];
                if b_taken {
                    cur_pc = 0x801EF120;
                } else {
                    cur_pc = 0x801EF114;
                }
            }
            0x801EF114 => {
                cyc += 3;
                n.r[11] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF188; return;
                } else {
                    cur_pc = 0x801EF120;
                }
            }
            0x801EF120 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF140; return;
                } else {
                    cur_pc = 0x801EF138;
                }
            }
            0x801EF138 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF150; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EF140; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF140 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801EF15C;
                } else {
                    cur_pc = 0x801EF150;
                }
            }
            0x801EF150 => {
                cyc += 3;
                n.r[14] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x801EF188;
                } else {
                    cur_pc = 0x801EF15C;
                }
            }
            0x801EF15C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EF180;
                } else {
                    cur_pc = 0x801EF178;
                }
            }
            0x801EF178 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                if b_taken {
                    cur_pc = 0x801EF188;
                } else {
                    cur_pc = 0x801EF180;
                }
            }
            0x801EF180 => {
                cyc += 3;
                n.r[25] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                cur_pc = 0x801EF188;
            }
            0x801EF188 => {
                cyc += 17;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7B30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x2AC), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7B20)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x2B0), n.r[14] as u32);
                cur_pc = 0x801EF1C8;
            }
            0x801EF1C8 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x1586)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef1e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF1E0 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x801EF1FC;
            }
            0x801EF1FC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EF220;
                } else {
                    cur_pc = 0x801EF218;
                }
            }
            0x801EF218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF2B4; return;
                } else {
                    cur_pc = 0x801EF220;
                }
            }
            0x801EF220 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF2B0; return;
                } else {
                    cur_pc = 0x801EF23C;
                }
            }
            0x801EF23C => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4B44)) as u64;
                n.r[25] = 0x1u64;
                n.r[8] = ((n.r[25] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = n.r[15] & n.r[8];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF284; return;
                } else {
                    cur_pc = 0x801EF278;
                }
            }
            0x801EF278 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801EF284; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF284 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801EF2B0;
                } else {
                    cur_pc = 0x801EF2A8;
                }
            }
            0x801EF2A8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF23C; return;
                } else {
                    cur_pc = 0x801EF2B0;
                }
            }
            0x801EF2B0 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as i8 as i64 as u64;
                cur_pc = 0x801EF2B4;
            }
            0x801EF2B4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EF2BC => {
                cyc += 7;
                n.r[5] = n.r[5] & 0xFFu64;
                n.r[14] = ((n.r[5] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x801EF2D4;
            }
            0x801EF2D4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[24] as u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x30)) as u64;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.r[6] = n.r[6] & 0xFFu64;
                n.r[1] = if (n.r[25] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[6] as i64) < (12i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801EF30C;
                } else {
                    cur_pc = 0x801EF2F8;
                }
            }
            0x801EF2F8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EF30C;
                } else {
                    cur_pc = 0x801EF300;
                }
            }
            0x801EF300 => {
                cyc += 3;
                n.r[8] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF374; return;
                } else {
                    cur_pc = 0x801EF30C;
                }
            }
            0x801EF30C => {
                cyc += 5;
                n.r[9] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x32)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF32C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EF320; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF320 => {
                cyc += 3;
                n.r[11] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x801EF374;
                } else {
                    cur_pc = 0x801EF32C;
                }
            }
            0x801EF32C => {
                cyc += 5;
                n.r[12] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x34)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EF34C;
                } else {
                    cur_pc = 0x801EF340;
                }
            }
            0x801EF340 => {
                cyc += 3;
                n.r[14] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x801EF374;
                } else {
                    cur_pc = 0x801EF34C;
                }
            }
            0x801EF34C => {
                cyc += 5;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EF36C;
                } else {
                    cur_pc = 0x801EF360;
                }
            }
            0x801EF360 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x801EF374;
                } else {
                    cur_pc = 0x801EF36C;
                }
            }
            0x801EF36C => {
                cyc += 3;
                n.r[8] = 0x5u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[8] as u8);
                cur_pc = 0x801EF374;
            }
            0x801EF374 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EF380 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0x490000u64;
                n.r[15] = 0x490000u64;
                n.r[25] = 0x490000u64;
                n.r[8] = 0x490000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF5A0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF970)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF970)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFFA70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801EF3C4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4E70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF3C4 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EF3E4;
                } else {
                    cur_pc = 0x801EF3D4;
                }
            }
            0x801EF3D4 => {
                cyc += 4;
                n.r[11] = 0x5Au64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59D0), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x801EF3EC;
                } else {
                    cur_pc = 0x801EF3E4;
                }
            }
            0x801EF3E4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59D0), 0u64 as u16);
                cur_pc = 0x801EF3EC;
            }
            0x801EF3EC => {
                cyc += 10;
                n.r[4] = 0x490000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF5A0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[7] = 0xCu64;
                n.r[31] = 0xFFFFFFFF801EF414u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x801EF414 => {
                cyc += 17;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x59D4), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0x490000u64;
                n.r[24] = 0x1u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[5] = n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF970)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[7] = 0xCu64;
                n.r[31] = 0xFFFFFFFF801EF458u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef458(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF458 => {
                cyc += 21;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x59D8), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59DC), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x59E0));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x59E4));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EF4AC => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[15] = n.r[14] ^ 0x1u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x801EF4C8;
            }
            0x801EF4C8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[16] as u32);
                n.r[24] = n.lo;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF801EF4F0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8028A470; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef4f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF4F0 => {
                cyc += 18;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[11] = n.lo;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF538u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x801EF538 => {
                cyc += 25;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[24] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.r[9] = n.r[9] | 0x6u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0x806u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801EF59Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef59c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF59C => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x406u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801EF5D0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef5d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF5D0 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[24] = 0x1000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[12] = 0x1000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.r[24] = n.r[24] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[8] = 0x300000u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFE000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EF650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef650(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF650 => {
                cyc += 33;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF100000u64;
                n.r[8] = n.r[8] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFC0000u64;
                n.r[24] = n.r[24] | 0xFFFCu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF64F0000u64;
                n.cycles = cyc; n.pc = 0x801EF6D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef6d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF6D0 => {
                cyc += 33;
                n.r[10] = n.r[10] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFF100000u64;
                n.r[15] = n.r[15] | 0x13Fu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EF750; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef750(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF750 => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x59DC)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF800; return;
                } else {
                    cur_pc = 0x801EF784;
                }
            }
            0x801EF784 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.divu(n.r[8] as u32, n.r[1] as u32);
                n.r[9] = n.lo;
                n.r[1] = if n.r[9] < 0xBAu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EF7C8;
                } else {
                    cur_pc = 0x801EF7BC;
                }
            }
            0x801EF7BC => {
                cyc += 3;
                n.r[10] = 0xB9u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x11A), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF804; return;
                } else {
                    cur_pc = 0x801EF7C8;
                }
            }
            0x801EF7C8 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.lo;
                n.w16((n.r[29] as u32).wrapping_add(0x11A), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF804; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EF800; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef800(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF800 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x11A), 0u64 as u16);
                cur_pc = 0x801EF804;
            }
            0x801EF804 => {
                cyc += 32;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x11A)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0x7C0u64;
                n.r[10] = n.r[9] & 0xF800u64;
                n.r[14] = ((n.r[8] as i32) >> 2) as i64 as u64;
                n.r[15] = n.r[14] & 0x3Eu64;
                n.r[13] = n.r[10] | n.r[12];
                n.r[24] = n.r[13] | n.r[15];
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = n.r[24] | 0x1u64;
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = n.r[9] | n.r[25];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF64F0000u64;
                n.r[14] = n.r[14] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                cur_pc = 0x801EF880;
            }
            0x801EF880 => {
                cyc += 2;
                n.r[25] = n.r[25] | 0x1402u64;
                n.cycles = cyc; n.pc = 0x801EF884; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF884 => {
                cyc += 10;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF8ACu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8028A3E4; return;
            }
            0x801EF8AC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF934; return;
                } else {
                    cur_pc = 0x801EF8C0;
                }
            }
            0x801EF8C0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x10u64;
                if b_taken {
                    cur_pc = 0x801EF8FC;
                } else {
                    cur_pc = 0x801EF8D8;
                }
            }
            0x801EF8D8 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EF8FC;
                } else {
                    cur_pc = 0x801EF8E0;
                }
            }
            0x801EF8E0 => {
                cyc += 7;
                n.r[14] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF934; return;
                } else {
                    cur_pc = 0x801EF8FC;
                }
            }
            0x801EF8FC => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x5D98)) as i32 as i64 as u64;
                n.r[24] = 0x4000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                let b_taken = n.r[13] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF934; return;
                } else {
                    cur_pc = 0x801EF920;
                }
            }
            0x801EF920 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x68u64;
                n.r[31] = 0xFFFFFFFF801EF934u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef934(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF934 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x42200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFA1C; return;
                } else {
                    cur_pc = 0x801EF948;
                }
            }
            0x801EF948 => {
                cyc += 16;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF988u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            0x801EF988 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EF9E0; return;
                } else {
                    cur_pc = 0x801EF99C;
                }
            }
            0x801EF99C => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0xFFFFFFFFC3020000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801EF9B4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x801EF9B4 => {
                cyc += 9;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.r[6] = 0x3DCC0000u64;
                n.r[6] = n.r[6] | 0xCCCDu64;
                n.r[5] = 0x420C0000u64;
                n.r[7] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EF9D8u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801EF9D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFA1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EF9E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ef9e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EF9E0 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801EF9F8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x801EF9F8 => {
                cyc += 9;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.r[6] = 0x3DCC0000u64;
                n.r[6] = n.r[6] | 0xCCCDu64;
                n.r[5] = 0xFFFFFFFFC1200000u64;
                n.r[7] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EFA1Cu64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801EFA1C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x14u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x14u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFD50; return;
                } else {
                    cur_pc = 0x801EFA30;
                }
            }
            0x801EFA30 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EFA68;
                } else {
                    cur_pc = 0x801EFA38;
                }
            }
            0x801EFA38 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EFA68;
                } else {
                    cur_pc = 0x801EFA4C;
                }
            }
            0x801EFA4C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xBAu64;
                n.r[31] = 0xFFFFFFFF801EFA60u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EFA60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFAA4; return;
                } else {
                    cur_pc = 0x801EFA68;
                }
            }
            0x801EFA68 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFAA4; return;
                } else {
                    cur_pc = 0x801EFA7C;
                }
            }
            0x801EFA7C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFAA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EFA90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efa90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFA90 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xBDu64;
                n.r[31] = 0xFFFFFFFF801EFAA4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EFAA4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x50u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EFB18;
                } else {
                    cur_pc = 0x801EFAB8;
                }
            }
            0x801EFAB8 => {
                cyc += 5;
                n.r[24] = 0x50u64;
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[25] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(33, 4, 18);
                if b_taken {
                    cur_pc = 0x801EFAE0;
                } else {
                    cur_pc = 0x801EFACC;
                }
            }
            0x801EFACC => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(0, 4, 4, 6);
                cur_pc = 0x801EFAE0;
            }
            0x801EFAE0 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x1050));
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_d(2, 10, 4, 8);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0x40790000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(3, 18, 10, 16);
                n.fpu_d(0, 4, 18, 6);
                n.fpu_d(32, 8, 4, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x59E0));
                cur_pc = 0x801EFB18;
            }
            0x801EFB18 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x4Bu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFB5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EFB2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efb2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFB2C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EFB5C;
                } else {
                    cur_pc = 0x801EFB40;
                }
            }
            0x801EFB40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xB8u64;
                n.r[31] = 0xFFFFFFFF801EFB54u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EFB54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFB98; return;
                } else {
                    cur_pc = 0x801EFB5C;
                }
            }
            0x801EFB5C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x4Bu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFB98; return;
                } else {
                    cur_pc = 0x801EFB70;
                }
            }
            0x801EFB70 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFB98; return;
                } else {
                    cur_pc = 0x801EFB84;
                }
            }
            0x801EFB84 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xBBu64;
                n.r[31] = 0xFFFFFFFF801EFB98u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efb98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFB98 => {
                cyc += 22;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x59E0));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF801EFBF0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            0x801EFBF0 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x59D0)) as u64;
                n.fpu_mtc1(16, n.r[9] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.fpu_w(32, 18, 16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFC14; return;
                } else {
                    cur_pc = 0x801EFC04;
                }
            }
            0x801EFC04 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 6);
                n.cycles = cyc; n.pc = 0x801EFC14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efc14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFC14 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x59E4));
                n.r[24] = 0x1u64;
                n.fpu_s(0, 8, 18, 4);
                n.r[14] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_s(36, 10, 8, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[1] = n.r[24] & 0x4u64;
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x801EFC94;
                } else {
                    cur_pc = 0x801EFC4C;
                }
            }
            0x801EFC4C => {
                cyc += 12;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.fpu_s(1, 10, 8, 10);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_s(36, 10, 10, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[1] = n.r[24] & 0x4u64;
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801EFC8C;
                } else {
                    cur_pc = 0x801EFC7C;
                }
            }
            0x801EFC7C => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(10);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r[24] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFCA4; return;
                } else {
                    cur_pc = 0x801EFC8C;
                }
            }
            0x801EFC8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFCA4; return;
                } else {
                    cur_pc = 0x801EFC94;
                }
            }
            0x801EFC94 => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(10);
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EFC8C; return; }
                    cur_pc = 0x801EFC8C;
                } else {
                    n.cycles = cyc; n.pc = 0x801EFCA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efca4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFCA4 => {
                cyc += 21;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x59D0), n.r[24] as u16);
                n.r[1] = 0x168u64;
                n.r[11] = n.r[24] & 0xFFFFu64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[10] = n.hi;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_w(32, 16, 16);
                n.fpu_mtc1(6, 0u32);
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF82D0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(16);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF801EFCF8u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801EFCF8 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[5] = 0x3FC00000u64;
                n.r[6] = 0x3FC00000u64;
                n.r[7] = 0x3FC00000u64;
                n.r[31] = 0xFFFFFFFF801EFD10u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1300)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x801EFD10 => {
                cyc += 15;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB9000000u64;
                n.r[9] = n.r[9] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = 0x440000u64;
                n.r[15] = n.r[15] | 0x2478u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EFD4Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4FBC; return;
            }
            0x801EFD4C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801EFD50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efd50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFD50 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x51u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F03B8; return;
                } else {
                    cur_pc = 0x801EFD64;
                }
            }
            0x801EFD64 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x59DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F03B8; return;
                } else {
                    cur_pc = 0x801EFD78;
                }
            }
            0x801EFD78 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1301u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB9000000u64;
                n.r[25] = n.r[25] | 0x31Du64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0x500000u64;
                n.r[24] = n.r[24] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC110000u64;
                n.cycles = cyc; n.pc = 0x801EFDF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efdf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFDF8 => {
                cyc += 33;
                n.r[8] = n.r[8] | 0x9623u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFF2F0000u64;
                n.r[14] = n.r[14] | 0xFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                cur_pc = 0x801EFE78;
            }
            0x801EFE78 => {
                cyc += 4;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0xFFFFFE20)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0xFFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EFE90;
                } else {
                    cur_pc = 0x801EFE88;
                }
            }
            0x801EFE88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFE94; return;
                } else {
                    cur_pc = 0x801EFE90;
                }
            }
            0x801EFE90 => {
                cyc += 2;
                n.r[16] = 0xFFu64;
                n.cycles = cyc; n.pc = 0x801EFE94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801efe94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFE94 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[1] = 0x28000000u64;
                n.r[1] = n.r[1] | 0xFF00u64;
                n.r[9] = n.r[16] & 0xFFu64;
                n.r[14] = n.r[9] | n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = 0x1Au64;
                n.r[13] = 0x2Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x124), 0u32);
                cur_pc = 0x801EFEC0;
            }
            0x801EFEC0 => {
                cyc += 21;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD680000u64;
                n.r[10] = n.r[10] | 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x59D4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5680000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x27)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                cur_pc = 0x801EFF10;
            }
            0x801EFF10 => {
                cyc += 2;
                n.r[10] = n.r[11] & 0x1FFu64;
                n.cycles = cyc; n.pc = 0x801EFF14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eff14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFF14 => {
                cyc += 12;
                n.r[12] = ((n.r[10] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.r[8] = n.r[12] | n.r[1];
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = 0x7080000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                cur_pc = 0x801EFF40;
            }
            0x801EFF40 => {
                cyc += 21;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.r[13] = n.r[25] | n.r[1];
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                cur_pc = 0x801EFF90;
            }
            0x801EFF90 => {
                cyc += 2;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EFF94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eff94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EFF94 => {
                cyc += 12;
                n.r[1] = 0x7000000u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[12] & 0xFFFu64;
                n.r[9] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = n.r[9] | n.r[1];
                n.r[15] = n.r[14] | 0x7Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5680000u64;
                cur_pc = 0x801EFFC0;
            }
            0x801EFFC0 => {
                cyc += 21;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x27)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[24] = n.r[13] & 0x1FFu64;
                n.r[11] = ((n.r[24] as u32) << 9) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.r[10] = n.r[11] | n.r[1];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801F0010; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

