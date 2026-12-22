// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801EB140 {
            if v_pc < 0x801EA8B8 {
                if v_pc < 0x801EA454 {
                    if v_pc < 0x801EA1DC {
                        if v_pc >= 0x801EA008 && v_pc <= 0x801EA0A0 { f_801ea008(n); }
                        else                         if v_pc >= 0x801EA0A8 && v_pc <= 0x801EA108 { f_801ea0a8(n); }
                        else                         if v_pc >= 0x801EA13C && v_pc <= 0x801EA1D8 { f_801ea13c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EA1DC && v_pc <= 0x801EA268 { f_801ea1dc(n); }
                        else                         if v_pc >= 0x801EA278 && v_pc <= 0x801EA2FC { f_801ea278(n); }
                        else                         if v_pc >= 0x801EA314 && v_pc <= 0x801EA3A0 { f_801ea314(n); }
                        else                         if v_pc >= 0x801EA3B8 && v_pc <= 0x801EA44C { f_801ea3b8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EA65C {
                        if v_pc >= 0x801EA454 && v_pc <= 0x801EA4C8 { f_801ea454(n); }
                        else                         if v_pc >= 0x801EA4D4 && v_pc <= 0x801EA548 { f_801ea4d4(n); }
                        else                         if v_pc >= 0x801EA554 && v_pc <= 0x801EA5C8 { f_801ea554(n); }
                        else                         if v_pc >= 0x801EA5D4 && v_pc <= 0x801EA648 { f_801ea5d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EA65C && v_pc <= 0x801EA6F8 { f_801ea65c(n); }
                        else                         if v_pc >= 0x801EA6FC && v_pc <= 0x801EA74C { f_801ea6fc(n); }
                        else                         if v_pc >= 0x801EA78C && v_pc <= 0x801EA80C { f_801ea78c(n); }
                        else                         if v_pc >= 0x801EA824 && v_pc <= 0x801EA8A4 { f_801ea824(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801EAC80 {
                    if v_pc < 0x801EAA30 {
                        if v_pc >= 0x801EA8B8 && v_pc <= 0x801EA8CC { f_801ea8b8(n); }
                        else                         if v_pc >= 0x801EA93C && v_pc <= 0x801EA93C { f_801ea93c(n); }
                        else                         if v_pc >= 0x801EA9BC && v_pc <= 0x801EAA28 { f_801ea9bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EAA30 && v_pc <= 0x801EAA7C { f_801eaa30(n); }
                        else                         if v_pc >= 0x801EAAC4 && v_pc <= 0x801EAB5C { f_801eaac4(n); }
                        else                         if v_pc >= 0x801EAB6C && v_pc <= 0x801EABF0 { f_801eab6c(n); }
                        else                         if v_pc >= 0x801EAC00 && v_pc <= 0x801EAC74 { f_801eac00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EAEE0 {
                        if v_pc >= 0x801EAC80 && v_pc <= 0x801EAD00 { f_801eac80(n); }
                        else                         if v_pc >= 0x801EAD14 && v_pc <= 0x801EAD94 { f_801ead14(n); }
                        else                         if v_pc >= 0x801EADA8 && v_pc <= 0x801EAE28 { f_801eada8(n); }
                        else                         if v_pc >= 0x801EAE3C && v_pc <= 0x801EAE84 { f_801eae3c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EAEE0 && v_pc <= 0x801EAF64 { f_801eaee0(n); }
                        else                         if v_pc >= 0x801EAF8C && v_pc <= 0x801EB018 { f_801eaf8c(n); }
                        else                         if v_pc >= 0x801EB02C && v_pc <= 0x801EB09C { f_801eb02c(n); }
                        else                         if v_pc >= 0x801EB0A4 && v_pc <= 0x801EB12C { f_801eb0a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801EB8E4 {
                if v_pc < 0x801EB548 {
                    if v_pc < 0x801EB320 {
                        if v_pc >= 0x801EB140 && v_pc <= 0x801EB1A8 { f_801eb140(n); }
                        else                         if v_pc >= 0x801EB1C4 && v_pc <= 0x801EB258 { f_801eb1c4(n); }
                        else                         if v_pc >= 0x801EB26C && v_pc <= 0x801EB318 { f_801eb26c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EB320 && v_pc <= 0x801EB3A0 { f_801eb320(n); }
                        else                         if v_pc >= 0x801EB3B0 && v_pc <= 0x801EB43C { f_801eb3b0(n); }
                        else                         if v_pc >= 0x801EB444 && v_pc <= 0x801EB49C { f_801eb444(n); }
                        else                         if v_pc >= 0x801EB4AC && v_pc <= 0x801EB540 { f_801eb4ac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EB714 {
                        if v_pc >= 0x801EB548 && v_pc <= 0x801EB5C4 { f_801eb548(n); }
                        else                         if v_pc >= 0x801EB5D8 && v_pc <= 0x801EB60C { f_801eb5d8(n); }
                        else                         if v_pc >= 0x801EB61C && v_pc <= 0x801EB6A8 { f_801eb61c(n); }
                        else                         if v_pc >= 0x801EB6B4 && v_pc <= 0x801EB70C { f_801eb6b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EB714 && v_pc <= 0x801EB78C { f_801eb714(n); }
                        else                         if v_pc >= 0x801EB794 && v_pc <= 0x801EB7DC { f_801eb794(n); }
                        else                         if v_pc >= 0x801EB7E4 && v_pc <= 0x801EB7E4 { f_801eb7e4(n); }
                        else                         if v_pc >= 0x801EB864 && v_pc <= 0x801EB864 { f_801eb864(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801EBCD8 {
                    if v_pc < 0x801EBAA8 {
                        if v_pc >= 0x801EB8E4 && v_pc <= 0x801EB97C { f_801eb8e4(n); }
                        else                         if v_pc >= 0x801EB984 && v_pc <= 0x801EB98C { f_801eb984(n); }
                        else                         if v_pc >= 0x801EBA0C && v_pc <= 0x801EBA8C { f_801eba0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EBAA8 && v_pc <= 0x801EBB08 { f_801ebaa8(n); }
                        else                         if v_pc >= 0x801EBB1C && v_pc <= 0x801EBBB0 { f_801ebb1c(n); }
                        else                         if v_pc >= 0x801EBBC0 && v_pc <= 0x801EBC48 { f_801ebbc0(n); }
                        else                         if v_pc >= 0x801EBC50 && v_pc <= 0x801EBCD0 { f_801ebc50(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801EBEA4 {
                        if v_pc >= 0x801EBCD8 && v_pc <= 0x801EBD50 { f_801ebcd8(n); }
                        else                         if v_pc >= 0x801EBD5C && v_pc <= 0x801EBDDC { f_801ebd5c(n); }
                        else                         if v_pc >= 0x801EBDE4 && v_pc <= 0x801EBE14 { f_801ebde4(n); }
                        else                         if v_pc >= 0x801EBE24 && v_pc <= 0x801EBE24 { f_801ebe24(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801EBEA4 && v_pc <= 0x801EBF34 { f_801ebea4(n); }
                        else                         if v_pc >= 0x801EBF3C && v_pc <= 0x801EBF64 { f_801ebf3c(n); }
                        else                         if v_pc >= 0x801EBF6C && v_pc <= 0x801EBFEC { f_801ebf6c(n); }
                        else                         if v_pc >= 0x801EBFF4 && v_pc <= 0x801EBFF4 { f_801ebff4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801EA008 || nxt > 0x801EBFF4 { return; }
    }
}

pub fn f_801ea008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA008 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801EA00C;
            }
            0x801EA00C => {
                cyc += 32;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x54D8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5458)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xC7u64;
                n.div(n.r[13] as i32, n.r[9] as i32);
                n.r[12] = n.hi;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[25] = 0xFFu64;
                n.r[12] = 0xFFu64;
                n.r[11] = 0xFFu64;
                n.r[15] = 0x14u64;
                n.r[8] = 0x14u64;
                n.r[24] = 0x1u64;
                n.r[14] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[5] = n.r[17];
                n.r[6] = n.r[16];
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                cur_pc = 0x801EA088;
            }
            0x801EA088 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801EA094;
                } else {
                    cur_pc = 0x801EA090;
                }
            }
            0x801EA090 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801EA090); return;
            }
            0x801EA094 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA0AC; return;
                } else {
                    cur_pc = 0x801EA0A0;
                }
            }
            0x801EA0A0 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA0AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA0A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea0a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA0A8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x801EA0A8); return;
            }
            0x801EA0AC => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x593C)) as i16 as i64 as u64;
                n.r[9] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801EA0C8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801EA0C8 => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EA108 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.cycles = cyc; n.pc = 0x801EA13C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea13c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA13C => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[10] as u32, 0u64 as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x100u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801EA13C; return; }
                    cur_pc = 0x801EA13C;
                } else {
                    cur_pc = 0x801EA160;
                }
            }
            0x801EA160 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EA168u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EA268; return;
            }
            0x801EA168 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFEB58)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB54)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA180u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801EA180 => {
                cyc += 14;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[13] = 0x2u64;
                n.r[24] = n.r[5] | 0x7u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), n.r[13] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF801EA1B8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801EA1B8 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA220; return;
                } else {
                    cur_pc = 0x801EA1C4;
                }
            }
            0x801EA1C4 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801EA1D8;
                } else {
                    cur_pc = 0x801EA1D0;
                }
            }
            0x801EA1D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x14u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA1DC; return;
                } else {
                    cur_pc = 0x801EA1D8;
                }
            }
            0x801EA1D8 => {
                cyc += 2;
                n.r[16] = 0x15u64;
                n.cycles = cyc; n.pc = 0x801EA1DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea1dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA1DC => {
                cyc += 10;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[16] | n.r[10];
                n.r[11] = n.r[5] | n.r[1];
                n.r[5] = n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA204u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801EA204 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801EA218u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801EA218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801EA254;
                } else {
                    cur_pc = 0x801EA220;
                }
            }
            0x801EA220 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x801EA234;
                } else {
                    cur_pc = 0x801EA22C;
                }
            }
            0x801EA22C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x14u64;
                if b_taken {
                    cur_pc = 0x801EA238;
                } else {
                    cur_pc = 0x801EA234;
                }
            }
            0x801EA234 => {
                cyc += 2;
                n.r[16] = 0x15u64;
                cur_pc = 0x801EA238;
            }
            0x801EA238 => {
                cyc += 7;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[16] | n.r[14];
                n.r[31] = 0xFFFFFFFF801EA254u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801EA254 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EA268 => {
                cyc += 4;
                n.r[14] = 0x10000u64;
                n.r[14] = n.r[14] | 0x63Eu64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA278 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x801EA284;
            }
            0x801EA284 => {
                cyc += 12;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[15] = n.r[5] | 0x6u64;
                n.r[5] = n.r[15];
                n.r[24] = n.r[5] | n.r[1];
                n.r[5] = n.r[24];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA2B4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801EA2B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA2C8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801EA2C8 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA32C; return;
                } else {
                    cur_pc = 0x801EA2D4;
                }
            }
            0x801EA2D4 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA2F4u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B3F0; return;
            }
            0x801EA2F4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA314; return;
                } else {
                    cur_pc = 0x801EA2FC;
                }
            }
            0x801EA2FC => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x1u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA430; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA314; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea314(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA314 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x2u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA430; return;
                } else {
                    cur_pc = 0x801EA32C;
                }
            }
            0x801EA32C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x60000u64;
                n.r[1] = n.r[1] | 0xE382u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA420; return;
                } else {
                    cur_pc = 0x801EA340;
                }
            }
            0x801EA340 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3AC8)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EA394;
                } else {
                    cur_pc = 0x801EA358;
                }
            }
            0x801EA358 => {
                cyc += 10;
                n.r[5] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = n.r[5] | 0x3u64;
                n.r[5] = n.r[8];
                n.r[1] = 0x1000000u64;
                n.r[9] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF801EA380u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x801EA380 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA394u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801EA394 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA3B8; return;
                } else {
                    cur_pc = 0x801EA3A0;
                }
            }
            0x801EA3A0 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AC8)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA408; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA3B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea3b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA3B8 => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5520)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), 0u64 as u8);
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFEB78)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA400u64;
                n.r[6] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801EA400 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801EA430;
                } else {
                    cur_pc = 0x801EA408;
                }
            }
            0x801EA408 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801EA418u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EA108; return;
            }
            0x801EA418 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801EA430;
                } else {
                    cur_pc = 0x801EA420;
                }
            }
            0x801EA420 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801EA430u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EA108; return;
            }
            0x801EA430 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x5060)) as u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA454; return;
                } else {
                    cur_pc = 0x801EA44C;
                }
            }
            0x801EA44C => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA494; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA454; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA454 => {
                cyc += 16;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5520)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[7] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB84)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA494u64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x801EA494 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA284; return;
                } else {
                    cur_pc = 0x801EA4A8;
                }
            }
            0x801EA4A8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EA4B8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF801EA4C8u64;
                n.cycles = cyc; n.pc = 0x801EA278; return;
            }
            0x801EA4C8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54B0), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x801EA4D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA4D4 => {
                cyc += 30;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5520)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3F4C), n.r[25] as u32);
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x38)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = n.r[13] | 0x81u64;
                n.w16((n.r[12] as u32).wrapping_add(0x38), n.r[15] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFDFu64;
                n.r[11] = 0x7u64;
                cur_pc = 0x801EA548;
            }
            0x801EA548 => {
                cyc += 4;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EA554; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA554 => {
                cyc += 30;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x38)) as u64;
                n.r[12] = 0x4u64;
                n.r[25] = 0x50u64;
                n.r[10] = n.r[9] & n.r[1];
                n.w16((n.r[8] as u32).wrapping_add(0x38), n.r[10] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F40), n.r[11] as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x5060)) as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F3F), n.r[12] as u8);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801EA5C8;
            }
            0x801EA5C8 => {
                cyc += 3;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3F56), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA634; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA5D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea5d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA5D4 => {
                cyc += 25;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x38)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFF7Eu64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r[14] & n.r[1];
                n.w16((n.r[12] as u32).wrapping_add(0x38), n.r[9] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x54B0)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x8u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F40), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54B0), n.r[11] as u8);
                cur_pc = 0x801EA634;
            }
            0x801EA634 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA4D4; return;
                } else {
                    cur_pc = 0x801EA648;
                }
            }
            0x801EA648 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x54B0)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA688; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA65C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea65c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA65C => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[12] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x46F8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[25] as u32).wrapping_add(0xB8), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801EA6B0;
                } else {
                    cur_pc = 0x801EA688;
                }
            }
            0x801EA688 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEB98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[13] as u32).wrapping_add(0xB4), n.r[8] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4710)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0xB8), n.r[11] as u32);
                cur_pc = 0x801EA6B0;
            }
            0x801EA6B0 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[24] = 0x2u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[14] as u32).wrapping_add(0xC1), n.r[24] as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFBFFu64;
                n.r[10] = n.r[12] & n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0x120), n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EA6E8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF801EA6F8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x801EA278; return;
            }
            0x801EA6F8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801EA6FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea6fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA6FC => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x5060)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x40u64;
                let b_taken = n.r[16] == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3F56), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA824; return;
                } else {
                    cur_pc = 0x801EA730;
                }
            }
            0x801EA730 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x801EA74C;
                } else {
                    cur_pc = 0x801EA73C;
                }
            }
            0x801EA73C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA824; return;
                } else {
                    cur_pc = 0x801EA744;
                }
            }
            0x801EA744 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA8B8; return;
                } else {
                    cur_pc = 0x801EA74C;
                }
            }
            0x801EA74C => {
                cyc += 16;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5520)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[7] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEBA4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EA78Cu64;
                n.r[6] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea78c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA78C => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x38)) as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = n.r[25] | 0x81u64;
                n.w16((n.r[24] as u32).wrapping_add(0x38), n.r[9] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFDFu64;
                n.r[14] = 0x7u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x38)) as u64;
                n.r[24] = 0x4u64;
                n.r[15] = n.r[13] & n.r[1];
                n.w16((n.r[12] as u32).wrapping_add(0x38), n.r[15] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F40), n.r[14] as u8);
                cur_pc = 0x801EA80C;
            }
            0x801EA80C => {
                cyc += 6;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F3F), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA8B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EA824; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA824 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x8u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F40), n.r[11] as u8);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x38)) as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[24] = n.r[10] | 0x20u64;
                n.w16((n.r[9] as u32).wrapping_add(0x38), n.r[24] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFF7Eu64;
                n.r[14] = 0x8u64;
                n.r[13] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0x38)) as u64;
                n.r[25] = n.r[12] & n.r[1];
                n.w16((n.r[15] as u32).wrapping_add(0x38), n.r[25] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801EA8A4;
            }
            0x801EA8A4 => {
                cyc += 6;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3F40), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x801EA8B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea8b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA8B8 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EA6FC; return;
                } else {
                    cur_pc = 0x801EA8CC;
                }
            }
            0x801EA8CC => {
                cyc += 28;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEBB4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[11] as u32).wrapping_add(0xB4), n.r[13] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4730)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xB8), n.r[12] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[10] as u32).wrapping_add(0xC1), n.r[15] as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r[24] | 0x400u64;
                n.w32((n.r[14] as u32).wrapping_add(0x120), n.r[9] as u32);
                n.r[8] = 0x6u64;
                n.w16((n.r[13] as u32).wrapping_add(0x130), n.r[8] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea93c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA93C => {
                cyc += 33;
                n.r[14] = 0x7FFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B2), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0x7FFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B4), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5918), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B8), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BA), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54BC), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BE), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0x1u64;
                n.r[7] = n.r[7] & 0xFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0x54C0), n.r[25] as u16);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[8] as u32).wrapping_add(0xCA), n.r[7] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xCC), n.r[7] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54CC), n.r[7] as u32);
                n.r[10] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EA9BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ea9bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EA9BC => {
                cyc += 27;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54C8), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5928), n.r[12] as u32);
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.w8(n.r[12] as u32, 0u64 as u8);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5928)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[14] as u32).wrapping_add(0xD0), n.r[13] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x54C8)) as i32 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[6] = n.r[6] & 0xFFu64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[24] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAA30; return;
                } else {
                    cur_pc = 0x801EAA28;
                }
            }
            0x801EAA28 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EAA30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eaa30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAA30 => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x54C4), n.r[8] as u32);
                n.w16((n.r[9] as u32).wrapping_add(0xC6), n.r[8] as u16);
                n.w32((n.r[10] as u32).wrapping_add(0xEC), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0xF0), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5924), n.r[6] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54D0), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x591A), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5920), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[1] as u32).wrapping_add(0x592C), 0u64 as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801EAA7C => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[4] as u32);
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[31] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[16] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x68));
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xCC), 0u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x5928)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EAAC4u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eaac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAAC4 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0xC28)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x300u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[2] as u32);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801EAB10;
                } else {
                    cur_pc = 0x801EAAE8;
                }
            }
            0x801EAAE8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC2A)) as u64;
                n.r[12] = n.r[11] & 0x300u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x801EAB10;
                } else {
                    cur_pc = 0x801EAAFC;
                }
            }
            0x801EAAFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xCu64;
                n.r[31] = 0xFFFFFFFF801EAB10u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EAB10 => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x546C), n.r[13] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.w16((n.r[1] as u32).wrapping_add(0x591A), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x801EAB3C;
                } else {
                    cur_pc = 0x801EAB34;
                }
            }
            0x801EAB34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    cur_pc = 0x801EAB48;
                } else {
                    cur_pc = 0x801EAB3C;
                }
            }
            0x801EAB3C => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801EAB48;
            }
            0x801EAB48 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801EAB5C;
                } else {
                    cur_pc = 0x801EAB54;
                }
            }
            0x801EAB54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x591A), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAB9C; return;
                } else {
                    cur_pc = 0x801EAB5C;
                }
            }
            0x801EAB5C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAB74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EAB6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eab6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAB6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    cur_pc = 0x801EAB80;
                } else {
                    cur_pc = 0x801EAB74;
                }
            }
            0x801EAB74 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801EAB80;
            }
            0x801EAB80 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.multu(n.r[24] as u32, n.r[16] as u32);
                n.r[25] = n.lo;
                n.w16((n.r[1] as u32).wrapping_add(0x591A), n.r[25] as u16);
                cur_pc = 0x801EAB9C;
            }
            0x801EAB9C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801EABF0;
                } else {
                    cur_pc = 0x801EABAC;
                }
            }
            0x801EABAC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x546C)) as i16 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x801EABCC;
                } else {
                    cur_pc = 0x801EABBC;
                }
            }
            0x801EABBC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5918), n.r[10] as u16);
                cur_pc = 0x801EABCC;
            }
            0x801EABCC => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x54B4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B4), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EACDC; return;
                } else {
                    cur_pc = 0x801EABF0;
                }
            }
            0x801EABF0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x546C)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EACAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EAC00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eac00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAC00 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x5918)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EACAC; return;
                } else {
                    cur_pc = 0x801EAC18;
                }
            }
            0x801EAC18 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    cur_pc = 0x801EAC28;
                } else {
                    cur_pc = 0x801EAC20;
                }
            }
            0x801EAC20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801EAC2C;
                } else {
                    cur_pc = 0x801EAC28;
                }
            }
            0x801EAC28 => {
                cyc += 2;
                n.r[16] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x801EAC2C;
            }
            0x801EAC2C => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x801EAC60;
                } else {
                    cur_pc = 0x801EAC4C;
                }
            }
            0x801EAC4C => {
                cyc += 6;
                n.r[11] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x21)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), n.r[14] as u16);
                cur_pc = 0x801EAC60;
            }
            0x801EAC60 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (33i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAC80; return;
                } else {
                    cur_pc = 0x801EAC74;
                }
            }
            0x801EAC74 => {
                cyc += 4;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFDF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x801EAC80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eac80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAC80 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[10] = 0x7FFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B2), n.r[12] as u16);
                cur_pc = 0x801EACAC;
            }
            0x801EACAC => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x54B2)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x54B4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 4) as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xEA), n.r[13] as u16);
                n.w16((n.r[1] as u32).wrapping_add(0x54B4), n.r[15] as u16);
                cur_pc = 0x801EACDC;
            }
            0x801EACDC => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x54B4)) as i16 as i64 as u64;
                n.r[8] = 0x83E0u64;
                n.r[1] = 0x7C2u64;
                n.r[12] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                cur_pc = 0x801EACF4;
            }
            0x801EACF4 => {
                cyc += 4;
                n.r[11] = n.lo;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), n.r[11] as u16);
                cur_pc = 0x801EAD00;
            }
            0x801EAD00 => {
                cyc += 5;
                n.r[13] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[1] = 0x21u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAD18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EAD14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ead14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAD14 => {
                cyc += 2;
                n.w16((n.r[1] as u32).wrapping_add(0x54B6), 0u64 as u16);
                cur_pc = 0x801EAD18;
            }
            0x801EAD18 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x591A)) as i16 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801EAD54;
                } else {
                    cur_pc = 0x801EAD28;
                }
            }
            0x801EAD28 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[15] = 0x7FFFu64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B2), n.r[8] as u16);
                cur_pc = 0x801EAD54;
            }
            0x801EAD54 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x54D0)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801EAD7C;
                } else {
                    cur_pc = 0x801EAD64;
                }
            }
            0x801EAD64 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54B8), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54D0), 0u64 as u8);
                cur_pc = 0x801EAD7C;
            }
            0x801EAD7C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x54B8)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                let b_taken = n.r[11] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EADA8; return;
                } else {
                    cur_pc = 0x801EAD94;
                }
            }
            0x801EAD94 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x90u64;
                n.r[31] = 0xFFFFFFFF801EADA8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eada8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EADA8 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), 0u32);
                n.w16((n.r[1] as u32).wrapping_add(0x54B8), n.r[14] as u16);
                cur_pc = 0x801EADBC;
            }
            0x801EADBC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), 0u32);
                cur_pc = 0x801EADC0;
            }
            0x801EADC0 => {
                cyc += 27;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54B4)) as i16 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFA000)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x7FFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBE), n.r[8] as u16);
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[11] as u16);
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x7FFF)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[9] as u16);
                n.r[4] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x801EAE28;
            }
            0x801EAE28 => {
                cyc += 5;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[25] as u16);
                n.r[11] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[12] as u16);
                n.r[31] = 0xFFFFFFFF801EAE3Cu64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D9830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eae3c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAE3C => {
                cyc += 18;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[1] = 0x405E0000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_w(33, 6, 4);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x40E00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(2, 10, 6, 8);
                n.r[1] = 0x401C0000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0xBC)) as i16 as i64 as u64;
                n.fpu_d(3, 18, 10, 16);
                n.fpu_d(1, 6, 18, 4);
                n.fpu_d(13, 8, 6, 0);
                n.r[31] = 0xFFFFFFFF801EAE84u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xE4));
                n.cycles = cyc; n.pc = 0x802D98A0; return;
            }
            0x801EAE84 => {
                cyc += 23;
                n.fpu_mtc1(10, n.r[2] as u32);
                n.r[1] = 0x40580000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(33, 16, 10);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0x40E00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(2, 4, 16, 18);
                n.r[1] = 0x40240000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8350)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.fpu_d(3, 8, 4, 6);
                n.fpu_d(1, 16, 8, 10);
                n.fpu_d(13, 18, 16, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xE0));
                n.r[15] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAEFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EAEE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eaee0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAEE0 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7CEC)) as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[8] as u32, n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x801EAF28;
                } else {
                    cur_pc = 0x801EAEFC;
                }
            }
            0x801EAEFC => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8350)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7D04)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[14] as u8);
                cur_pc = 0x801EAF28;
            }
            0x801EAF28 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x54BA)) as i16 as i64 as u64;
                n.r[9] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[9] == n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB118; return;
                } else {
                    cur_pc = 0x801EAF44;
                }
            }
            0x801EAF44 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB018; return;
                } else {
                    cur_pc = 0x801EAF50;
                }
            }
            0x801EAF50 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EAF8C; return;
                } else {
                    cur_pc = 0x801EAF64;
                }
            }
            0x801EAF64 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[14] = 0x18u64;
                n.r[24] = 0x14u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xF7), n.r[9] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB118; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EAF8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eaf8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EAF8C => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[25] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[8] = 0x18u64;
                n.r[12] = 0x14u64;
                n.r[10] = 0x1u64;
                n.r[9] = 0xC8u64;
                n.r[11] = 0xC8u64;
                n.r[13] = 0xC8u64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801EB010u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801EB010 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB118; return;
                } else {
                    cur_pc = 0x801EB018;
                }
            }
            0x801EB018 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x54B6)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB0A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB02C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb02c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB02C => {
                cyc += 24;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0x30u64;
                n.r[24] = 0x28u64;
                n.r[15] = 0x1u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0xFFFFFFF5)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[14] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB094;
                } else {
                    cur_pc = 0x801EB08C;
                }
            }
            0x801EB08C => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB094;
            }
            0x801EB094 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB09Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801EB09C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB118; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB0A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB0A4 => {
                cyc += 25;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0x18u64;
                n.r[13] = 0x14u64;
                n.r[24] = 0x1u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[25] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB110;
                } else {
                    cur_pc = 0x801EB108;
                }
            }
            0x801EB108 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB110;
            }
            0x801EB110 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB118u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801EB118 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (33i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EADC0; return;
                } else {
                    cur_pc = 0x801EB12C;
                }
            }
            0x801EB12C => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EADBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB140; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB140 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x54BA)) as i16 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                let b_taken = n.r[9] == n.r[11];
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB258; return;
                } else {
                    cur_pc = 0x801EB154;
                }
            }
            0x801EB154 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB258; return;
                } else {
                    cur_pc = 0x801EB15C;
                }
            }
            0x801EB15C => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.divu(n.r[13] as u32, n.r[1] as u32);
                n.r[24] = n.hi;
                n.r[1] = if n.r[24] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB18C;
                } else {
                    cur_pc = 0x801EB17C;
                }
            }
            0x801EB17C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xBB), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x801EB1A8;
                } else {
                    cur_pc = 0x801EB18C;
                }
            }
            0x801EB18C => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[1] = 0x3u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                n.w8((n.r[29] as u32).wrapping_add(0xBB), n.r[14] as u8);
                cur_pc = 0x801EB1A8;
            }
            0x801EB1A8 => {
                cyc += 7;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[8] as u8);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EB1C4u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259BD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb1c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB1C4 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[10] = n.r8(n.r[12] as u32) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[9] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[6] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[24] = n.r8((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x5)) as u64;
                cur_pc = 0x801EB244;
            }
            0x801EB244 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801EB258u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801EB258 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB308; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB26C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb26c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB26C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[10] = n.r[8] & 0x1000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB308;
                } else {
                    cur_pc = 0x801EB280;
                }
            }
            0x801EB280 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0xC2A)) as u64;
                n.r[11] = n.r[9] & 0x1000u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801EB308;
                } else {
                    cur_pc = 0x801EB294;
                }
            }
            0x801EB294 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB29Cu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801EB29C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x801EB308;
                } else {
                    cur_pc = 0x801EB2A4;
                }
            }
            0x801EB2A4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x54BC)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB2F4;
                } else {
                    cur_pc = 0x801EB2B4;
                }
            }
            0x801EB2B4 => {
                cyc += 14;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x1000000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x1u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF801EB2ECu64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x801EB2EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801EB308;
                } else {
                    cur_pc = 0x801EB2F4;
                }
            }
            0x801EB2F4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x2Bu64;
                n.r[31] = 0xFFFFFFFF801EB308u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EB308 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80210000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x54BE)) as i16 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB328; return;
                } else {
                    cur_pc = 0x801EB318;
                }
            }
            0x801EB318 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB7E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB320; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB320 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB328;
                }
            }
            0x801EB328 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB33C;
                }
            }
            0x801EB33C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[10] = n.r[8] & 0xC000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB350;
                }
            }
            0x801EB350 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0xC2A)) as u64;
                n.r[11] = n.r[9] & 0xC000u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB364;
                }
            }
            0x801EB364 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB36Cu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801EB36C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB374;
                }
            }
            0x801EB374 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC28)) as u64;
                n.r[12] = n.r[24] & 0x4000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB390;
                } else {
                    cur_pc = 0x801EB388;
                }
            }
            0x801EB388 => {
                cyc += 3;
                n.r[13] = 0x7Fu64;
                n.w8((n.r[29] as u32).wrapping_add(0xF7), n.r[13] as u8);
                cur_pc = 0x801EB390;
            }
            0x801EB390 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                n.r[1] = 0x7Fu64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB5A8; return;
                } else {
                    cur_pc = 0x801EB3A0;
                }
            }
            0x801EB3A0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x54BC)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB3B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb3b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB3B0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC28)) as u64;
                n.r[8] = n.r[14] & 0x4000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB428;
                } else {
                    cur_pc = 0x801EB3C4;
                }
            }
            0x801EB3C4 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x801EB3EC;
                } else {
                    cur_pc = 0x801EB3D4;
                }
            }
            0x801EB3D4 => {
                cyc += 4;
                n.r[4] = 0x4000000u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801EB3E4u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x801EB3E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801EB404;
                } else {
                    cur_pc = 0x801EB3EC;
                }
            }
            0x801EB3EC => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x200000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                cur_pc = 0x801EB404;
            }
            0x801EB404 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF801EB418u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EB418 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB420u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x801EB420 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB428;
                }
            }
            0x801EB428 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x2Bu64;
                n.r[31] = 0xFFFFFFFF801EB43Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EB43C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB444; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB444 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x54BC)) as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5928)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r[11] & 0xFFu64;
                n.w8((n.r[1] as u32).wrapping_add(0x54BC), n.r[11] as u8);
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xE4u64;
                n.r[31] = 0xFFFFFFFF801EB480u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EB480 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54C0), 0u64 as u16);
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as u64;
                n.fpu_mtc1(4, n.r[8] as u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 6, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB4AC; return;
                } else {
                    cur_pc = 0x801EB49C;
                }
            }
            0x801EB49C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 8);
                n.cycles = cyc; n.pc = 0x801EB4AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb4ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB4AC => {
                cyc += 29;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x54CC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x5464));
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5468));
                n.r[1] = 0x5u64;
                n.r[25] = n.fpu_mfc1(18);
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[11] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[11] as u32);
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x54C4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 4);
                n.fpu_mtc1(16, n.r[12] as u32);
                cur_pc = 0x801EB51C;
            }
            0x801EB51C => {
                cyc += 4;
                n.r[8] = n.lo;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5450));
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[10] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB534;
                } else {
                    cur_pc = 0x801EB52C;
                }
            }
            0x801EB52C => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB534;
            }
            0x801EB534 => {
                cyc += 3;
                n.r[24] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[25] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB548; return;
                } else {
                    cur_pc = 0x801EB540;
                }
            }
            0x801EB540 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EB548; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB548 => {
                cyc += 11;
                n.r[9] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_w(32, 18, 16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5454));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x545C));
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[13] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB57C;
                } else {
                    cur_pc = 0x801EB574;
                }
            }
            0x801EB574 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB57C;
            }
            0x801EB57C => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[15] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB58C;
                } else {
                    cur_pc = 0x801EB584;
                }
            }
            0x801EB584 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB58C;
            }
            0x801EB58C => {
                cyc += 7;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 8, 4);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5460));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB5A8;
                }
            }
            0x801EB5A8 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x5924)) as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x54BC)) as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB7C8; return;
                } else {
                    cur_pc = 0x801EB5C4;
                }
            }
            0x801EB5C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x91u64;
                n.r[31] = 0xFFFFFFFF801EB5D8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb5d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB5D8 => {
                cyc += 13;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BE), n.r[14] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54C0), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BA), n.r[12] as u16);
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                let b_taken = (n.r[11] as i64) >= 0;
                n.fpu_w(32, 10, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB61C; return;
                } else {
                    cur_pc = 0x801EB60C;
                }
            }
            0x801EB60C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                n.cycles = cyc; n.pc = 0x801EB61C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb61c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB61C => {
                cyc += 29;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x54CC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5464));
                n.fpu_mtc1(18, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x54C4)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 4, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5468));
                n.r[1] = 0x5u64;
                n.r[10] = n.fpu_mfc1(8);
                n.fpu_mtc1(8, n.r[14] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[25] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                cur_pc = 0x801EB68C;
            }
            0x801EB68C => {
                cyc += 5;
                n.fpu_w(32, 16, 6);
                n.r[11] = n.lo;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5450));
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[13] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB6A8;
                } else {
                    cur_pc = 0x801EB6A0;
                }
            }
            0x801EB6A0 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB6A8;
            }
            0x801EB6A8 => {
                cyc += 3;
                n.r[15] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[10] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB6BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB6B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb6b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB6B4 => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB6BC;
            }
            0x801EB6BC => {
                cyc += 16;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[25] as u32);
                n.fpu_mtc1(10, n.r[9] as u32);
                n.fpu_w(32, 6, 8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 10);
                n.r[13] = n.lo;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x5454));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x545C));
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[15] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EB704;
                } else {
                    cur_pc = 0x801EB6FC;
                }
            }
            0x801EB6FC => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EB704;
            }
            0x801EB704 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[10] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB714; return;
                } else {
                    cur_pc = 0x801EB70C;
                }
            }
            0x801EB70C => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EB714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB714 => {
                cyc += 31;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[9] as u32);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 8, 18);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5460));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 16, 6);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5460));
                n.r[1] = 0x43200000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 16, 6);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(1, 8, 10, 18);
                n.fpu_s(1, 10, 8, 16);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x594C));
                n.r[15] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[10] as u32);
                cur_pc = 0x801EB78C;
            }
            0x801EB78C => {
                cyc += 3;
                n.fpu_w(32, 6, 18);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x5950));
                n.cycles = cyc; n.pc = 0x801EB794; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb794(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB794 => {
                cyc += 13;
                n.r[1] = 0x42400000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5440));
                n.r[1] = 0x42200000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5444));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5448));
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x544C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EB7C8;
                }
            }
            0x801EB7C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x2Bu64;
                n.r[31] = 0xFFFFFFFF801EB7DCu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801EB7DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EB7E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb7e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB7E4 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x594C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1318));
                n.fpu_s(1, 6, 10, 18);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 10, 18, 0);
                n.fpu_s(33, 8, 6, 0);
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x54BA)) as i16 as i64 as u64;
                n.fpu_d(2, 4, 8, 16);
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.fpu_d(0, 6, 10, 4);
                n.fpu_d(32, 8, 6, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5950));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x1310));
                n.fpu_s(1, 10, 16, 18);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 16, 18, 0);
                n.fpu_s(33, 4, 10, 0);
                n.cycles = cyc; n.pc = 0x801EB864; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb864(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB864 => {
                cyc += 33;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_d(0, 10, 16, 8);
                n.fpu_d(32, 4, 10, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5448));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5440));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1308));
                n.fpu_s(1, 16, 6, 18);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 6, 18, 0);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_d(2, 4, 8, 10);
                n.fpu_d(0, 16, 6, 4);
                n.fpu_d(32, 8, 16, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5440));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x544C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5444));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1300));
                n.fpu_s(1, 6, 10, 18);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 10, 18, 0);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_d(2, 8, 4, 16);
                n.fpu_d(0, 6, 10, 8);
                n.fpu_d(32, 4, 6, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5444));
                n.cycles = cyc; n.pc = 0x801EB8E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb8e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB8E4 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8(n.r[9] as u32, n.r[24] as u8);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0x40800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5948));
                n.fpu_s(1, 10, 16, 18);
                n.r[1] = 0x40800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(13, 8, 10, 0);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5440));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(0, 16, 6, 4);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5444));
                n.r[12] = n.fpu_mfc1(8);
                n.fpu_s(13, 8, 10, 0);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[8] = n.fpu_mfc1(8);
                n.r[24] = 0x1u64;
                n.fpu_s(13, 4, 6, 0);
                n.r[13] = n.fpu_mfc1(18);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[10] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                cur_pc = 0x801EB964;
            }
            0x801EB964 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[14] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EB984; return;
                } else {
                    cur_pc = 0x801EB97C;
                }
            }
            0x801EB97C => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EB984; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eb984(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EB984 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EB98Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x801EB98C => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(13, 18, 16, 0);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5440));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5444));
                n.r[11] = n.fpu_mfc1(18);
                n.fpu_s(13, 8, 10, 0);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.fpu_s(13, 4, 6, 0);
                n.r[25] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.fpu_s(13, 18, 16, 0);
                n.r[15] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[24] = n.fpu_mfc1(18);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[12] = n.r8(n.r[14] as u32) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801EBA0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801eba0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBA0C => {
                cyc += 14;
                n.r[13] = n.r8((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.r[8] = n.r8((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[10] = n.r8((n.r[14] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF801EBA44u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801EBA44 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x594C));
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(1, 6, 10, 8);
                n.fpu_s(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801EBA74;
                } else {
                    cur_pc = 0x801EBA6C;
                }
            }
            0x801EBA6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 6, 0);
                if b_taken {
                    cur_pc = 0x801EBA8C;
                } else {
                    cur_pc = 0x801EBA74;
                }
            }
            0x801EBA74 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5944));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x594C));
                n.fpu_s(1, 20, 16, 18);
                n.fpu_s(7, 20, 20, 0);
                cur_pc = 0x801EBA8C;
            }
            0x801EBA8C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x12F8));
                n.fpu_s(33, 10, 20, 0);
                n.fpu_d(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EBAA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebaa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBAA8 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5950));
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 16, 4, 6);
                n.fpu_s(60, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801EBAD4;
                } else {
                    cur_pc = 0x801EBACC;
                }
            }
            0x801EBACC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 22, 16, 0);
                if b_taken {
                    cur_pc = 0x801EBAEC;
                } else {
                    cur_pc = 0x801EBAD4;
                }
            }
            0x801EBAD4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5948));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5950));
                n.fpu_s(1, 22, 10, 8);
                n.fpu_s(7, 22, 22, 0);
                cur_pc = 0x801EBAEC;
            }
            0x801EBAEC => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x12F0));
                n.fpu_s(33, 4, 22, 0);
                n.fpu_d(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBB84; return;
                } else {
                    cur_pc = 0x801EBB08;
                }
            }
            0x801EBB08 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801EBB1Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebb1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBB1C => {
                cyc += 27;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BE), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x54BC)) as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5928)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x54C0), 0u64 as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8498)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[24] as u32) as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.w8(n.r[13] as u32, n.r[9] as u8);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x54BC)) as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5928)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x54BC), n.r[15] as u8);
                n.r[10] = n.r[15] & 0xFFu64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0x54BA), n.r[24] as u16);
                cur_pc = 0x801EBB84;
            }
            0x801EBB84 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EBB90u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259BD4; return;
            }
            0x801EBB90 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5920)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.w32((n.r[1] as u32).wrapping_add(0x5940), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBBC0; return;
                } else {
                    cur_pc = 0x801EBBB0;
                }
            }
            0x801EBBB0 => {
                cyc += 5;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5940), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801EBBC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebbc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBBC0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) < 0;
                n.r[1] = if (n.r[15] as i64) < (16i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x801EBBD8;
                } else {
                    cur_pc = 0x801EBBD0;
                }
            }
            0x801EBBD0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801EBC04;
                } else {
                    cur_pc = 0x801EBBD8;
                }
            }
            0x801EBBD8 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5920)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5940), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[12] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5920), n.r[12] as u32);
                cur_pc = 0x801EBC04;
            }
            0x801EBC04 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801EBC48;
                } else {
                    cur_pc = 0x801EBC18;
                }
            }
            0x801EBC18 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x592C)) as i16 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801EBC38;
                } else {
                    cur_pc = 0x801EBC30;
                }
            }
            0x801EBC30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[13];
                if b_taken {
                    cur_pc = 0x801EBC3C;
                } else {
                    cur_pc = 0x801EBC38;
                }
            }
            0x801EBC38 => {
                cyc += 2;
                n.r[16] = 0xFFu64;
                cur_pc = 0x801EBC3C;
            }
            0x801EBC3C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x592C), n.r[16] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBC50; return;
                } else {
                    cur_pc = 0x801EBC48;
                }
            }
            0x801EBC48 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x592C), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x801EBC50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebc50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBC50 => {
                cyc += 20;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[15] as u32);
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as u64;
                n.r[11] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x54C8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x54C4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[7] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[13] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EBCA8;
                } else {
                    cur_pc = 0x801EBCA0;
                }
            }
            0x801EBCA0 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EBCA8;
            }
            0x801EBCA8 => {
                cyc += 10;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x6)) as u64;
                n.r[1] = 0x3u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[24] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBCD8; return;
                } else {
                    cur_pc = 0x801EBCD0;
                }
            }
            0x801EBCD0 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EBCD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebcd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBCD8 => {
                cyc += 31;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x98)) as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x592C)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x99)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x9A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x9E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x98)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x99)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x9A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x9C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x9D)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x9E)) as u64;
                cur_pc = 0x801EBD50;
            }
            0x801EBD50 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801EBD5Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebd5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBD5C => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as u64;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x54C8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x54C4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[8] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EBDAC;
                } else {
                    cur_pc = 0x801EBDA4;
                }
            }
            0x801EBDA4 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EBDAC;
            }
            0x801EBDAC => {
                cyc += 12;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[1] = 0x3u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x592C)) as i16 as i64 as u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[9] = n.lo;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[13] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBDE4; return;
                } else {
                    cur_pc = 0x801EBDDC;
                }
            }
            0x801EBDDC => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EBDE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebde4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBDE4 => {
                cyc += 8;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[10] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801EBE0C;
                } else {
                    cur_pc = 0x801EBE04;
                }
            }
            0x801EBE04 => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801EBE0C;
            }
            0x801EBE0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EBE14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x801EBE14 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801EBE24u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebe24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBE24 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[11] = 0x4700000u64;
                n.r[11] = n.r[11] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[24] = 0x280000u64;
                n.r[24] = n.r[24] | 0x323Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.r[12] = 0x280000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x3C46u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EBEA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBEA4 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[13] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0xA14u64;
                n.r[5] = 0x2u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[10] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x8)) as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                cur_pc = 0x801EBF24;
            }
            0x801EBF24 => {
                cyc += 4;
                n.r[7] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[8] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBF3C; return;
                } else {
                    cur_pc = 0x801EBF34;
                }
            }
            0x801EBF34 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EBF3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebf3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBF3C => {
                cyc += 10;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as u64;
                n.r[1] = 0x3u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[15] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EBF6C; return;
                } else {
                    cur_pc = 0x801EBF64;
                }
            }
            0x801EBF64 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801EBF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebf6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBF6C => {
                cyc += 31;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[12] = n.r8(n.r[13] as u32) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x592C)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[24] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[24] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                cur_pc = 0x801EBFE4;
            }
            0x801EBFE4 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                cur_pc = 0x801EBFEC;
            }
            0x801EBFEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801EBFF4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801ebff4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801EBFF4 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as u64;
                n.r[14] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5940)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[7] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[24] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EC034; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801EC02C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

