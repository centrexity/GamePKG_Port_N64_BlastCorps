// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801E7834 {
            if v_pc < 0x801E7364 {
                if v_pc < 0x801E7130 {
                    if v_pc >= 0x801E7000 && v_pc <= 0x801E7060 { f_801e7000(n); }
                    else                     if v_pc >= 0x801E7064 && v_pc <= 0x801E70C4 { f_801e7064(n); }
                    else                     if v_pc >= 0x801E70F0 && v_pc <= 0x801E70F0 { f_801e70f0(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x801E7130 && v_pc <= 0x801E71B0 { f_801e7130(n); }
                    else                     if v_pc >= 0x801E71C0 && v_pc <= 0x801E71FC { f_801e71c0(n); }
                    else                     if v_pc >= 0x801E7240 && v_pc <= 0x801E72B8 { f_801e7240(n); }
                    else                     if v_pc >= 0x801E72C0 && v_pc <= 0x801E735C { f_801e72c0(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x801E75B0 {
                    if v_pc >= 0x801E7364 && v_pc <= 0x801E73C0 { f_801e7364(n); }
                    else                     if v_pc >= 0x801E73C8 && v_pc <= 0x801E7470 { f_801e73c8(n); }
                    else                     if v_pc >= 0x801E7474 && v_pc <= 0x801E74E8 { f_801e7474(n); }
                    else                     if v_pc >= 0x801E7518 && v_pc <= 0x801E7598 { f_801e7518(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x801E75B0 && v_pc <= 0x801E7648 { f_801e75b0(n); }
                    else                     if v_pc >= 0x801E765C && v_pc <= 0x801E7700 { f_801e765c(n); }
                    else                     if v_pc >= 0x801E7708 && v_pc <= 0x801E778C { f_801e7708(n); }
                    else                     if v_pc >= 0x801E77AC && v_pc <= 0x801E7820 { f_801e77ac(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        } else {
            if v_pc < 0x801E7C3C {
                if v_pc < 0x801E7A74 {
                    if v_pc >= 0x801E7834 && v_pc <= 0x801E78C4 { f_801e7834(n); }
                    else                     if v_pc >= 0x801E78D4 && v_pc <= 0x801E7948 { f_801e78d4(n); }
                    else                     if v_pc >= 0x801E795C && v_pc <= 0x801E79B4 { f_801e795c(n); }
                    else                     if v_pc >= 0x801E79C8 && v_pc <= 0x801E7A10 { f_801e79c8(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x801E7A74 && v_pc <= 0x801E7A74 { f_801e7a74(n); }
                    else                     if v_pc >= 0x801E7AA8 && v_pc <= 0x801E7AA8 { f_801e7aa8(n); }
                    else                     if v_pc >= 0x801E7B28 && v_pc <= 0x801E7B28 { f_801e7b28(n); }
                    else                     if v_pc >= 0x801E7BA8 && v_pc <= 0x801E7C28 { f_801e7ba8(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x801E7E48 {
                    if v_pc >= 0x801E7C3C && v_pc <= 0x801E7C3C { f_801e7c3c(n); }
                    else                     if v_pc >= 0x801E7CBC && v_pc <= 0x801E7D24 { f_801e7cbc(n); }
                    else                     if v_pc >= 0x801E7D60 && v_pc <= 0x801E7D90 { f_801e7d60(n); }
                    else                     if v_pc >= 0x801E7DB0 && v_pc <= 0x801E7E3C { f_801e7db0(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x801E7E48 && v_pc <= 0x801E7E5C { f_801e7e48(n); }
                    else                     if v_pc >= 0x801E7E9C && v_pc <= 0x801E7E9C { f_801e7e9c(n); }
                    else                     if v_pc >= 0x801E7F1C && v_pc <= 0x801E7F1C { f_801e7f1c(n); }
                    else                     if v_pc >= 0x801E7F94 && v_pc <= 0x801E7F94 { f_801e7f94(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801E7000 || nxt > 0x801E7F94 { return; }
    }
}

pub fn f_801e7000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7000 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801E700C;
            }
            0x801E700C => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x1A68), 0u64 as u16);
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x43D4)) as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x1A6A), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xE73Cu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[25] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x96), n.r[8] as u16);
                n.r[31] = 0xFFFFFFFF801E7060u64;
                n.w32((n.r[1] as u32).wrapping_add(0x53E8), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8029DEA0; return;
            }
            0x801E7060 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                n.cycles = cyc; n.pc = 0x801E7064; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7064(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7064 => {
                cyc += 20;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x40), n.r[10] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4B00)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[9] = ((n.r[8] as u32) << (n.r[25] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[24] & n.r[9];
                n.r[13] = n.r[11] & n.r[12];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7304; return;
                } else {
                    cur_pc = 0x801E70B4;
                }
            }
            0x801E70B4 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[15] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E70F0; return;
                } else {
                    cur_pc = 0x801E70C4;
                }
            }
            0x801E70C4 => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[8] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x4EF0)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7304; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E70F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e70f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E70F0 => {
                cyc += 16;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xF78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xE90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[7] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7130u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202100; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7130 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x7E94)) as i16 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_w(33, 10, 8);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x1A70));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1B58));
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.fpu_d(0, 18, 10, 16);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 6, 6);
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10A8)) as i32 as i64 as u64;
                n.fpu_d(13, 4, 18, 0);
                n.r[6] = n.fpu_mfc1(6);
                n.r[25] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801E71B0;
            }
            0x801E71B0 => {
                cyc += 4;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x9C));
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x1A70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E71C0u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e71c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E71C0 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x2540));
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1568)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(8);
                n.r[6] = n.fpu_mfc1(8);
                n.r[7] = n.fpu_mfc1(8);
                n.r[13] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E71FCu64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x801E71FC => {
                cyc += 17;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1AC0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xEE0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7240u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0xE90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7240(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7240 => {
                cyc += 30;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8060)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7EF4)) as u64;
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x4));
                n.r[7] = n.r8(n.r[9] as u32) as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1AC0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7F08)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FB4)) as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF801E72B8u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802022EC; return;
            }
            0x801E72B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E72C0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202380; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e72c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E72C0 => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x53C0), n.r[13] as u8);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x1A6A), n.r[10] as u16);
                cur_pc = 0x801E7304;
            }
            0x801E7304 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (19i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7064; return;
                } else {
                    cur_pc = 0x801E7318;
                }
            }
            0x801E7318 => {
                cyc += 8;
                n.fpu_mtc1(16, 0u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1A28)) as i32 as i64 as u64;
                n.r[5] = 0x41A00000u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801E7338u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x801E7338 => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[8] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7364; return;
                } else {
                    cur_pc = 0x801E735C;
                }
            }
            0x801E735C => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E7364; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7364(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7364 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801E7388;
                } else {
                    cur_pc = 0x801E737C;
                }
            }
            0x801E737C => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7408; return;
                } else {
                    cur_pc = 0x801E7388;
                }
            }
            0x801E7388 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x801E7398;
                } else {
                    cur_pc = 0x801E7390;
                }
            }
            0x801E7390 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E73D0; return;
                } else {
                    cur_pc = 0x801E7398;
                }
            }
            0x801E7398 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x801E73A8;
                } else {
                    cur_pc = 0x801E73A0;
                }
            }
            0x801E73A0 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7408; return;
                } else {
                    cur_pc = 0x801E73A8;
                }
            }
            0x801E73A8 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x801E73B8;
                } else {
                    cur_pc = 0x801E73B0;
                }
            }
            0x801E73B0 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7444; return;
                } else {
                    cur_pc = 0x801E73B8;
                }
            }
            0x801E73B8 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E73C8; return;
                } else {
                    cur_pc = 0x801E73C0;
                }
            }
            0x801E73C0 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7408; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E73C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e73c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E73C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801E7424;
                } else {
                    cur_pc = 0x801E73D0;
                }
            }
            0x801E73D0 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4B82)) as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801E7444;
                } else {
                    cur_pc = 0x801E7408;
                }
            }
            0x801E7408 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D4)) as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801E7444;
                } else {
                    cur_pc = 0x801E7424;
                }
            }
            0x801E7424 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE484)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE47C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE450)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7444u64;
                n.r[7] = 0x8Bu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801E7444 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE494)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7458u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801E7458 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x801E7470;
                } else {
                    cur_pc = 0x801E7468;
                }
            }
            0x801E7468 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7474; return;
                } else {
                    cur_pc = 0x801E7470;
                }
            }
            0x801E7470 => {
                cyc += 2;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E7474; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7474(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7474 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E747Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x801E74E8; return;
            }
            0x801E747C => {
                cyc += 27;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x53D4));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x53D8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x53DC));
                n.r[1] = 0x40100000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(2, 10, 6, 8);
                n.r[2] = 0xFFFFFFFF80210000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x53E0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E6), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E4), 0u64 as u16);
                n.r[1] = 0x1u64;
                n.r[24] = if (n.r[1] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[24];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801E74E8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x53C0)) as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x1A68), n.r[14] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF801E7518u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7518(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7518 => {
                cyc += 11;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x53C0)) as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7E6C)) as u64;
                n.r[31] = 0xFFFFFFFF801E7544u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801E7544 => {
                cyc += 21;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x53C0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x1A70));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x53D4));
                n.r[13] = n.r8(n.r[10] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7EE0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x53DC));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801E7598 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[24] = n.r[15] ^ 0x1u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x801E75B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e75b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E75B0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7E58)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[31] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x60));
                n.w32((n.r[29] as u32).wrapping_add(0x144), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x14C), n.r[14] as u16);
                n.r[25] = n.lo;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801E75ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8028A3E4; return;
            }
            0x801E75EC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F80), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF801E7600u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F7C), 0u32);
                n.cycles = cyc; n.pc = 0x802A5720; return;
            }
            0x801E7600 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E7608u64;
                n.cycles = cyc; n.pc = 0x8029E0AC; return;
            }
            0x801E7608 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E7610u64;
                n.cycles = cyc; n.pc = 0x8028A470; return;
            }
            0x801E7610 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7744; return;
                } else {
                    cur_pc = 0x801E7624;
                }
            }
            0x801E7624 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E762Cu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801E762C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7744; return;
                } else {
                    cur_pc = 0x801E7634;
                }
            }
            0x801E7634 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0xC28)) as u64;
                n.r[13] = n.r[12] & 0x9000u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7684; return;
                } else {
                    cur_pc = 0x801E7648;
                }
            }
            0x801E7648 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC2A)) as u64;
                n.r[15] = n.r[14] & 0x9000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7684; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E765C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e765c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E765C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801E7668u64;
                n.r[5] = 0x2000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x801E7668 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF801E767Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801E767C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7744; return;
                } else {
                    cur_pc = 0x801E7684;
                }
            }
            0x801E7684 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC28)) as u64;
                n.r[25] = n.r[24] & 0x4000u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7744; return;
                } else {
                    cur_pc = 0x801E7698;
                }
            }
            0x801E7698 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC2A)) as u64;
                n.r[9] = n.r[8] & 0x4000u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7744; return;
                } else {
                    cur_pc = 0x801E76AC;
                }
            }
            0x801E76AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF801E76C0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801E76C0 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A88)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x53E8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A8C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[10] as u8);
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801E76F8;
                } else {
                    cur_pc = 0x801E76EC;
                }
            }
            0x801E76EC => {
                cyc += 3;
                n.r[1] = 0x80u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7708; return;
                } else {
                    cur_pc = 0x801E76F8;
                }
            }
            0x801E76F8 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E772C; return;
                } else {
                    cur_pc = 0x801E7700;
                }
            }
            0x801E7700 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E772C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E7708; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7708(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7708 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A88)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A8C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x801E7744;
                } else {
                    cur_pc = 0x801E772C;
                }
            }
            0x801E772C => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                cur_pc = 0x801E7744;
            }
            0x801E7744 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (-10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E77B8; return;
                } else {
                    cur_pc = 0x801E7758;
                }
            }
            0x801E7758 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E7760u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801E7760 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E77B8; return;
                } else {
                    cur_pc = 0x801E7768;
                }
            }
            0x801E7768 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC2E)) as i8 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (-10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E77AC; return;
                } else {
                    cur_pc = 0x801E777C;
                }
            }
            0x801E777C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E77B8; return;
                } else {
                    cur_pc = 0x801E778C;
                }
            }
            0x801E778C => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x53E4)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E4), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E77B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E77AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e77ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E77AC => {
                cyc += 4;
                n.r[14] = 0x2EEu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E4), n.r[14] as u16);
                cur_pc = 0x801E77B8;
            }
            0x801E77B8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0x200u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801E77FC;
                } else {
                    cur_pc = 0x801E77CC;
                }
            }
            0x801E77CC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[11] = n.r[25] & 0x200u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801E77FC;
                } else {
                    cur_pc = 0x801E77E0;
                }
            }
            0x801E77E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E77E8u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801E77E8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x801E77FC;
                } else {
                    cur_pc = 0x801E77F0;
                }
            }
            0x801E77F0 => {
                cyc += 4;
                n.r[8] = 0x2EEu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E4), n.r[8] as u16);
                cur_pc = 0x801E77FC;
            }
            0x801E77FC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7880; return;
                } else {
                    cur_pc = 0x801E7810;
                }
            }
            0x801E7810 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E7818u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801E7818 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7880; return;
                } else {
                    cur_pc = 0x801E7820;
                }
            }
            0x801E7820 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC2E)) as i8 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E7834; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7834 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801E7880;
                } else {
                    cur_pc = 0x801E7854;
                }
            }
            0x801E7854 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x53E6)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E6), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x801E7880;
                } else {
                    cur_pc = 0x801E7874;
                }
            }
            0x801E7874 => {
                cyc += 4;
                n.r[11] = 0x2EEu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E6), n.r[11] as u16);
                cur_pc = 0x801E7880;
            }
            0x801E7880 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[9] = n.r[8] & 0x100u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x801E78C4;
                } else {
                    cur_pc = 0x801E7894;
                }
            }
            0x801E7894 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC2A)) as u64;
                n.r[13] = n.r[10] & 0x100u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801E78C4;
                } else {
                    cur_pc = 0x801E78A8;
                }
            }
            0x801E78A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E78B0u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801E78B0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x801E78C4;
                } else {
                    cur_pc = 0x801E78B8;
                }
            }
            0x801E78B8 => {
                cyc += 4;
                n.r[12] = 0x2EEu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E6), n.r[12] as u16);
                cur_pc = 0x801E78C4;
            }
            0x801E78C4 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7938; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E78D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e78d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E78D4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x53E4)) as u64;
                n.r[1] = if (n.r[15] as i64) < (750i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801E7938;
                } else {
                    cur_pc = 0x801E78E8;
                }
            }
            0x801E78E8 => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[25] = if n.r[24] < 0x1u64 { 1 } else { 0 };
                n.r[5] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x14C)) as u64;
                n.r[31] = 0xFFFFFFFF801E790Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801E790C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x801E7924;
                } else {
                    cur_pc = 0x801E791C;
                }
            }
            0x801E791C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E7924u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E74E8; return;
            }
            0x801E7924 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x53E4)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFD12)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E4), n.r[9] as u16);
                cur_pc = 0x801E7938;
            }
            0x801E7938 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E79C8; return;
                } else {
                    cur_pc = 0x801E7948;
                }
            }
            0x801E7948 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x53E6)) as u64;
                n.r[1] = if (n.r[13] as i64) < (750i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E79C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E795C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e795c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E795C => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[14] ^ n.r[15];
                n.r[24] = if n.r[24] < 0x1u64 { 1 } else { 0 };
                n.r[5] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x14C)) as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7990u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801E7990 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x1A68)) as i16 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x1A6A)) as i16 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[8];
                if b_taken {
                    cur_pc = 0x801E79B4;
                } else {
                    cur_pc = 0x801E79AC;
                }
            }
            0x801E79AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801E79B4u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x801E74E8; return;
            }
            0x801E79B4 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x53E6)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFD12)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53E6), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x801E79C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e79c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E79C8 => {
                cyc += 18;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[12] = n.lo;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7A10u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x801E7A10 => {
                cyc += 25;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[25] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[8] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.r[10] = n.r[10] | 0x6u64;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x806u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801E7A74u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7a74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7A74 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x406u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801E7AA8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7aa8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7AA8 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[24] = 0x6000000u64;
                n.r[8] = 0x1000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[14] = 0x1000000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[9] = 0x300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFE000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801E7B28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7b28(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7B28 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFF100000u64;
                n.r[9] = n.r[9] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFC0000u64;
                n.r[8] = n.r[8] | 0xFFFCu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF64F0000u64;
                n.r[13] = n.r[13] | 0xC3BCu64;
                n.cycles = cyc; n.pc = 0x801E7BA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7ba8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7BA8 => {
                cyc += 32;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF100000u64;
                n.r[25] = n.r[25] | 0x13Fu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7C28u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80259450; return;
            }
            0x801E7C28 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7C3Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80200BE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7c3c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7C3C => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x1402u64;
                n.r[15] = 0x18u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0x15u64;
                n.r[24] = 0x15u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[11] = 0xA0u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = 0x50u64;
                n.r[12] = 0xA0u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7FBC)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7FC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801E7CBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7cbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7CBC => {
                cyc += 12;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7CECu64;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801E7CEC => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.divu(n.r[9] as u32, n.r[1] as u32);
                n.r[10] = n.hi;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[13] as u32, n.r[1] as u32);
                n.r[12] = n.lo;
                n.r[1] = if n.r[12] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7E3C; return;
                } else {
                    cur_pc = 0x801E7D24;
                }
            }
            0x801E7D24 => {
                cyc += 15;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7E4C)) as i8 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7E50)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7E50), n.r[25] as u16);
                n.r[11] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7D80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801E7D60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7d60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7D60 => {
                cyc += 9;
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0xFFFFFFC4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7E50), n.r[13] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[12] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7E4C), n.r[12] as u8);
                cur_pc = 0x801E7D80;
            }
            0x801E7D80 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7E50)) as i16 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7DB0; return;
                } else {
                    cur_pc = 0x801E7D90;
                }
            }
            0x801E7D90 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7E4C)) as i8 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7E50), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7E4C), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x801E7DB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7db0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7DB0 => {
                cyc += 25;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x7E50)) as i16 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[9] = 0x54u64;
                n.r[10] = 0x15u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[8] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.r[9] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0x15u64;
                n.r[15] = 0x15u64;
                n.r[12] = 0x1u64;
                n.r[14] = 0xFFu64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                cur_pc = 0x801E7E10;
            }
            0x801E7E10 => {
                cyc += 9;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7FBC)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7FC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x801E7E30;
            }
            0x801E7E30 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[31] = 0xFFFFFFFF801E7E3Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801E7E3C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7E48u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259C24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7e48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7E48 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x42200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801E7E9C; return;
                } else {
                    cur_pc = 0x801E7E5C;
                }
            }
            0x801E7E5C => {
                cyc += 16;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x457A0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801E7E9Cu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7e9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7E9C => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x53D4));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x53D8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x1B50));
                n.fpu_s(1, 18, 10, 16);
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0x3F800000u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.fpu_d(2, 18, 8, 10);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_d(3, 6, 18, 4);
                n.fpu_d(0, 10, 8, 6);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x53D8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x53DC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x53E0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1B48));
                n.fpu_s(1, 8, 4, 16);
                n.cycles = cyc; n.pc = 0x801E7F1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7f1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7F1C => {
                cyc += 30;
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[6] = n.fpu_mfc1(18);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(2, 4, 6, 10);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 6, 4, 8);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_d(3, 4, 6, 10);
                n.fpu_d(0, 6, 8, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x53E0));
                n.r[1] = 0x3F800000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF801E7F94u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801e7f94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801E7F94 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB4000000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x7F84)) as u64;
                n.r[13] = 0x3840000u64;
                n.r[13] = n.r[13] | 0x10u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x3820000u64;
                n.r[9] = n.r[9] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0x1030000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801E8014; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

