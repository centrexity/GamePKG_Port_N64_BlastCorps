// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801F4FBC {
            if v_pc < 0x801F4768 {
                if v_pc < 0x801F4374 {
                    if v_pc < 0x801F4190 {
                        if v_pc >= 0x801F4000 && v_pc <= 0x801F4078 { f_801f4000(n); }
                        else                         if v_pc >= 0x801F4080 && v_pc <= 0x801F40F8 { f_801f4080(n); }
                        else                         if v_pc >= 0x801F4110 && v_pc <= 0x801F4110 { f_801f4110(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F4190 && v_pc <= 0x801F4190 { f_801f4190(n); }
                        else                         if v_pc >= 0x801F4210 && v_pc <= 0x801F4210 { f_801f4210(n); }
                        else                         if v_pc >= 0x801F4290 && v_pc <= 0x801F4290 { f_801f4290(n); }
                        else                         if v_pc >= 0x801F4310 && v_pc <= 0x801F4354 { f_801f4310(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F4548 {
                        if v_pc >= 0x801F4374 && v_pc <= 0x801F43F4 { f_801f4374(n); }
                        else                         if v_pc >= 0x801F4410 && v_pc <= 0x801F4480 { f_801f4410(n); }
                        else                         if v_pc >= 0x801F4488 && v_pc <= 0x801F4488 { f_801f4488(n); }
                        else                         if v_pc >= 0x801F44C8 && v_pc <= 0x801F44C8 { f_801f44c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F4548 && v_pc <= 0x801F4548 { f_801f4548(n); }
                        else                         if v_pc >= 0x801F45C8 && v_pc <= 0x801F4630 { f_801f45c8(n); }
                        else                         if v_pc >= 0x801F4668 && v_pc <= 0x801F46F4 { f_801f4668(n); }
                        else                         if v_pc >= 0x801F46FC && v_pc <= 0x801F4760 { f_801f46fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F4AFC {
                    if v_pc < 0x801F48F8 {
                        if v_pc >= 0x801F4768 && v_pc <= 0x801F47E0 { f_801f4768(n); }
                        else                         if v_pc >= 0x801F47E8 && v_pc <= 0x801F4860 { f_801f47e8(n); }
                        else                         if v_pc >= 0x801F4878 && v_pc <= 0x801F4898 { f_801f4878(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F48F8 && v_pc <= 0x801F4918 { f_801f48f8(n); }
                        else                         if v_pc >= 0x801F4960 && v_pc <= 0x801F49DC { f_801f4960(n); }
                        else                         if v_pc >= 0x801F49E4 && v_pc <= 0x801F49E4 { f_801f49e4(n); }
                        else                         if v_pc >= 0x801F4A64 && v_pc <= 0x801F4AF4 { f_801f4a64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F4D24 {
                        if v_pc >= 0x801F4AFC && v_pc <= 0x801F4B70 { f_801f4afc(n); }
                        else                         if v_pc >= 0x801F4B78 && v_pc <= 0x801F4BEC { f_801f4b78(n); }
                        else                         if v_pc >= 0x801F4BF0 && v_pc <= 0x801F4C3C { f_801f4bf0(n); }
                        else                         if v_pc >= 0x801F4C80 && v_pc <= 0x801F4D00 { f_801f4c80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F4D24 && v_pc <= 0x801F4D9C { f_801f4d24(n); }
                        else                         if v_pc >= 0x801F4DD0 && v_pc <= 0x801F4E60 { f_801f4dd0(n); }
                        else                         if v_pc >= 0x801F4E70 && v_pc <= 0x801F4EF8 { f_801f4e70(n); }
                        else                         if v_pc >= 0x801F4F1C && v_pc <= 0x801F4FA8 { f_801f4f1c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801F5730 {
                if v_pc < 0x801F5350 {
                    if v_pc < 0x801F513C {
                        if v_pc >= 0x801F4FBC && v_pc <= 0x801F4FBC { f_801f4fbc(n); }
                        else                         if v_pc >= 0x801F503C && v_pc <= 0x801F503C { f_801f503c(n); }
                        else                         if v_pc >= 0x801F50BC && v_pc <= 0x801F50BC { f_801f50bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F513C && v_pc <= 0x801F51BC { f_801f513c(n); }
                        else                         if v_pc >= 0x801F51C8 && v_pc <= 0x801F51C8 { f_801f51c8(n); }
                        else                         if v_pc >= 0x801F5248 && v_pc <= 0x801F5248 { f_801f5248(n); }
                        else                         if v_pc >= 0x801F52C8 && v_pc <= 0x801F5348 { f_801f52c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F5534 {
                        if v_pc >= 0x801F5350 && v_pc <= 0x801F53A8 { f_801f5350(n); }
                        else                         if v_pc >= 0x801F53B4 && v_pc <= 0x801F53B4 { f_801f53b4(n); }
                        else                         if v_pc >= 0x801F5434 && v_pc <= 0x801F5434 { f_801f5434(n); }
                        else                         if v_pc >= 0x801F54B4 && v_pc <= 0x801F54B4 { f_801f54b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F5534 && v_pc <= 0x801F55B4 { f_801f5534(n); }
                        else                         if v_pc >= 0x801F55D8 && v_pc <= 0x801F564C { f_801f55d8(n); }
                        else                         if v_pc >= 0x801F5678 && v_pc <= 0x801F56C8 { f_801f5678(n); }
                        else                         if v_pc >= 0x801F56CC && v_pc <= 0x801F56CC { f_801f56cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F5B44 {
                    if v_pc < 0x801F595C {
                        if v_pc >= 0x801F5730 && v_pc <= 0x801F579C { f_801f5730(n); }
                        else                         if v_pc >= 0x801F57B0 && v_pc <= 0x801F5854 { f_801f57b0(n); }
                        else                         if v_pc >= 0x801F5864 && v_pc <= 0x801F58E8 { f_801f5864(n); }
                        else                         if v_pc >= 0x801F58F4 && v_pc <= 0x801F594C { f_801f58f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F595C && v_pc <= 0x801F59FC { f_801f595c(n); }
                        else                         if v_pc >= 0x801F5A04 && v_pc <= 0x801F5A50 { f_801f5a04(n); }
                        else                         if v_pc >= 0x801F5A5C && v_pc <= 0x801F5AC4 { f_801f5a5c(n); }
                        else                         if v_pc >= 0x801F5AD4 && v_pc <= 0x801F5B3C { f_801f5ad4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F5DA4 {
                        if v_pc >= 0x801F5B44 && v_pc <= 0x801F5BB4 { f_801f5b44(n); }
                        else                         if v_pc >= 0x801F5BC0 && v_pc <= 0x801F5C68 { f_801f5bc0(n); }
                        else                         if v_pc >= 0x801F5C70 && v_pc <= 0x801F5CFC { f_801f5c70(n); }
                        else                         if v_pc >= 0x801F5D10 && v_pc <= 0x801F5D94 { f_801f5d10(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F5DA4 && v_pc <= 0x801F5E30 { f_801f5da4(n); }
                        else                         if v_pc >= 0x801F5E4C && v_pc <= 0x801F5EE8 { f_801f5e4c(n); }
                        else                         if v_pc >= 0x801F5EFC && v_pc <= 0x801F5F74 { f_801f5efc(n); }
                        else                         if v_pc >= 0x801F5F80 && v_pc <= 0x801F5FFC { f_801f5f80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801F4000 || nxt > 0x801F5FFC { return; }
    }
}

pub fn f_801f4000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4000 => {
                cyc += 31;
                n.r[8] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x32), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[13] = 0x3F00u64;
                n.w16((n.r[12] as u32).wrapping_add(0x34), n.r[25] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w16((n.r[15] as u32).wrapping_add(0x38), n.r[13] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0xA14u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                cur_pc = 0x801F4078;
            }
            0x801F4078 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0x1E14u64;
                n.cycles = cyc; n.pc = 0x801F4080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4080 => {
                cyc += 19;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801F40C8;
            }
            0x801F40C8 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[5] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = 0xFFFFFFFF801F40F8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F40F8 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4110(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4110 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[6] as u32);
                n.r[1] = 0x40500000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x421C));
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.fpu_lwc1(4, n.r[15] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_s(33, 6, 4, 0);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 10, 6, 8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.lo;
                n.r[9] = ((n.r[8] as u32) << 7) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4190; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4190(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4190 => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.fpu_d(3, 4, 10, 18);
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[14] as u32);
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[11] = n.r[11] | 0xFFFFu64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(32, 6, 4, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xA0));
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x19)) as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x1A)) as u64;
                n.r[8] = n.r[14] & 0xFFu64;
                n.r[10] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.r[25] = ((n.r[24] as u32) << 24) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4210(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4210 => {
                cyc += 33;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = n.r[25] | n.r[10];
                n.r[24] = n.r[15] | n.r[9];
                n.r[14] = n.r[24] | 0xFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = 0x500000u64;
                n.r[12] = n.r[12] | 0x4240u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = 0x2000u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4290(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4290 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = 0x204u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0x10000000u64;
                n.r[14] = n.r[14] | 0x1000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFCFF0000u64;
                n.r[13] = n.r[13] | 0xB3FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF640000u64;
                n.cycles = cyc; n.pc = 0x801F4310; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4310(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4310 => {
                cyc += 17;
                n.r[12] = n.r[12] | 0xFE7Fu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[9] as u32).wrapping_add(0x38));
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4374; return;
                } else {
                    cur_pc = 0x801F4354;
                }
            }
            0x801F4354 => {
                cyc += 9;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0xF58));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(2, 8, 4, 6);
                n.fpu_d(3, 10, 8, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.cycles = cyc; n.pc = 0x801F4374; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4374 => {
                cyc += 25;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[15] = n.lo;
                n.r[14] = n.fpu_mfc1(6);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x9E)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                cur_pc = 0x801F43D4;
            }
            0x801F43D4 => {
                cyc += 9;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                cur_pc = 0x801F43F4;
            }
            0x801F43F4 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[4] = n.r[8];
                n.r[31] = 0xFFFFFFFF801F4410u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4410(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4410 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F4424;
                } else {
                    cur_pc = 0x801F441C;
                }
            }
            0x801F441C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[25];
                if b_taken {
                    cur_pc = 0x801F442C;
                } else {
                    cur_pc = 0x801F4424;
                }
            }
            0x801F4424 => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F442C;
            }
            0x801F442C => {
                cyc += 16;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 10, 16, 0);
                n.fpu_mtc1(6, n.r[16] as u32);
                n.fpu_d(3, 4, 10, 18);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_w(33, 8, 6);
                n.fpu_d(0, 16, 8, 4);
                n.fpu_d(60, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4830; return;
                } else {
                    cur_pc = 0x801F446C;
                }
            }
            0x801F446C => {
                cyc += 3;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F4480;
                } else {
                    cur_pc = 0x801F4478;
                }
            }
            0x801F4478 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4488; return;
                } else {
                    cur_pc = 0x801F4480;
                }
            }
            0x801F4480 => {
                cyc += 3;
                n.r[17] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4488; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4488(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4488 => {
                cyc += 16;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_mtc1(16, n.r[17] as u32);
                n.fpu_d(3, 4, 6, 8);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_w(33, 10, 16);
                n.fpu_d(0, 18, 10, 4);
                n.fpu_d(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4830; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F44C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f44c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F44C8 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD180000u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5A84)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5180000u64;
                n.r[9] = 0x7080000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0x73F0000u64;
                n.r[14] = n.r[14] | 0xF080u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801F4548; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4548(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4548 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5180000u64;
                n.r[9] = n.r[9] | 0x1000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = 0x70000u64;
                n.cycles = cyc; n.pc = 0x801F45C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f45c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F45C8 => {
                cyc += 15;
                n.r[25] = n.r[25] | 0xC07Cu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[11] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F460C;
                } else {
                    cur_pc = 0x801F4604;
                }
            }
            0x801F4604 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F460C;
            }
            0x801F460C => {
                cyc += 7;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[12] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[24] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F4630;
                } else {
                    cur_pc = 0x801F4628;
                }
            }
            0x801F4628 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F4630;
            }
            0x801F4630 => {
                cyc += 14;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[25] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[15] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F4668; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4668(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4668 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F4670;
            }
            0x801F4670 => {
                cyc += 7;
                n.r[24] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x10), n.r[24] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[9] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F4694;
                } else {
                    cur_pc = 0x801F468C;
                }
            }
            0x801F468C => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F4694;
            }
            0x801F4694 => {
                cyc += 15;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x12), n.r[11] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[24] = 0x3E00u64;
                n.w16((n.r[10] as u32).wrapping_add(0x14), n.r[8] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1A), n.r[24] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[9] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F46D8;
                } else {
                    cur_pc = 0x801F46D0;
                }
            }
            0x801F46D0 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F46D8;
            }
            0x801F46D8 => {
                cyc += 7;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[15] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F46FC; return;
                } else {
                    cur_pc = 0x801F46F4;
                }
            }
            0x801F46F4 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F46FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f46fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F46FC => {
                cyc += 16;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x22), n.r[24] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[9] = 0x3E00u64;
                n.w16((n.r[14] as u32).wrapping_add(0x24), n.r[13] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0x3E00u64;
                n.w16((n.r[11] as u32).wrapping_add(0x28), n.r[9] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x2A), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[24] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F4744;
                } else {
                    cur_pc = 0x801F473C;
                }
            }
            0x801F473C => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F4744;
            }
            0x801F4744 => {
                cyc += 7;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x30), n.r[25] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[11] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4768; return;
                } else {
                    cur_pc = 0x801F4760;
                }
            }
            0x801F4760 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4768(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4768 => {
                cyc += 31;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x32), n.r[12] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[24] = 0x3E00u64;
                n.w16((n.r[8] as u32).wrapping_add(0x34), n.r[15] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = 0x4300000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w16((n.r[25] as u32).wrapping_add(0x38), n.r[24] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = 0xA14u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                cur_pc = 0x801F47E0;
            }
            0x801F47E0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0x1E14u64;
                n.cycles = cyc; n.pc = 0x801F47E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f47e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F47E8 => {
                cyc += 19;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801F4830;
            }
            0x801F4830 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[5] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = 0xFFFFFFFF801F4860u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F4860 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4878 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                cur_pc = 0x801F4898;
            }
            0x801F4898 => {
                cyc += 25;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x421C));
                n.cycles = cyc; n.pc = 0x801F48F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f48f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F48F8 => {
                cyc += 9;
                n.fpu_lwc1(4, n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x7B54));
                n.fpu_s(3, 8, 4, 6);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x7B58));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x58));
                cur_pc = 0x801F4918;
            }
            0x801F4918 => {
                cyc += 18;
                n.fpu_lwc1(10, (n.r[12] as u32).wrapping_add(0x20));
                n.fpu_s(1, 18, 10, 16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x7B5C));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x24));
                n.fpu_s(1, 8, 4, 6);
                n.fpu_s(2, 6, 18, 18);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(10, (n.r[12] as u32).wrapping_add(0x28));
                n.fpu_s(1, 4, 10, 16);
                n.fpu_s(2, 10, 8, 8);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_s(0, 16, 6, 10);
                n.fpu_s(2, 8, 4, 18);
                n.r[31] = 0xFFFFFFFF801F4960u64;
                n.fpu_s(0, 12, 16, 8);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4960 => {
                cyc += 29;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[8] as u32).wrapping_add(0x38));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D90), n.r[15] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D8C), n.r[13] as u32);
                n.r[1] = 0x3u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F49E4; return;
                } else {
                    cur_pc = 0x801F49D4;
                }
            }
            0x801F49D4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4AFC; return;
                } else {
                    cur_pc = 0x801F49DC;
                }
            }
            0x801F49DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4B78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F49E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f49e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F49E4 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = 0x1030000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0x1010000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.r[12] = 0x1020000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801F4A64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4a64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4A64 => {
                cyc += 33;
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = 0x1000000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                cur_pc = 0x801F4AE4;
            }
            0x801F4AE4 => {
                cyc += 4;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4AF4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE238; return;
            }
            0x801F4AF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4BF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F4AFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4afc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4AFC => {
                cyc += 29;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = 0x1030000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4B70u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4110; return;
            }
            0x801F4B70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4BF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F4B78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4b78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4B78 => {
                cyc += 29;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = 0x1030000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0x1020000u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4BECu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3964; return;
            }
            0x801F4BEC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801F4BF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4BF0 => {
                cyc += 14;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4898; return;
                } else {
                    cur_pc = 0x801F4C28;
                }
            }
            0x801F4C28 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F4C3C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.r[25] = n.lo;
                n.r[1] = 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x28));
                let b_taken = n.r[25] == n.r[1];
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x24));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4CFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F4C80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4c80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4C80 => {
                cyc += 32;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7A10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[11] as u32).wrapping_add(0x3C));
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(10, (n.r[11] as u32).wrapping_add(0x30));
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_s(3, 16, 10, 8);
                n.fpu_swc1(16, (n.r[14] as u32).wrapping_add(0x20));
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x7A44));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(3, 6, 18, 4);
                n.fpu_swc1(6, (n.r[15] as u32).wrapping_add(0x24));
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x7A48));
                n.fpu_s(3, 16, 10, 8);
                n.fpu_swc1(16, (n.r[8] as u32).wrapping_add(0x28));
                cur_pc = 0x801F4CFC;
            }
            0x801F4CFC => {
                cyc += 2;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x801F4D00;
            }
            0x801F4D00 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                n.r[1] = 0x3u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4D9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F4D24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4d24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4D24 => {
                cyc += 14;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 6, 18, 4);
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFA91C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFA920)) as i32 as i64 as u64;
                n.r[6] = ((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801F4D5Cu64;
                n.r[7] = ((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            0x801F4D5C => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[15] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[15] as u32).wrapping_add(0x20));
                n.fpu_s(0, 16, 10, 8);
                n.fpu_swc1(16, (n.r[15] as u32).wrapping_add(0x2C));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[24] as u32).wrapping_add(0x30));
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0x24));
                n.fpu_s(0, 6, 18, 4);
                n.fpu_swc1(6, (n.r[24] as u32).wrapping_add(0x30));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[25] as u32).wrapping_add(0x34));
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0x28));
                n.fpu_s(0, 16, 10, 8);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[25] as u32).wrapping_add(0x34));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4E0C; return;
                } else {
                    cur_pc = 0x801F4D9C;
                }
            }
            0x801F4D9C => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 18, 4);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[8] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4DD0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4dd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4DD0 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[10] as u32).wrapping_add(0x20));
                n.fpu_s(0, 16, 10, 8);
                n.fpu_swc1(16, (n.r[10] as u32).wrapping_add(0x2C));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[11] as u32).wrapping_add(0x30));
                n.fpu_lwc1(4, (n.r[11] as u32).wrapping_add(0x24));
                n.fpu_s(0, 6, 18, 4);
                n.fpu_swc1(6, (n.r[11] as u32).wrapping_add(0x30));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x34));
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x28));
                n.fpu_s(0, 16, 10, 8);
                n.fpu_swc1(16, (n.r[14] as u32).wrapping_add(0x34));
                cur_pc = 0x801F4E0C;
            }
            0x801F4E0C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F4E1C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x801F4E2C;
            }
            0x801F4E2C => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F4E2C; return; }
                    cur_pc = 0x801F4E2C;
                } else {
                    cur_pc = 0x801F4E60;
                }
            }
            0x801F4E60 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4E70 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF801F4E84u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x801F4E84 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F4EA8;
                } else {
                    cur_pc = 0x801F4E90;
                }
            }
            0x801F4E90 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x801F4ED0;
                } else {
                    cur_pc = 0x801F4E98;
                }
            }
            0x801F4E98 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F4EF8;
                } else {
                    cur_pc = 0x801F4EA0;
                }
            }
            0x801F4EA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4F1C; return;
                } else {
                    cur_pc = 0x801F4EA8;
                }
            }
            0x801F4EA8 => {
                cyc += 10;
                n.r[14] = 0x6F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8980)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0x6F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D3C), n.r[14] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFA850)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D40), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4F1C; return;
                } else {
                    cur_pc = 0x801F4ED0;
                }
            }
            0x801F4ED0 => {
                cyc += 10;
                n.r[25] = 0x6F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFA850)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0x6F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D3C), n.r[25] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFAB90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D40), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4F1C; return;
                } else {
                    cur_pc = 0x801F4EF8;
                }
            }
            0x801F4EF8 => {
                cyc += 10;
                n.r[10] = 0x6F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFAB90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0x6F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D3C), n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC4C0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D40), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801F4F1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4f1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4F1C => {
                cyc += 12;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xAu64;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF82C0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7D3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4F4Cu64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x801F4F4C => {
                cyc += 23;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7D40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D38), n.r[11] as u32);
                n.r[10] = n.r32((n.r[25] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = n.r[11];
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F4FA8u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7D34), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802A08B4; return;
            }
            0x801F4FA8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f4fbc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F4FBC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7D34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBC000000u64;
                n.r[12] = n.r[12] | 0x1C06u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF82D0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB4000000u64;
                n.cycles = cyc; n.pc = 0x801F503C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f503c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F503C => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x7F84)) as u64;
                n.r[25] = 0x3840000u64;
                n.r[25] = n.r[25] | 0x10u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.r[13] = 0x3820000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x10u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0x1030000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F50BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f50bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F50BC => {
                cyc += 33;
                n.r[11] = ((n.r[4] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0x1010000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = 0x1020000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0x1000000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801F513C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f513c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F513C => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = (n.r[25] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(0x1300)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[25] as u32);
                n.r[10] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7D38)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x801F51BC;
            }
            0x801F51BC => {
                cyc += 3;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f51c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F51C8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[24] = 0xFFFFFFFFB4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x78CC)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0x3840000u64;
                n.r[11] = n.r[11] | 0x10u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0x3820000u64;
                n.r[8] = n.r[8] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.cycles = cyc; n.pc = 0x801F5248; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5248(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5248 => {
                cyc += 33;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8430)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = 0x1010000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x240)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F52C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f52c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F52C8 => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7CB0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8358)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[8] ^ 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[6] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                cur_pc = 0x801F5348;
            }
            0x801F5348 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5350u64;
                n.r[5] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802021FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5350(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5350 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x78D0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x78D0), n.r[12] as u32);
                n.r[1] = 0x168u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[25] = n.hi;
                n.fpu_mtc1(4, n.r[25] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x801F5390;
                } else {
                    cur_pc = 0x801F5380;
                }
            }
            0x801F5380 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 6);
                cur_pc = 0x801F5390;
            }
            0x801F5390 => {
                cyc += 6;
                n.fpu_mtc1(8, 0u32);
                n.r[5] = n.fpu_mfc1(4);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF801F53A8u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801F53A8 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F53B4u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f53b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F53B4 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7CB0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[10] = n.r[10] | 0x1806u64;
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x1C06u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7CA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F5434; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5434(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5434 => {
                cyc += 33;
                n.r[25] = n.r[25] | 0x40u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF83F0)) as i32 as i64 as u64;
                n.r[10] = 0x1040000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8370)) as i32 as i64 as u64;
                n.r[13] = (n.r[10] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF83B0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F54B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f54b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F54B4 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0x1020000u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7CA0)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF83F0)) as i32 as i64 as u64;
                n.r[13] = 0x1040000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.cycles = cyc; n.pc = 0x801F5534; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5534 => {
                cyc += 33;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8370)) as i32 as i64 as u64;
                n.r[9] = (n.r[13] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF83B0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x801F55B4;
            }
            0x801F55B4 => {
                cyc += 9;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7C98)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f55d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F55D8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8360)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8358)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8350)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5600u64;
                n.r[4] = 0x96u64;
                n.cycles = cyc; n.pc = 0x80202100; return;
            }
            0x801F5600 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8370)) as i32 as i64 as u64;
                n.r[5] = 0x43160000u64;
                n.r[6] = 0xFFFFFFFFC2340000u64;
                n.r[31] = 0xFFFFFFFF801F5618u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x801F5618 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF83B0)) as i32 as i64 as u64;
                n.r[5] = 0x3FC00000u64;
                n.r[6] = 0x3FC00000u64;
                n.r[31] = 0xFFFFFFFF801F5630u64;
                n.r[7] = 0x3FC00000u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x801F5630 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8430)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8358)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F564Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7CB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202270; return;
            }
            0x801F564C => {
                cyc += 11;
                n.fpu_mtc1(4, 0u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8430)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.r[31] = 0xFFFFFFFF801F5678u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802022EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5678(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5678 => {
                cyc += 12;
                n.fpu_mtc1(6, 0u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0x1u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8430)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF801F56A8u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802022EC; return;
            }
            0x801F56A8 => {
                cyc += 8;
                n.fpu_mtc1(8, 0u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF83F0)) as i32 as i64 as u64;
                n.r[5] = 0x41A00000u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801F56C8u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801F56C8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.cycles = cyc; n.pc = 0x801F56CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f56cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F56CC => {
                cyc += 25;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[25] as u32, n.r[1] as u32);
                n.r[1] = 0x42200000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x457A0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.lo;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x3FAA0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(0x240)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8734)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801F5730u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5730 => {
                cyc += 22;
                n.r[1] = 0x43C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF801F5788u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            0x801F5788 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F56CC; return;
                } else {
                    cur_pc = 0x801F579C;
                }
            }
            0x801F579C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f57b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F57B0 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8EF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[14] = 0xDE0u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF801F0000u64;
                n.r[25] = 0xBu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x58E8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[5] = 0x2u64;
                n.r[31] = 0xFFFFFFFF801F57F4u64;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x801F57F4 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9F10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F580Cu64;
                n.r[6] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x801F580C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9F48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5824u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x801F5824 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9F68)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F583Cu64;
                n.r[6] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x801F583C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F5848u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC000)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F74B0; return;
            }
            0x801F5848 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F5854u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F74B0; return;
            }
            0x801F5854 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF0B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5864u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5864(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5864 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF0D4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5874u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F5874 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF9F30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8EE0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F589Cu64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80270E50; return;
            }
            0x801F589C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (3584i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801F58CC;
                } else {
                    cur_pc = 0x801F58AC;
                }
            }
            0x801F58AC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF128)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF0FC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F58CCu64;
                n.r[7] = 0x68u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F58CC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F58D8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x801F58D8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F58E8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x801F58F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f58f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F58F4 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3B50), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF801F5914u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x801F5914 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5928u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F5928 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF801F593Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x801F593C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40F0)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F595C; return;
                } else {
                    cur_pc = 0x801F594C;
                }
            }
            0x801F594C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40F0)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F594C; return; }
                    cur_pc = 0x801F594C;
                } else {
                    n.cycles = cyc; n.pc = 0x801F595C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f595c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F595C => {
                cyc += 21;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.r[10] = ((n.r[24] as u32) >> 16) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[25] as u8);
                n.r[11] = n.r[10] & 0xFFu64;
                n.r[8] = ((n.r[24] as u32) >> 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) >> 24) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.r[14] = n.r[11] & 0xFFu64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x31), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x32), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u8);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC014)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x11)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[15] as u8);
                n.r[8] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801F59B0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3B50), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x8028A42C; return;
            }
            0x801F59B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F59B8u64;
                n.cycles = cyc; n.pc = 0x801EE390; return;
            }
            0x801F59B8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x72DC), 0u32);
                cur_pc = 0x801F59C0;
            }
            0x801F59C0 => {
                cyc += 9;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[9] = 0x5Bu64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), 0u64 as u8);
                n.r[24] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x16u64 { 1 } else { 0 };
                n.w8((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BB4; return;
                } else {
                    cur_pc = 0x801F59E4;
                }
            }
            0x801F59E4 => {
                cyc += 6;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[1] as u32).wrapping_sub(0xC0C)) as i32 as i64 as u64;
                let j_tgt = n.r[24] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F59FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5A04u64;
                n.cycles = cyc; n.pc = 0x801F60C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5a04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5A04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A0C;
                }
            }
            0x801F5A0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5A14u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6160; return;
            }
            0x801F5A14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A1C;
                }
            }
            0x801F5A1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5A24u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F61C8; return;
            }
            0x801F5A24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A2C;
                }
            }
            0x801F5A2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5A34u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6210; return;
            }
            0x801F5A34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A3C;
                }
            }
            0x801F5A3C => {
                cyc += 3;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[31] = 0xFFFFFFFF801F5A48u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x801F6264; return;
            }
            0x801F5A48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A50;
                }
            }
            0x801F5A50 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[31] = 0xFFFFFFFF801F5A5Cu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801F6264; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5a5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5A5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A64;
                }
            }
            0x801F5A64 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5A74u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801F65C4; return;
            }
            0x801F5A74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A7C;
                }
            }
            0x801F5A7C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5A8Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801F65C4; return;
            }
            0x801F5A8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5A94;
                }
            }
            0x801F5A94 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5AA4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801F67E4; return;
            }
            0x801F5AA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5AAC;
                }
            }
            0x801F5AAC => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5ABCu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801F67E4; return;
            }
            0x801F5ABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5AC4;
                }
            }
            0x801F5AC4 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5AD4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801F6CA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5ad4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5AD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5ADC;
                }
            }
            0x801F5ADC => {
                cyc += 4;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[31] = 0xFFFFFFFF801F5AECu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801F6CA4; return;
            }
            0x801F5AEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5AF4;
                }
            }
            0x801F5AF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8EF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5B08u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202730; return;
            }
            0x801F5B08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B10;
                }
            }
            0x801F5B10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5B18u64;
                n.cycles = cyc; n.pc = 0x801F5FE4; return;
            }
            0x801F5B18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B20;
                }
            }
            0x801F5B20 => {
                cyc += 5;
                n.r[12] = 0x1u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[12] as u8);
                n.r[31] = 0xFFFFFFFF801F5B34u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202880; return;
            }
            0x801F5B34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B3C;
                }
            }
            0x801F5B3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5B44u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6ED4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5b44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5B44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B4C;
                }
            }
            0x801F5B4C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF801F5B58u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802028F0; return;
            }
            0x801F5B58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B60;
                }
            }
            0x801F5B60 => {
                cyc += 3;
                n.r[13] = 0xAu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B6C;
                }
            }
            0x801F5B6C => {
                cyc += 6;
                n.r[6] = 0x27040000u64;
                n.r[7] = 0x25120000u64;
                n.r[7] = n.r[7] | 0x1981u64;
                n.r[6] = n.r[6] | 0x1971u64;
                n.r[31] = 0xFFFFFFFF801F5B84u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6AF4; return;
            }
            0x801F5B84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5B8C;
                }
            }
            0x801F5B8C => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF87560000u64;
                n.r[7] = 0xFFFFFFFFCD070000u64;
                n.r[7] = n.r[7] | 0x6AECu64;
                n.r[6] = n.r[6] | 0x9AB6u64;
                n.r[31] = 0xFFFFFFFF801F5BA4u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6AF4; return;
            }
            0x801F5BA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5BAC;
                }
            }
            0x801F5BAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5BC0; return;
                } else {
                    cur_pc = 0x801F5BB4;
                }
            }
            0x801F5BB4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F5BC0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF150)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5bc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5BC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF168)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[31] = 0xFFFFFFFF801F5BD4u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F5BD4 => {
                cyc += 4;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x60000u64;
                if b_taken {
                    cur_pc = 0x801F5BF8;
                } else {
                    cur_pc = 0x801F5BE4;
                }
            }
            0x801F5BE4 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xE382u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F5C1C;
                } else {
                    cur_pc = 0x801F5BF0;
                }
            }
            0x801F5BF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5BF8;
                }
            }
            0x801F5BF8 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0xCu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5C04;
                }
            }
            0x801F5C04 => {
                cyc += 6;
                n.r[11] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[1] as u32).wrapping_sub(0xBB4)) as i32 as i64 as u64;
                let j_tgt = n.r[11] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F5C1C => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x10E10000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5C70; return;
                } else {
                    cur_pc = 0x801F5C40;
                }
            }
            0x801F5C40 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5C70; return;
                } else {
                    cur_pc = 0x801F5C48;
                }
            }
            0x801F5C48 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = 0x200000u64;
                n.r[24] = n.r[10] & n.r[1];
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[11] & 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5C70; return;
                } else {
                    cur_pc = 0x801F5C68;
                }
            }
            0x801F5C68 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5C7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5C70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5c70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5C70 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5C7C;
                }
            }
            0x801F5C7C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801F5CFC;
                } else {
                    cur_pc = 0x801F5C8C;
                }
            }
            0x801F5C8C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[1] = 0x13u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F5CEC;
                } else {
                    cur_pc = 0x801F5C9C;
                }
            }
            0x801F5C9C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x60000u64;
                n.r[1] = n.r[1] | 0xE382u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F5CC0;
                } else {
                    cur_pc = 0x801F5CB0;
                }
            }
            0x801F5CB0 => {
                cyc += 4;
                n.r[8] = 0x5Du64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x6078), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801F5CCC;
                } else {
                    cur_pc = 0x801F5CC0;
                }
            }
            0x801F5CC0 => {
                cyc += 4;
                n.r[9] = 0x5Cu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x6078), n.r[9] as u32);
                cur_pc = 0x801F5CCC;
            }
            0x801F5CCC => {
                cyc += 6;
                n.r[6] = 0x27040000u64;
                n.r[7] = 0x25120000u64;
                n.r[7] = n.r[7] | 0x1981u64;
                n.r[6] = n.r[6] | 0x1971u64;
                n.r[31] = 0xFFFFFFFF801F5CE4u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6AF4; return;
            }
            0x801F5CE4 => {
                cyc += 3;
                n.r[10] = 0x13u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[10] as u8);
                cur_pc = 0x801F5CEC;
            }
            0x801F5CEC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x6078)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5CFC;
                }
            }
            0x801F5CFC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5D10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5d10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5D10 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5D1C;
                }
            }
            0x801F5D1C => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x10E10000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x801F5D48;
                } else {
                    cur_pc = 0x801F5D40;
                }
            }
            0x801F5D40 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5D48;
                }
            }
            0x801F5D48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5D50u64;
                n.cycles = cyc; n.pc = 0x801F5FE4; return;
            }
            0x801F5D50 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5D58;
                }
            }
            0x801F5D58 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3AC8)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x801F5D78;
                } else {
                    cur_pc = 0x801F5D70;
                }
            }
            0x801F5D70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC8), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x801F5D88;
                } else {
                    cur_pc = 0x801F5D78;
                }
            }
            0x801F5D78 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3AC8)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC8), n.r[11] as u8);
                cur_pc = 0x801F5D88;
            }
            0x801F5D88 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5D94;
                }
            }
            0x801F5D94 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5DE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5DA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5da4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5DA4 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[1] = 0x13u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F5DD4;
                } else {
                    cur_pc = 0x801F5DB4;
                }
            }
            0x801F5DB4 => {
                cyc += 6;
                n.r[6] = 0x27040000u64;
                n.r[7] = 0x25120000u64;
                n.r[7] = n.r[7] | 0x1981u64;
                n.r[6] = n.r[6] | 0x1971u64;
                n.r[31] = 0xFFFFFFFF801F5DCCu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x801F6AF4; return;
            }
            0x801F5DCC => {
                cyc += 3;
                n.r[14] = 0x13u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[14] as u8);
                cur_pc = 0x801F5DD4;
            }
            0x801F5DD4 => {
                cyc += 3;
                n.r[15] = 0x5Cu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    cur_pc = 0x801F5DE0;
                }
            }
            0x801F5DE0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F5DECu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF184)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F5DEC => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[1] = 0x12u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F5E30;
                } else {
                    cur_pc = 0x801F5DFC;
                }
            }
            0x801F5DFC => {
                cyc += 13;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[10] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = n.r[8] | n.r[10];
                n.r[24] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[13] | n.r[24];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[12] as u32) << 24) as i32 as i64 as u64;
                n.r[5] = n.r[25] | n.r[14];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5E30u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801F5E30 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0x12u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[15] as u8);
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x30), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5EE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5E4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5e4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5E4C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5E5C;
                }
            }
            0x801F5E5C => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x10E10000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[25] & n.r[1];
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5E80;
                }
            }
            0x801F5E80 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5E88;
                }
            }
            0x801F5E88 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF1D0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF1C8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF19C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5EA8u64;
                n.r[7] = 0x156u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F5EA8 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5EB4;
                }
            }
            0x801F5EB4 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = 0x200000u64;
                n.r[8] = n.r[14] & n.r[1];
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801F5EDC;
                } else {
                    cur_pc = 0x801F5ED4;
                }
            }
            0x801F5ED4 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5EDC;
                }
            }
            0x801F5EDC => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x801F5EE8;
                } else {
                    cur_pc = 0x801F5EE8;
                }
            }
            0x801F5EE8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x40F0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F5F4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5EFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5efc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5EFC => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x801F5F4C;
                } else {
                    cur_pc = 0x801F5F08;
                }
            }
            0x801F5F08 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2D)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801F5F4C;
                } else {
                    cur_pc = 0x801F5F14;
                }
            }
            0x801F5F14 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801F5F4C;
                } else {
                    cur_pc = 0x801F5F20;
                }
            }
            0x801F5F20 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x60B0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xBD0)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x801F5F4C;
                } else {
                    cur_pc = 0x801F5F38;
                }
            }
            0x801F5F38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F5F40u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x801EE398; return;
            }
            0x801F5F40 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x72DC), n.r[8] as u32);
                cur_pc = 0x801F5F4C;
            }
            0x801F5F4C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801F5F60;
                } else {
                    cur_pc = 0x801F5F58;
                }
            }
            0x801F5F58 => {
                cyc += 3;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u8);
                cur_pc = 0x801F5F60;
            }
            0x801F5F60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F30)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801F5F74u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F5F74 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2D)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F59C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F5F80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f5f80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F5F80 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x72DC)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801F5FA8;
                } else {
                    cur_pc = 0x801F5F90;
                }
            }
            0x801F5F90 => {
                cyc += 7;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E8), n.r[13] as u16);
                cur_pc = 0x801F5FA8;
            }
            0x801F5FA8 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F58F4; return;
                } else {
                    cur_pc = 0x801F5FB4;
                }
            }
            0x801F5FB4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F5FC8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801F5FC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F58F4; return;
                } else {
                    cur_pc = 0x801F5FD0;
                }
            }
            0x801F5FD0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F5FE4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                cur_pc = 0x801F5FEC;
            }
            0x801F5FEC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F6030; return;
                } else {
                    cur_pc = 0x801F5FFC;
                }
            }
            0x801F5FFC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFF214)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF20C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF1E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F601Cu64;
                n.r[7] = 0x190u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

