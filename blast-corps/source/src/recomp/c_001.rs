// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801E8F60 {
            if v_pc < 0x801E87CC {
                if v_pc < 0x801E839C {
                    if v_pc < 0x801E8198 {
                        if v_pc >= 0x801E8014 && v_pc <= 0x801E8094 { f_801e8014(n); }
                        else                         if v_pc >= 0x801E80BC && v_pc <= 0x801E814C { f_801e80bc(n); }
                        else                         if v_pc >= 0x801E8168 && v_pc <= 0x801E8168 { f_801e8168(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E8198 && v_pc <= 0x801E8218 { f_801e8198(n); }
                        else                         if v_pc >= 0x801E8228 && v_pc <= 0x801E82A0 { f_801e8228(n); }
                        else                         if v_pc >= 0x801E82AC && v_pc <= 0x801E82F8 { f_801e82ac(n); }
                        else                         if v_pc >= 0x801E8334 && v_pc <= 0x801E8390 { f_801e8334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801E859C {
                        if v_pc >= 0x801E839C && v_pc <= 0x801E839C { f_801e839c(n); }
                        else                         if v_pc >= 0x801E841C && v_pc <= 0x801E841C { f_801e841c(n); }
                        else                         if v_pc >= 0x801E849C && v_pc <= 0x801E849C { f_801e849c(n); }
                        else                         if v_pc >= 0x801E851C && v_pc <= 0x801E851C { f_801e851c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E859C && v_pc <= 0x801E8628 { f_801e859c(n); }
                        else                         if v_pc >= 0x801E8638 && v_pc <= 0x801E8698 { f_801e8638(n); }
                        else                         if v_pc >= 0x801E86D8 && v_pc <= 0x801E8758 { f_801e86d8(n); }
                        else                         if v_pc >= 0x801E8760 && v_pc <= 0x801E87BC { f_801e8760(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801E8B14 {
                    if v_pc < 0x801E8904 {
                        if v_pc >= 0x801E87CC && v_pc <= 0x801E87CC { f_801e87cc(n); }
                        else                         if v_pc >= 0x801E884C && v_pc <= 0x801E88A8 { f_801e884c(n); }
                        else                         if v_pc >= 0x801E88B8 && v_pc <= 0x801E88FC { f_801e88b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E8904 && v_pc <= 0x801E897C { f_801e8904(n); }
                        else                         if v_pc >= 0x801E8984 && v_pc <= 0x801E89E4 { f_801e8984(n); }
                        else                         if v_pc >= 0x801E89F4 && v_pc <= 0x801E89F4 { f_801e89f4(n); }
                        else                         if v_pc >= 0x801E8A74 && v_pc <= 0x801E8AF4 { f_801e8a74(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801E8D24 {
                        if v_pc >= 0x801E8B14 && v_pc <= 0x801E8B9C { f_801e8b14(n); }
                        else                         if v_pc >= 0x801E8BB0 && v_pc <= 0x801E8C20 { f_801e8bb0(n); }
                        else                         if v_pc >= 0x801E8C40 && v_pc <= 0x801E8CB4 { f_801e8c40(n); }
                        else                         if v_pc >= 0x801E8CC0 && v_pc <= 0x801E8CC0 { f_801e8cc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E8D24 && v_pc <= 0x801E8DBC { f_801e8d24(n); }
                        else                         if v_pc >= 0x801E8DCC && v_pc <= 0x801E8E28 { f_801e8dcc(n); }
                        else                         if v_pc >= 0x801E8E70 && v_pc <= 0x801E8E9C { f_801e8e70(n); }
                        else                         if v_pc >= 0x801E8EB8 && v_pc <= 0x801E8F38 { f_801e8eb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801E9818 {
                if v_pc < 0x801E93DC {
                    if v_pc < 0x801E9154 {
                        if v_pc >= 0x801E8F60 && v_pc <= 0x801E8FF4 { f_801e8f60(n); }
                        else                         if v_pc >= 0x801E8FFC && v_pc <= 0x801E9060 { f_801e8ffc(n); }
                        else                         if v_pc >= 0x801E90A8 && v_pc <= 0x801E9144 { f_801e90a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E9154 && v_pc <= 0x801E91BC { f_801e9154(n); }
                        else                         if v_pc >= 0x801E91E8 && v_pc <= 0x801E9284 { f_801e91e8(n); }
                        else                         if v_pc >= 0x801E9298 && v_pc <= 0x801E9338 { f_801e9298(n); }
                        else                         if v_pc >= 0x801E9348 && v_pc <= 0x801E93CC { f_801e9348(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801E95FC {
                        if v_pc >= 0x801E93DC && v_pc <= 0x801E9448 { f_801e93dc(n); }
                        else                         if v_pc >= 0x801E9464 && v_pc <= 0x801E94F0 { f_801e9464(n); }
                        else                         if v_pc >= 0x801E94F8 && v_pc <= 0x801E9574 { f_801e94f8(n); }
                        else                         if v_pc >= 0x801E9580 && v_pc <= 0x801E95F4 { f_801e9580(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E95FC && v_pc <= 0x801E9670 { f_801e95fc(n); }
                        else                         if v_pc >= 0x801E9680 && v_pc <= 0x801E96F8 { f_801e9680(n); }
                        else                         if v_pc >= 0x801E9718 && v_pc <= 0x801E9718 { f_801e9718(n); }
                        else                         if v_pc >= 0x801E9798 && v_pc <= 0x801E9798 { f_801e9798(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801E9BF8 {
                    if v_pc < 0x801E9998 {
                        if v_pc >= 0x801E9818 && v_pc <= 0x801E9818 { f_801e9818(n); }
                        else                         if v_pc >= 0x801E9898 && v_pc <= 0x801E9898 { f_801e9898(n); }
                        else                         if v_pc >= 0x801E9918 && v_pc <= 0x801E9918 { f_801e9918(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E9998 && v_pc <= 0x801E9A1C { f_801e9998(n); }
                        else                         if v_pc >= 0x801E9A44 && v_pc <= 0x801E9AAC { f_801e9a44(n); }
                        else                         if v_pc >= 0x801E9AB0 && v_pc <= 0x801E9B00 { f_801e9ab0(n); }
                        else                         if v_pc >= 0x801E9B58 && v_pc <= 0x801E9BA4 { f_801e9b58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801E9E6C {
                        if v_pc >= 0x801E9BF8 && v_pc <= 0x801E9C34 { f_801e9bf8(n); }
                        else                         if v_pc >= 0x801E9C78 && v_pc <= 0x801E9CE0 { f_801e9c78(n); }
                        else                         if v_pc >= 0x801E9D20 && v_pc <= 0x801E9DB8 { f_801e9d20(n); }
                        else                         if v_pc >= 0x801E9DC0 && v_pc <= 0x801E9E30 { f_801e9dc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801E9E6C && v_pc <= 0x801E9EDC { f_801e9e6c(n); }
                        else                         if v_pc >= 0x801E9EE0 && v_pc <= 0x801E9F24 { f_801e9ee0(n); }
                        else                         if v_pc >= 0x801E9F2C && v_pc <= 0x801E9FD0 { f_801e9f2c(n); }
                        else                         if v_pc >= 0x801E9FD8 && v_pc <= 0x801E9FFC { f_801e9fd8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801E8014 || nxt > 0x801E9FFC { return; }
    }
}

pub fn f_801e8014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8014 => {
                cyc += 33;
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0x1010000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[13] as u32);
                n.w32(n.r[12] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = 0xFFu64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[25] as u32);
                cur_pc = 0x801E8094;
            }
            0x801E8094 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), 0u32);
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8608; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E80BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e80bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E80BC => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x53C0)) as u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x53D8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x1A70));
                n.fpu_mtc1(4, 0u32);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.fpu_s(1, 8, 18, 16);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(60, 0, 4, 8);
                n.r[11] = n.r[14] ^ n.r[8];
                n.r[11] = if n.r[11] < 0x1u64 { 1 } else { 0 };
                n.r[9] = n.r[25] & n.r[11];
                let b_taken = !n.fpu_cond();
                n.w8((n.r[29] as u32).wrapping_add(0xEF), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x801E811C;
                } else {
                    cur_pc = 0x801E8114;
                }
            }
            0x801E8114 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 8, 0);
                if b_taken {
                    cur_pc = 0x801E814C;
                } else {
                    cur_pc = 0x801E811C;
                }
            }
            0x801E811C => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x53C0)) as u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x53D8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x1A70));
                n.fpu_s(1, 20, 6, 10);
                n.fpu_s(7, 20, 20, 0);
                cur_pc = 0x801E814C;
            }
            0x801E814C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1B40));
                n.fpu_s(33, 18, 20, 0);
                n.fpu_d(60, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E85E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E8168; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8168(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8168 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xE90)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E839C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E8198; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8198 => {
                cyc += 33;
                n.r[15] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xEF)) as u64;
                n.r[14] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[15] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x1AC0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = n.r[14] ^ 0x1u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801E8218;
            }
            0x801E8218 => {
                cyc += 4;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E8228u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802021FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8228(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8228 => {
                cyc += 20;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[1] = 0x168u64;
                n.r[9] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.divu(n.r[15] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.fpu_mtc1(4, n.r[12] as u32);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x801E8288;
                } else {
                    cur_pc = 0x801E8278;
                }
            }
            0x801E8278 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 8);
                cur_pc = 0x801E8288;
            }
            0x801E8288 => {
                cyc += 6;
                n.fpu_mtc1(6, 0u32);
                n.r[5] = n.fpu_mfc1(4);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF801E82A0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801E82A0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E82ACu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e82ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E82AC => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x168u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.divu(n.r[8] as u32, n.r[1] as u32);
                n.r[14] = n.hi;
                n.fpu_mtc1(10, n.r[14] as u32);
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x53C0)) as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 18, 10);
                if b_taken {
                    cur_pc = 0x801E82F8;
                } else {
                    cur_pc = 0x801E82E8;
                }
            }
            0x801E82E8 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 16);
                cur_pc = 0x801E82F8;
            }
            0x801E82F8 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x1B38));
                n.fpu_s(33, 4, 18, 0);
                n.r[5] = 0x1u64;
                n.fpu_d(2, 6, 4, 8);
                n.r[13] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_d(36, 10, 6, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8380; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E8334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8334 => {
                cyc += 13;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[5] = 0x1u64;
                n.fpu_d(1, 10, 6, 10);
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_d(36, 10, 10, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x801E8378;
                } else {
                    cur_pc = 0x801E8368;
                }
            }
            0x801E8368 => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(10);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r[5] | n.r[1];
                if b_taken {
                    cur_pc = 0x801E8390;
                } else {
                    cur_pc = 0x801E8378;
                }
            }
            0x801E8378 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801E8390;
                } else {
                    cur_pc = 0x801E8380;
                }
            }
            0x801E8380 => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(10);
                let b_taken = (n.r[5] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E8378; return; }
                    cur_pc = 0x801E8378;
                } else {
                    cur_pc = 0x801E8390;
                }
            }
            0x801E8390 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801E839Cu64;
                n.cycles = cyc; n.pc = 0x802025D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e839c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E839C => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0x1C06u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xEF)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E841C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e841c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E841C => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1A28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = 0x1000000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x10A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = (n.r[24] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1568)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801E849C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e849c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E849C => {
                cyc += 33;
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0x6000000u64;
                n.r[8] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0xF78)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1A28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E851C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e851c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E851C => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0x1000000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x10A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = (n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1568)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[9] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E859C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e859c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E859C => {
                cyc += 20;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0xF80)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x801E85E8;
            }
            0x801E85E8 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[14] as u32);
                n.r[1] = if (n.r[14] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E80BC; return;
                } else {
                    cur_pc = 0x801E8608;
                }
            }
            0x801E8608 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7E54)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.w32((n.r[1] as u32).wrapping_add(0x53EC), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8638; return;
                } else {
                    cur_pc = 0x801E8628;
                }
            }
            0x801E8628 => {
                cyc += 5;
                n.r[12] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x53EC), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801E8638; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8638 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                n.r[1] = if (n.r[24] as i64) < (16i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801E8650;
                } else {
                    cur_pc = 0x801E8648;
                }
            }
            0x801E8648 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E867C;
                } else {
                    cur_pc = 0x801E8650;
                }
            }
            0x801E8650 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7E54)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x53EC), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7E54), n.r[11] as u32);
                cur_pc = 0x801E867C;
            }
            0x801E867C => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[15] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E88A8; return;
                } else {
                    cur_pc = 0x801E8698;
                }
            }
            0x801E8698 => {
                cyc += 16;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = 0x20u64;
                n.r[11] = 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[7] = ((n.r[8] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[13] = ((n.r[8] as i32) >> 2) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E86E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E86D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e86d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E86D8 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801E86E0;
            }
            0x801E86E0 => {
                cyc += 31;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x98)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x99)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x9A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x9B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x9E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x9F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x9B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x9E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x9F)) as u64;
                cur_pc = 0x801E8758;
            }
            0x801E8758 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E8760u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8760 => {
                cyc += 18;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[9] = 0x23u64;
                n.r[11] = 0x10u64;
                n.r[24] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[7] = ((n.r[10] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[15] = ((n.r[10] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801E87B0;
                } else {
                    cur_pc = 0x801E87A8;
                }
            }
            0x801E87A8 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801E87B0;
            }
            0x801E87B0 => {
                cyc += 3;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E87BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x801E87BC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E87CCu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e87cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E87CC => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0x4700000u64;
                n.r[25] = n.r[25] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0x280000u64;
                n.r[8] = n.r[8] | 0x323Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[12] = 0x280000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x3C46u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E884C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e884c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E884C => {
                cyc += 24;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = 0x141Eu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x801E88A8;
            }
            0x801E88A8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8ADC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E88B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e88b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E88B8 => {
                cyc += 17;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = 0x20u64;
                n.r[24] = 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[10] = 0x34u64;
                n.r[7] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[12] = ((n.r[9] as i32) >> 2) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8904; return;
                } else {
                    cur_pc = 0x801E88FC;
                }
            }
            0x801E88FC => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E8904; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8904(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8904 => {
                cyc += 31;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x98)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x99)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x9A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x9B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x9E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x9F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x9B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x9E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x9F)) as u64;
                cur_pc = 0x801E897C;
            }
            0x801E897C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E8984u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8984(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8984 => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x53EC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[14] = 0x30u64;
                n.r[8] = 0x23u64;
                n.r[10] = 0x10u64;
                n.r[15] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[7] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[13] = ((n.r[11] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801E89D8;
                } else {
                    cur_pc = 0x801E89D0;
                }
            }
            0x801E89D0 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801E89D8;
            }
            0x801E89D8 => {
                cyc += 3;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E89E4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x801E89E4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E89F4u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e89f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E89F4 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0x4700000u64;
                n.r[12] = n.r[12] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1D80)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[11] = 0x280000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x323Cu64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x280000u64;
                n.r[9] = n.r[9] | 0x3C46u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801E8A74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8a74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8A74 => {
                cyc += 27;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0x141Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x801E8ADC;
            }
            0x801E8ADC => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x801E8AF4;
            }
            0x801E8AF4 => {
                cyc += 8;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E8B14u64;
                n.cycles = cyc; n.pc = 0x8026BBD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8b14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8B14 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E8B24u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274BF0; return;
            }
            0x801E8B24 => {
                cyc += 30;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE9000000u64;
                n.r[11] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), 0u32);
                n.r[15] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as i32) >> 3) as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8BD0; return;
                } else {
                    cur_pc = 0x801E8B9C;
                }
            }
            0x801E8B9C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801E8BB0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8bb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8BB0 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[11] as u32);
                n.r[1] = if (n.r[11] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8B9C; return;
                } else {
                    cur_pc = 0x801E8BD0;
                }
            }
            0x801E8BD0 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), 0u32);
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801E8C20;
                } else {
                    cur_pc = 0x801E8BF0;
                }
            }
            0x801E8BF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E8BF8u64;
                n.cycles = cyc; n.pc = 0x802A57AC; return;
            }
            0x801E8BF8 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E8BF0; return; }
                    cur_pc = 0x801E8BF0;
                } else {
                    cur_pc = 0x801E8C20;
                }
            }
            0x801E8C20 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x60));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8c40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8C40 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[14] as u8);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82F8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801E8C84u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801E8C84 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5915), n.r[2] as u8);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82EC)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x5u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF801E8CB4u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801E8CB4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5916), n.r[2] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x801E8CC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8cc0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8CC0 => {
                cyc += 25;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x1324));
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.lo;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x3FAA0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x591C)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801E8D24u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8d24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8D24 => {
                cyc += 22;
                n.r[1] = 0x433D0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x43480000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(10, 0u32);
                n.r[6] = 0x438A0000u64;
                n.r[6] = n.r[6] | 0x8000u64;
                n.r[5] = 0x0u64;
                n.r[7] = 0x43F00000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF801E8D7Cu64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            0x801E8D7C => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x42B00000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801E8D94u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x801E8D94 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8CC0; return;
                } else {
                    cur_pc = 0x801E8DA8;
                }
            }
            0x801E8DA8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x593C), 0u64 as u16);
                n.r[31] = 0xFFFFFFFF801E8DBCu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8DCC; return;
            }
            0x801E8DBC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8dcc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8DCC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[31] = 0xFFFFFFFF801E8DE4u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x801E8DE4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x801E8DE8;
            }
            0x801E8DE8 => {
                cyc += 16;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x592E)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x736C)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x58A8), n.r[24] as u16);
                n.r[1] = if (n.r[10] as i64) < (27i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E8DE8; return; }
                    cur_pc = 0x801E8DE8;
                } else {
                    cur_pc = 0x801E8E28;
                }
            }
            0x801E8E28 => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x592E)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x7368)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x58A8), n.r[13] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54D8), 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x270Fu64;
                n.r[24] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54E8), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801E8E70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8E70 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x270Fu64;
                n.w32((n.r[1] as u32).wrapping_add(0x54F0), n.r[8] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E8E70; return; }
                    cur_pc = 0x801E8E70;
                } else {
                    cur_pc = 0x801E8E9C;
                }
            }
            0x801E8E9C => {
                cyc += 7;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x54E4));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8eb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8EB8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x47), 0u64 as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8358)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[1] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8368)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[1] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[1] as u32);
                cur_pc = 0x801E8F38;
            }
            0x801E8F38 => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x10E10000u64;
                n.r[1] = n.r[1] | 0x8000u64;
                n.r[8] = 0u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[11] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E8F84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E8F60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8F60 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801E8F84;
                } else {
                    cur_pc = 0x801E8F68;
                }
            }
            0x801E8F68 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[12] == n.r[24];
                if b_taken {
                    cur_pc = 0x801E8F84;
                } else {
                    cur_pc = 0x801E8F7C;
                }
            }
            0x801E8F7C => {
                cyc += 3;
                n.r[15] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x47), n.r[15] as u8);
                cur_pc = 0x801E8F84;
            }
            0x801E8F84 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54EC), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                cur_pc = 0x801E8F98;
            }
            0x801E8F98 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[1] as u32).wrapping_add(0x5508), n.r[25] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E8F98; return; }
                    cur_pc = 0x801E8F98;
                } else {
                    cur_pc = 0x801E8FC4;
                }
            }
            0x801E8FC4 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801E8FDC;
                } else {
                    cur_pc = 0x801E8FD4;
                }
            }
            0x801E8FD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E8FDCu64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x801E93DC; return;
            }
            0x801E8FDC => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x10000u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9030; return;
                } else {
                    cur_pc = 0x801E8FF4;
                }
            }
            0x801E8FF4 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9030; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E8FFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e8ffc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E8FFC => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x58A0), 0u32);
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA6C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E9028u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E9028 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9298; return;
                } else {
                    cur_pc = 0x801E9030;
                }
            }
            0x801E9030 => {
                cyc += 6;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x58A0), 0u32);
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9284; return;
                } else {
                    cur_pc = 0x801E9048;
                }
            }
            0x801E9048 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x5060)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9268; return;
                } else {
                    cur_pc = 0x801E9060;
                }
            }
            0x801E9060 => {
                cyc += 18;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7E40)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7C88)) as i32 as i64 as u64;
                n.r[7] = n.r[9];
                n.r[31] = 0xFFFFFFFF801E90A8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e90a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E90A8 => {
                cyc += 8;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[14] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E90D4;
                } else {
                    cur_pc = 0x801E90C8;
                }
            }
            0x801E90C8 => {
                cyc += 3;
                n.r[10] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801E90DC;
                } else {
                    cur_pc = 0x801E90D4;
                }
            }
            0x801E90D4 => {
                cyc += 3;
                n.r[11] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                cur_pc = 0x801E90DC;
            }
            0x801E90DC => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9154; return;
                } else {
                    cur_pc = 0x801E90E8;
                }
            }
            0x801E90E8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801E90F4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801E90F4 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5508), n.r[2] as u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x801E9144;
                } else {
                    cur_pc = 0x801E9118;
                }
            }
            0x801E9118 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA88)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF801E9144u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x5930)) as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E9144 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E90E8; return; }
                    cur_pc = 0x801E90E8;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9154; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9154(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9154 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5930)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA94)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[6] = n.r[10];
                n.r[31] = 0xFFFFFFFF801E917Cu64;
                n.r[7] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E917C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x801E91B0;
                } else {
                    cur_pc = 0x801E918C;
                }
            }
            0x801E918C => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEAA0)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF801E91B0u64;
                n.r[7] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E91B0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801E91BCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801E91BC => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54EC), n.r[2] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEAAC)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF801E91E8u64;
                n.r[7] = n.r8((n.r[24] as u32).wrapping_add(0xC)) as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e91e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E91E8 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x2000000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x400u64;
                n.r[10] = n.r[14] & n.r[1];
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801E923C;
                } else {
                    cur_pc = 0x801E920C;
                }
            }
            0x801E920C => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801E923C;
                } else {
                    cur_pc = 0x801E9214;
                }
            }
            0x801E9214 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[12] = n.r[8] & n.r[1];
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[9] & 0x0u64;
                if b_taken {
                    cur_pc = 0x801E923C;
                } else {
                    cur_pc = 0x801E9234;
                }
            }
            0x801E9234 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9298; return;
                } else {
                    cur_pc = 0x801E923C;
                }
            }
            0x801E923C => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEAC0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEAB4)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF801E9260u64;
                n.r[6] = n.r[25];
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E9260 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9298; return;
                } else {
                    cur_pc = 0x801E9268;
                }
            }
            0x801E9268 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEAEC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E927Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801E927C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9298; return;
                } else {
                    cur_pc = 0x801E9284;
                }
            }
            0x801E9284 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEAFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E9298u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9298(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9298 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x58A0)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801E9300;
                } else {
                    cur_pc = 0x801E92A8;
                }
            }
            0x801E92A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E92B0u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x8025B370; return;
            }
            0x801E92B0 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D2), n.r[2] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x592E), n.r[14] as u8);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0x13u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5458), n.r[15] as u32);
                n.r[1] = 0x4u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E92F0;
                } else {
                    cur_pc = 0x801E92E0;
                }
            }
            0x801E92E0 => {
                cyc += 4;
                n.r[11] = 0x16u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D4), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9354; return;
                } else {
                    cur_pc = 0x801E92F0;
                }
            }
            0x801E92F0 => {
                cyc += 4;
                n.r[8] = 0xEu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D4), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9354; return;
                } else {
                    cur_pc = 0x801E9300;
                }
            }
            0x801E9300 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801E930Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x55A0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801E930C => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D2), n.r[2] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x592E), 0u64 as u8);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xCu64;
                n.w32((n.r[1] as u32).wrapping_add(0x5458), n.r[9] as u32);
                n.r[1] = 0x4u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9348; return;
                } else {
                    cur_pc = 0x801E9338;
                }
            }
            0x801E9338 => {
                cyc += 4;
                n.r[13] = 0x24u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D4), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9354; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9348; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9348 => {
                cyc += 4;
                n.r[25] = 0x16u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D4), n.r[25] as u16);
                cur_pc = 0x801E9354;
            }
            0x801E9354 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54D2)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E9388;
                } else {
                    cur_pc = 0x801E9368;
                }
            }
            0x801E9368 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB00)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E9388u64;
                n.r[7] = 0x190u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801E9388 => {
                cyc += 5;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54DC), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x801E93A8;
                } else {
                    cur_pc = 0x801E939C;
                }
            }
            0x801E939C => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0x41400000u64;
                if b_taken {
                    cur_pc = 0x801E93BC;
                } else {
                    cur_pc = 0x801E93AC;
                }
            }
            0x801E93A8 => {
                cyc += 2;
                n.r[1] = 0x41400000u64;
                cur_pc = 0x801E93AC;
            }
            0x801E93AC => {
                cyc += 4;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x54E0));
                if b_taken {
                    cur_pc = 0x801E93CC;
                } else {
                    cur_pc = 0x801E93BC;
                }
            }
            0x801E93BC => {
                cyc += 5;
                n.r[1] = 0x41000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x54E0));
                cur_pc = 0x801E93CC;
            }
            0x801E93CC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e93dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E93DC => {
                cyc += 3;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x801E93E4;
            }
            0x801E93E4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                cur_pc = 0x801E93FC;
            }
            0x801E93FC => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5930), 0u64 as u16);
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E93FC; return; }
                    cur_pc = 0x801E93FC;
                } else {
                    cur_pc = 0x801E9424;
                }
            }
            0x801E9424 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                cur_pc = 0x801E9428;
            }
            0x801E9428 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.r[1] = if (n.r[14] as i64) < (5i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9464; return;
                } else {
                    cur_pc = 0x801E9440;
                }
            }
            0x801E9440 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9464; return;
                } else {
                    cur_pc = 0x801E9448;
                }
            }
            0x801E9448 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5930)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x801E9464; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9464(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9464 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801E94AC;
                } else {
                    cur_pc = 0x801E9488;
                }
            }
            0x801E9488 => {
                cyc += 7;
                n.r[24] = ((n.r[4] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801E94AC;
                } else {
                    cur_pc = 0x801E94A4;
                }
            }
            0x801E94A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801E94B0;
                } else {
                    cur_pc = 0x801E94AC;
                }
            }
            0x801E94AC => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x801E94B0;
            }
            0x801E94B0 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E950C; return;
                } else {
                    cur_pc = 0x801E94B8;
                }
            }
            0x801E94B8 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x706C)) as u64;
                n.r[15] = n.r[14] & 0x81u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E950C; return;
                } else {
                    cur_pc = 0x801E94E0;
                }
            }
            0x801E94E0 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E950C; return;
                } else {
                    cur_pc = 0x801E94E8;
                }
            }
            0x801E94E8 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E950C; return;
                } else {
                    cur_pc = 0x801E94F0;
                }
            }
            0x801E94F0 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E950C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E94F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e94f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E94F8 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5930)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x6), n.r[8] as u16);
                cur_pc = 0x801E950C;
            }
            0x801E950C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9428; return;
                } else {
                    cur_pc = 0x801E9520;
                }
            }
            0x801E9520 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801E9528 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x54DC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54D2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.div(n.r[15] as i32, n.r[24] as i32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x54EC)) as i32 as i64 as u64;
                n.r[25] = n.hi;
                cur_pc = 0x801E954C;
            }
            0x801E954C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x801E955C;
                } else {
                    cur_pc = 0x801E9558;
                }
            }
            0x801E9558 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801E9558); return;
            }
            0x801E955C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x801E9574;
                } else {
                    cur_pc = 0x801E9568;
                }
            }
            0x801E9568 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E9574;
                } else {
                    cur_pc = 0x801E9570;
                }
            }
            0x801E9570 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801E9570); return;
            }
            0x801E9574 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = n.r[25] != n.r[8];
                n.w32((n.r[1] as u32).wrapping_add(0x54DC), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9588; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9580; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9580(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9580 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54E8), 0u32);
                cur_pc = 0x801E9588;
            }
            0x801E9588 => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B81)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[1] = if (n.r[12] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E95BC;
                } else {
                    cur_pc = 0x801E95B4;
                }
            }
            0x801E95B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x4u64;
                if b_taken {
                    cur_pc = 0x801E95C0;
                } else {
                    cur_pc = 0x801E95BC;
                }
            }
            0x801E95BC => {
                cyc += 2;
                n.r[4] = 0x3u64;
                cur_pc = 0x801E95C0;
            }
            0x801E95C0 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9648; return;
                } else {
                    cur_pc = 0x801E95D0;
                }
            }
            0x801E95D0 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5508)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x54DC)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E95FC; return;
                } else {
                    cur_pc = 0x801E95F4;
                }
            }
            0x801E95F4 => {
                cyc += 3;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54F0), 0u32);
                n.cycles = cyc; n.pc = 0x801E95FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e95fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E95FC => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B81)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[1] = if (n.r[12] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E9634;
                } else {
                    cur_pc = 0x801E962C;
                }
            }
            0x801E962C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x4u64;
                if b_taken {
                    cur_pc = 0x801E9638;
                } else {
                    cur_pc = 0x801E9634;
                }
            }
            0x801E9634 => {
                cyc += 2;
                n.r[4] = 0x3u64;
                cur_pc = 0x801E9638;
            }
            0x801E9638 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E95D0; return;
                } else {
                    cur_pc = 0x801E9648;
                }
            }
            0x801E9648 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x54D4)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9680; return;
                } else {
                    cur_pc = 0x801E9658;
                }
            }
            0x801E9658 => {
                cyc += 6;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[25] as i32) >> 16) as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54D4), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9680; return;
                } else {
                    cur_pc = 0x801E9670;
                }
            }
            0x801E9670 => {
                cyc += 5;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x54E0));
                n.cycles = cyc; n.pc = 0x801E9680; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9680(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9680 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x54E0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x54E4));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x1320));
                n.fpu_s(1, 10, 6, 8);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x58A0)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 8, 0);
                n.fpu_s(33, 16, 10, 0);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(0, 10, 4, 6);
                n.fpu_d(32, 16, 10, 0);
                let b_taken = n.r[8] == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x54E4));
                if b_taken {
                    cur_pc = 0x801E96DC;
                } else {
                    cur_pc = 0x801E96C4;
                }
            }
            0x801E96C4 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x54DC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r16(n.r[11] as u32) as u64;
                if b_taken {
                    cur_pc = 0x801E96F0;
                } else {
                    cur_pc = 0x801E96DC;
                }
            }
            0x801E96DC => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x54DC)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80210000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x55A0)) as u64;
                cur_pc = 0x801E96F0;
            }
            0x801E96F0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801E96F8 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x54DC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x54D2)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[14] ^ n.r[24];
                let j_tgt = n.r[31] as u32;
                n.r[2] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9718(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9718 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[15] as u32);
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[12] = 0x1010000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.r[9] = 0x1020000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.cycles = cyc; n.pc = 0x801E9798; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9798(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9798 => {
                cyc += 33;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB4000000u64;
                n.r[1] = 0x50000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x5C0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[1] = n.r[1] | 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x591C)) as u64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = 0x7C00000u64;
                n.r[9] = n.r[9] | 0x7C0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E9818; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9818(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9818 => {
                cyc += 33;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1402u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801E9898; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9898(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9898 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = 0x20000u64;
                n.r[14] = n.r[14] | 0x204u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[12] = n.r[12] | 0x60u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = 0x3860000u64;
                n.r[14] = n.r[14] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8448)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = 0x3880000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x801E9918; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9918(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9918 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x10u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8448)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0x38A0000u64;
                n.r[10] = n.r[10] | 0x10u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8448)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801E9998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9998 => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[8] = 0x500000u64;
                n.r[8] = n.r[8] | 0x41C8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFCFF0000u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFE0000u64;
                n.r[15] = n.r[15] | 0x793Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = n.r[14] & n.r[1];
                n.r[1] = 0x8010000u64;
                n.r[1] = n.r[1] | 0x80u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x801E9A1C;
                } else {
                    cur_pc = 0x801E9A14;
                }
            }
            0x801E9A14 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9A54; return;
                } else {
                    cur_pc = 0x801E9A1C;
                }
            }
            0x801E9A1C => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x593C), n.r[10] as u16);
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9AAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9A44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9a44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9A44 => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x593C), n.r[13] as u16);
                if b_taken {
                    cur_pc = 0x801E9AAC;
                } else {
                    cur_pc = 0x801E9A54;
                }
            }
            0x801E9A54 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x80000u64;
                n.r[1] = n.r[1] | 0x2u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & n.r[1];
                n.r[1] = 0x2020000u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & n.r[1];
                if b_taken {
                    cur_pc = 0x801E9A84;
                } else {
                    cur_pc = 0x801E9A7C;
                }
            }
            0x801E9A7C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801E9AAC;
                } else {
                    cur_pc = 0x801E9A84;
                }
            }
            0x801E9A84 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[11] as i64) > 0;
                n.w16((n.r[1] as u32).wrapping_add(0x593C), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x801E9AAC;
                } else {
                    cur_pc = 0x801E9AA4;
                }
            }
            0x801E9AA4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x593C), 0u64 as u16);
                cur_pc = 0x801E9AAC;
            }
            0x801E9AAC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x80), 0u32);
                n.cycles = cyc; n.pc = 0x801E9AB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9ab0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9AB0 => {
                cyc += 18;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.lo;
                n.w8((n.r[1] as u32).wrapping_sub(0x7C71), n.r[24] as u8);
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E9AB0; return; }
                    cur_pc = 0x801E9AB0;
                } else {
                    cur_pc = 0x801E9AF8;
                }
            }
            0x801E9AF8 => {
                cyc += 3;
                n.r[9] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                cur_pc = 0x801E9B00;
            }
            0x801E9B00 => {
                cyc += 22;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.w8((n.r[1] as u32).wrapping_sub(0x7C71), n.r[12] as u8);
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E9B00; return; }
                    cur_pc = 0x801E9B00;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9B58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9B58 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8380)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E9B68u64;
                n.r[5] = 0x80u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801E9B68 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801E9BA4;
                } else {
                    cur_pc = 0x801E9B78;
                }
            }
            0x801E9B78 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8400)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x801E9BA4;
            }
            0x801E9BA4 => {
                cyc += 22;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0x20000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E9BF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9bf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9BF8 => {
                cyc += 12;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x54D8)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x54E4));
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5458)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 6, 4);
                n.fpu_s(0, 10, 6, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[15] = n.fpu_mfc1(16);
                cur_pc = 0x801E9C24;
            }
            0x801E9C24 => {
                cyc += 4;
                n.w32((n.r[1] as u32).wrapping_add(0x54D8), n.r[15] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9D20; return;
                } else {
                    cur_pc = 0x801E9C34;
                }
            }
            0x801E9C34 => {
                cyc += 17;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x592E)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54D8), n.r[9] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u32);
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[24] as u32) as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[12] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9CD0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9C78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9c78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9C78 => {
                cyc += 22;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[10] as u32).wrapping_sub(0x2), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x592E)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x58A8)) as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7368)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                let b_taken = n.r[14] != n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801E9C78; return; }
                    cur_pc = 0x801E9C78;
                } else {
                    cur_pc = 0x801E9CD0;
                }
            }
            0x801E9CD0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E9CE0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801E9528; return;
            }
            0x801E9CE0 => {
                cyc += 17;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x592E)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x7368)) as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x58A8), n.r[2] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x58AA), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x801E9D20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9D20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E9D28u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            0x801E9D28 => {
                cyc += 18;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x54E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x54E4));
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0x136u64;
                n.fpu_w(32, 4, 18);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                n.fpu_s(0, 8, 4, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[11] = n.fpu_mfc1(10);
                n.w32((n.r[1] as u32).wrapping_add(0x54E8), n.r[11] as u32);
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (-31i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801E9DB8;
                } else {
                    cur_pc = 0x801E9D70;
                }
            }
            0x801E9D70 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (320i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801E9DB8;
                } else {
                    cur_pc = 0x801E9D7C;
                }
            }
            0x801E9D7C => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x5915)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[6] = n.r[13];
                n.r[7] = 0xC2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801E9DB4u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801E9DB4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                cur_pc = 0x801E9DB8;
            }
            0x801E9DB8 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x801E9DC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9dc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9DC0 => {
                cyc += 25;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x54F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x54E4));
                n.fpu_mtc1(18, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x136u64;
                n.fpu_w(32, 4, 18);
                n.fpu_s(0, 8, 4, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[13] = n.fpu_mfc1(10);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x54F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (-31i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9E70; return;
                } else {
                    cur_pc = 0x801E9E24;
                }
            }
            0x801E9E24 => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (320i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9E70; return;
                } else {
                    cur_pc = 0x801E9E30;
                }
            }
            0x801E9E30 => {
                cyc += 15;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x5916)) as u64;
                n.r[11] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[6] = n.r[14];
                n.r[7] = 0xC2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF801E9E6Cu64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9e6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9E6C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                cur_pc = 0x801E9E70;
            }
            0x801E9E70 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9DC0; return;
                } else {
                    cur_pc = 0x801E9E84;
                }
            }
            0x801E9E84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E9E8Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            0x801E9E8C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x592E)) as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E9EAC;
                } else {
                    cur_pc = 0x801E9EA4;
                }
            }
            0x801E9EA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = 0u64;
                if b_taken {
                    cur_pc = 0x801E9EBC;
                } else {
                    cur_pc = 0x801E9EAC;
                }
            }
            0x801E9EAC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801E9EB8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B558; return;
            }
            0x801E9EB8 => {
                cyc += 2;
                n.r[18] = n.r[2];
                cur_pc = 0x801E9EBC;
            }
            0x801E9EBC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x592E)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E9EDC;
                } else {
                    cur_pc = 0x801E9ED0;
                }
            }
            0x801E9ED0 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9EE0; return;
                } else {
                    cur_pc = 0x801E9EDC;
                }
            }
            0x801E9EDC => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x801E9EE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9ee0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9EE0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[8] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801E9EF8;
                } else {
                    cur_pc = 0x801E9EF0;
                }
            }
            0x801E9EF0 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801E9EF8;
            }
            0x801E9EF8 => {
                cyc += 3;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0xFFFFFFE5)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x801E9F0C;
                } else {
                    cur_pc = 0x801E9F04;
                }
            }
            0x801E9F04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9F2C; return;
                } else {
                    cur_pc = 0x801E9F0C;
                }
            }
            0x801E9F0C => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[14] = ((n.r[16] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801E9F24;
                } else {
                    cur_pc = 0x801E9F1C;
                }
            }
            0x801E9F1C => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801E9F24;
            }
            0x801E9F24 => {
                cyc += 3;
                n.r[16] = n.r[14];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFE5)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E9F2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9f2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9F2C => {
                cyc += 24;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x54D8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5458)) as i32 as i64 as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xC9u64;
                n.div(n.r[11] as i32, n.r[13] as i32);
                n.r[9] = n.hi;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[15] = 0x14u64;
                n.r[8] = 0x14u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[5] = n.r[18];
                n.r[6] = n.r[17];
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801E9F90;
                } else {
                    cur_pc = 0x801E9F8C;
                }
            }
            0x801E9F8C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801E9F8C); return;
            }
            0x801E9F90 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x801E9FA8;
                } else {
                    cur_pc = 0x801E9F9C;
                }
            }
            0x801E9F9C => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E9FA8;
                } else {
                    cur_pc = 0x801E9FA4;
                }
            }
            0x801E9FA4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801E9FA4); return;
            }
            0x801E9FA8 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[31] = 0xFFFFFFFF801E9FBCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801E9FBC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x592E)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9FD8; return;
                } else {
                    cur_pc = 0x801E9FD0;
                }
            }
            0x801E9FD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E9FE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E9FD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e9fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E9FD8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801E9FE4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B558; return;
            }
            0x801E9FE4 => {
                cyc += 2;
                n.r[17] = n.r[2];
                cur_pc = 0x801E9FE8;
            }
            0x801E9FE8 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x592E)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA008; return;
                } else {
                    cur_pc = 0x801E9FFC;
                }
            }
            0x801E9FFC => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x58A8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA00C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

