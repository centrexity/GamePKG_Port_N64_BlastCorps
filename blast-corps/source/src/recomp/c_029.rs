// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80220EC0 {
            if v_pc < 0x802207B8 {
                if v_pc < 0x802203A4 {
                    if v_pc < 0x802201D0 {
                        if v_pc >= 0x80220008 && v_pc <= 0x80220050 { f_80220008(n); }
                        else                         if v_pc >= 0x802200A0 && v_pc <= 0x8022011C { f_802200a0(n); }
                        else                         if v_pc >= 0x80220144 && v_pc <= 0x80220198 { f_80220144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802201D0 && v_pc <= 0x80220250 { f_802201d0(n); }
                        else                         if v_pc >= 0x80220254 && v_pc <= 0x802202DC { f_80220254(n); }
                        else                         if v_pc >= 0x802202F0 && v_pc <= 0x80220360 { f_802202f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80220528 {
                        if v_pc >= 0x802203A4 && v_pc <= 0x8022042C { f_802203a4(n); }
                        else                         if v_pc >= 0x8022043C && v_pc <= 0x802204B8 { f_8022043c(n); }
                        else                         if v_pc >= 0x802204CC && v_pc <= 0x80220518 { f_802204cc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80220528 && v_pc <= 0x8022058C { f_80220528(n); }
                        else                         if v_pc >= 0x802205C0 && v_pc <= 0x80220638 { f_802205c0(n); }
                        else                         if v_pc >= 0x8022066C && v_pc <= 0x80220700 { f_8022066c(n); }
                        else                         if v_pc >= 0x80220714 && v_pc <= 0x802207A8 { f_80220714(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80220B00 {
                    if v_pc < 0x80220900 {
                        if v_pc >= 0x802207B8 && v_pc <= 0x802207E0 { f_802207b8(n); }
                        else                         if v_pc >= 0x80220838 && v_pc <= 0x80220860 { f_80220838(n); }
                        else                         if v_pc >= 0x8022086C && v_pc <= 0x802208EC { f_8022086c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80220900 && v_pc <= 0x8022094C { f_80220900(n); }
                        else                         if v_pc >= 0x80220998 && v_pc <= 0x802209DC { f_80220998(n); }
                        else                         if v_pc >= 0x802209FC && v_pc <= 0x80220A8C { f_802209fc(n); }
                        else                         if v_pc >= 0x80220A94 && v_pc <= 0x80220AF8 { f_80220a94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80220C7C {
                        if v_pc >= 0x80220B00 && v_pc <= 0x80220B7C { f_80220b00(n); }
                        else                         if v_pc >= 0x80220B80 && v_pc <= 0x80220BD4 { f_80220b80(n); }
                        else                         if v_pc >= 0x80220BFC && v_pc <= 0x80220C70 { f_80220bfc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80220C7C && v_pc <= 0x80220CE4 { f_80220c7c(n); }
                        else                         if v_pc >= 0x80220CEC && v_pc <= 0x80220CEC { f_80220cec(n); }
                        else                         if v_pc >= 0x80220D6C && v_pc <= 0x80220DFC { f_80220d6c(n); }
                        else                         if v_pc >= 0x80220E18 && v_pc <= 0x80220EB8 { f_80220e18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80221778 {
                if v_pc < 0x8022131C {
                    if v_pc < 0x802210A4 {
                        if v_pc >= 0x80220EC0 && v_pc <= 0x80220F60 { f_80220ec0(n); }
                        else                         if v_pc >= 0x80220F70 && v_pc <= 0x80220FFC { f_80220f70(n); }
                        else                         if v_pc >= 0x80221000 && v_pc <= 0x80221094 { f_80221000(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802210A4 && v_pc <= 0x80221104 { f_802210a4(n); }
                        else                         if v_pc >= 0x80221140 && v_pc <= 0x8022118C { f_80221140(n); }
                        else                         if v_pc >= 0x802211D8 && v_pc <= 0x80221280 { f_802211d8(n); }
                        else                         if v_pc >= 0x8022128C && v_pc <= 0x80221314 { f_8022128c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802214D4 {
                        if v_pc >= 0x8022131C && v_pc <= 0x80221394 { f_8022131c(n); }
                        else                         if v_pc >= 0x802213A4 && v_pc <= 0x80221420 { f_802213a4(n); }
                        else                         if v_pc >= 0x80221428 && v_pc <= 0x802214C8 { f_80221428(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802214D4 && v_pc <= 0x80221580 { f_802214d4(n); }
                        else                         if v_pc >= 0x80221588 && v_pc <= 0x80221620 { f_80221588(n); }
                        else                         if v_pc >= 0x80221634 && v_pc <= 0x802216C0 { f_80221634(n); }
                        else                         if v_pc >= 0x802216E0 && v_pc <= 0x80221764 { f_802216e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80221BF8 {
                    if v_pc < 0x8022194C {
                        if v_pc >= 0x80221778 && v_pc <= 0x802217F8 { f_80221778(n); }
                        else                         if v_pc >= 0x80221818 && v_pc <= 0x802218A8 { f_80221818(n); }
                        else                         if v_pc >= 0x802218B8 && v_pc <= 0x80221938 { f_802218b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8022194C && v_pc <= 0x802219A0 { f_8022194c(n); }
                        else                         if v_pc >= 0x80221A00 && v_pc <= 0x80221AB0 { f_80221a00(n); }
                        else                         if v_pc >= 0x80221AB4 && v_pc <= 0x80221B54 { f_80221ab4(n); }
                        else                         if v_pc >= 0x80221B58 && v_pc <= 0x80221BC8 { f_80221b58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80221E00 {
                        if v_pc >= 0x80221BF8 && v_pc <= 0x80221C94 { f_80221bf8(n); }
                        else                         if v_pc >= 0x80221CA0 && v_pc <= 0x80221D60 { f_80221ca0(n); }
                        else                         if v_pc >= 0x80221D80 && v_pc <= 0x80221DF8 { f_80221d80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80221E00 && v_pc <= 0x80221E44 { f_80221e00(n); }
                        else                         if v_pc >= 0x80221E98 && v_pc <= 0x80221F34 { f_80221e98(n); }
                        else                         if v_pc >= 0x80221F40 && v_pc <= 0x80221FB0 { f_80221f40(n); }
                        else                         if v_pc >= 0x80221FD4 && v_pc <= 0x80221FE8 { f_80221fd4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80220008 || nxt > 0x80221FE8 { return; }
    }
}

pub fn f_80220008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220008 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x80220018;
            }
            0x80220018 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                cur_pc = 0x80220020;
            }
            0x80220020 => {
                cyc += 6;
                n.r[18] = n.r[8];
                n.r[15] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[9] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220008; return; }
                    cur_pc = 0x80220008;
                } else {
                    cur_pc = 0x80220038;
                }
            }
            0x80220038 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                cur_pc = 0x8022003C;
            }
            0x8022003C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FD90; return;
                } else {
                    cur_pc = 0x80220050;
                }
            }
            0x80220050 => {
                cyc += 20;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2834)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E4), n.r[17] as u32);
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2794)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2754)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[6] = 0x101u64;
                n.r[31] = 0xFFFFFFFF802200A0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x548), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8021ED50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802200a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802200A0 => {
                cyc += 19;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x2838)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x27F0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x54C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x544)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x27B4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x538)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802200ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x544), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8021ED50; return;
            }
            0x802200EC => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80220100u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x544)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8021F3EC; return;
            }
            0x80220100 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x568)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8022011C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[17] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                let b_taken = n.r[16] != 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x29E4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220178; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80220144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220144 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[9] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220144; return; }
                    cur_pc = 0x80220144;
                } else {
                    cur_pc = 0x80220178;
                }
            }
            0x80220178 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = n.r[17] & 0x1u64;
                n.r[12] = ((n.r[17] as u32) >> 1) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                n.r[17] = n.r[12];
                let b_taken = n.r[1] == 0u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802201D0; return;
                } else {
                    cur_pc = 0x80220198;
                }
            }
            0x80220198 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220198; return; }
                    cur_pc = 0x80220198;
                } else {
                    n.cycles = cyc; n.pc = 0x802201D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802201d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802201D0 => {
                cyc += 13;
                n.r[9] = n.r[17] & 0x3u64;
                n.r[10] = ((n.r[17] as u32) >> 2) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x29E4), n.r[17] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), n.r[16] as u32);
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80220214;
                } else {
                    cur_pc = 0x80220204;
                }
            }
            0x80220204 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8022020Cu64;
                n.cycles = cyc; n.pc = 0x8021FB30; return;
            }
            0x8022020C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220254; return;
                } else {
                    cur_pc = 0x80220214;
                }
            }
            0x80220214 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80220230;
                } else {
                    cur_pc = 0x80220220;
                }
            }
            0x80220220 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220228u64;
                n.cycles = cyc; n.pc = 0x8021F7F4; return;
            }
            0x80220228 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220254; return;
                } else {
                    cur_pc = 0x80220230;
                }
            }
            0x80220230 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80220250;
                } else {
                    cur_pc = 0x80220240;
                }
            }
            0x80220240 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220248u64;
                n.cycles = cyc; n.pc = 0x8021F988; return;
            }
            0x80220248 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220254; return;
                } else {
                    cur_pc = 0x80220250;
                }
            }
            0x80220250 => {
                cyc += 2;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80220254; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220254(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220254 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220268 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A20), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                cur_pc = 0x80220274;
            }
            0x80220274 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x29E4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x8022028C;
            }
            0x8022028C => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29EC), 0u32);
                n.r[31] = 0xFFFFFFFF8022029Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8022011C; return;
            }
            0x8022029C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802202B4;
                } else {
                    cur_pc = 0x802202AC;
                }
            }
            0x802202AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220344; return;
                } else {
                    cur_pc = 0x802202B4;
                }
            }
            0x802202B4 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x29EC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802202D0;
                } else {
                    cur_pc = 0x802202CC;
                }
            }
            0x802202CC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                cur_pc = 0x802202D0;
            }
            0x802202D0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8022028C; return; }
                    cur_pc = 0x8022028C;
                } else {
                    cur_pc = 0x802202DC;
                }
            }
            0x802202DC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022032C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802202F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802202f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802202F0 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), n.r[10] as u32);
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[12] as u32);
                n.r[1] = if n.r[13] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802202F0; return; }
                    cur_pc = 0x802202F0;
                } else {
                    cur_pc = 0x8022032C;
                }
            }
            0x8022032C => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[2] = 0u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[24] as u32);
                cur_pc = 0x80220344;
            }
            0x80220344 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220360 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29F0), n.r[15] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29F4), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF802203A4u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E0), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802206D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802203a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802203A4 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0x1Fu64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802203D4;
                } else {
                    cur_pc = 0x802203C8;
                }
            }
            0x802203C8 => {
                cyc += 4;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[13] as u32);
                cur_pc = 0x802203D4;
            }
            0x802203D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802203DCu64;
                n.cycles = cyc; n.pc = 0x8022043C; return;
            }
            0x802203DC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2840), n.r[2] as u32);
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2840)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    cur_pc = 0x8022042C;
                } else {
                    cur_pc = 0x802203F4;
                }
            }
            0x802203F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802203FCu64;
                n.cycles = cyc; n.pc = 0x80220268; return;
            }
            0x802203FC => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x2A20)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                cur_pc = 0x8022042C;
            }
            0x8022042C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022043c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022043C => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x80220460;
            }
            0x80220460 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2840), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x29FC), 0u32);
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2840), n.r[9] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x2840)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[10] as u32);
                n.r[1] = 0x8u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802204CC; return;
                } else {
                    cur_pc = 0x802204A8;
                }
            }
            0x802204A8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802204B8u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x80220714; return;
            }
            0x802204B8 => {
                cyc += 5;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2844), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220688; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802204CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802204cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802204CC => {
                cyc += 16;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[25] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[9] as u32);
                n.r[10] = n.r[15] & 0x2u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80220518;
                } else {
                    cur_pc = 0x8022050C;
                }
            }
            0x8022050C => {
                cyc += 4;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[11] as u32);
                cur_pc = 0x80220518;
            }
            0x80220518 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[14] = n.r[12] & 0x4u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022057C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80220528; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220528(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220528 => {
                cyc += 22;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[9] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[12] | n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[13] as u32);
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[24] as u32);
                cur_pc = 0x8022057C;
            }
            0x8022057C => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[10] = n.r[25] & 0x8u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802205F4; return;
                } else {
                    cur_pc = 0x8022058C;
                }
            }
            0x8022058C => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[11] as u32) as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[14] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[14];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802205F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802205C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802205c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802205C0 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[24] as u32) as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[10] as u32);
                n.r[25] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[25];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802205C0; return; }
                    cur_pc = 0x802205C0;
                } else {
                    cur_pc = 0x802205F4;
                }
            }
            0x802205F4 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[11] = n.r[12] & 0x10u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022066C; return;
                } else {
                    cur_pc = 0x80220604;
                }
            }
            0x80220604 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[24] as u32);
                n.r[8] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[8];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022066C; return;
                } else {
                    cur_pc = 0x80220638;
                }
            }
            0x80220638 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[10] as u32) as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[11] as u32);
                n.r[12] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[12];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220638; return; }
                    cur_pc = 0x80220638;
                } else {
                    n.cycles = cyc; n.pc = 0x8022066C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022066c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022066C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[2] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29FC), n.r[15] as u32);
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x2840)) as i32 as i64 as u64;
                cur_pc = 0x80220688;
            }
            0x80220688 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8022069C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                cur_pc = 0x802206A4;
            }
            0x802206A4 => {
                cyc += 8;
                n.r[14] = n.r[4] & 0x1u64;
                n.r[6] = n.r[6] | n.r[14];
                n.r[24] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) >> 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                let b_taken = (n.r[5] as i64) > 0;
                n.r[6] = n.r[24];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802206A4; return; }
                    cur_pc = 0x802206A4;
                } else {
                    cur_pc = 0x802206C4;
                }
            }
            0x802206C4 => {
                cyc += 3;
                n.r[2] = ((n.r[6] as u32) >> 1) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802206D0 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A20), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A18), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A0C), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x2A08), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220700 => {
                cyc += 5;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220714 => {
                cyc += 5;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220730 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8022073Cu64;
                n.r[28] = n.r[4];
                n.cycles = cyc; n.pc = 0x80220C40; return;
            }
            0x8022073C => {
                cyc += 9;
                n.r[5] = 0x780000u64;
                n.r[7] = 0x7E0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7FD0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80000000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x3AD0)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[6] = n.r[6] | 0x400u64;
                n.r[31] = 0xFFFFFFFF80220760u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80220E70; return;
            }
            0x80220760 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220768u64;
                n.cycles = cyc; n.pc = 0x80220F50; return;
            }
            0x80220768 => {
                cyc += 3;
                n.r[2] = n.r[2] & 0x1u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220760; return; }
                    cur_pc = 0x80220760;
                } else {
                    cur_pc = 0x80220774;
                }
            }
            0x80220774 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[5] = 0xFFFFFFFF80240000u64;
                n.r[6] = 0xFFFFFFFF801E0000u64;
                n.r[4] = n.r[4] | 0x400u64;
                n.r[5] = n.r[5] | 0x47C0u64;
                n.r[6] = n.r[6] | 0x7000u64;
                n.r[31] = 0xFFFFFFFF80220794u64;
                n.r[7] = 0xDu64;
                n.cycles = cyc; n.pc = 0x80220998; return;
            }
            0x80220794 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8022079Cu64;
                n.r[7] = 0xAu64;
                n.cycles = cyc; n.pc = 0x80220998; return;
            }
            0x8022079C => {
                cyc += 4;
                n.r[4] = n.r[5];
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0x4u64;
                cur_pc = 0x802207A8;
            }
            0x802207A8 => {
                cyc += 4;
                n.w32(n.r[4] as u32, 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[5];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802207A8; return; }
                    cur_pc = 0x802207A8;
                } else {
                    n.cycles = cyc; n.pc = 0x802207B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802207b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802207B8 => {
                cyc += 11;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0x7E0000u64;
                n.r[4] = n.r[4] | 0xFFF8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x3AD0)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[5] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0x800000u64;
                n.r[4] = n.r[4] | 0xFFFCu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9BE0)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[5] as u32);
                cur_pc = 0x802207E0;
            }
            0x802207E0 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2850)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.cycles = cyc; n.pc = 0x80220838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220838 => {
                cyc += 11;
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                cur_pc = 0x80220860;
            }
            0x80220860 => {
                cyc += 3;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.r[31] = 0xFFFFFFFF8022086Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x80220714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022086c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022086C => {
                cyc += 33;
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[4] = n.r[28];
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802208EC;
            }
            0x802208EC => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802447C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220900(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220900 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                cur_pc = 0x80220930;
            }
            0x80220930 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8022094Cu64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80220A50; return;
            }
            0x8022094C => {
                cyc += 19;
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.w32(n.r[14] as u32, n.r[4] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[5] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220998 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                n.w32((n.r[1] as u32).wrapping_add(0x4A30), n.r[4] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A34), n.r[5] as u32);
                cur_pc = 0x802209DC;
            }
            0x802209DC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4A34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802209FCu64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.cycles = cyc; n.pc = 0x80220360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802209fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802209FC => {
                cyc += 21;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220A50 => {
                cyc += 5;
                n.r[21] = 0x1u64;
                n.r[14] = 0xFu64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[21] as u32) << (n.r[7] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x80220A60;
            }
            0x80220A60 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[20] = 0x80u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[22] = 0x2u64;
                n.r[11] = 0u64;
                n.r[12] = n.r[20];
                n.r[9] = n.r[21];
                n.r[14] = ((n.r[21] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[21] as u32) << (n.r[7] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x80220A8C;
            }
            0x80220A8C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[20];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220A9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80220A94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220a94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220A94 => {
                cyc += 3;
                n.r[11] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220A9C;
            }
            0x80220A9C => {
                cyc += 4;
                n.r[23] = n.r[11] & n.r[12];
                n.r[12] = ((n.r[12] as u32) >> (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80220AB0;
                } else {
                    cur_pc = 0x80220AAC;
                }
            }
            0x80220AAC => {
                cyc += 2;
                n.r[12] = n.r[20];
                cur_pc = 0x80220AB0;
            }
            0x80220AB0 => {
                cyc += 2;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x80220ADC;
                } else {
                    cur_pc = 0x80220AB8;
                }
            }
            0x80220AB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220AC0u64;
                n.r[7] = n.r[20];
                n.cycles = cyc; n.pc = 0x80220B5C; return;
            }
            0x80220AC0 => {
                cyc += 7;
                n.r[23] = ((n.r[6] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[2] as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.w8(n.r[23] as u32, n.r[2] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[9] & n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220A8C; return;
                } else {
                    cur_pc = 0x80220ADC;
                }
            }
            0x80220ADC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220AE4u64;
                n.r[7] = n.r[13];
                n.cycles = cyc; n.pc = 0x80220B5C; return;
            }
            0x80220AE4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220B3C; return;
                } else {
                    cur_pc = 0x80220AEC;
                }
            }
            0x80220AEC => {
                cyc += 3;
                n.r[8] = n.r[2];
                n.r[31] = 0xFFFFFFFF80220AF8u64;
                n.r[7] = n.r[14];
                n.cycles = cyc; n.pc = 0x80220B5C; return;
            }
            0x80220AF8 => {
                cyc += 3;
                n.r[25] = ((n.r[2] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[23] = 0u64;
                n.cycles = cyc; n.pc = 0x80220B00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220b00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220B00 => {
                cyc += 13;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[24] & n.r[16];
                n.r[24] = ((n.r[6] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[24] as u32) as u64;
                n.r[10] = ((n.r[6] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[23] as i64) { 1 } else { 0 };
                n.w8(n.r[5] as u32, n.r[24] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[9] & n.r[16];
                let b_taken = n.r[1] == 0u64;
                n.w8(n.r[10] as u32, n.r[24] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220B00; return; }
                    cur_pc = 0x80220B00;
                } else {
                    cur_pc = 0x80220B34;
                }
            }
            0x80220B34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220A8C; return;
                } else {
                    cur_pc = 0x80220B3C;
                }
            }
            0x80220B3C => {
                cyc += 3;
                n.r[23] = n.r[4] & n.r[21];
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x80220B4C;
                } else {
                    cur_pc = 0x80220B48;
                }
            }
            0x80220B48 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220B4C;
            }
            0x80220B4C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220B5C => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80220B60;
            }
            0x80220B60 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[20];
                if b_taken {
                    cur_pc = 0x80220B70;
                } else {
                    cur_pc = 0x80220B68;
                }
            }
            0x80220B68 => {
                cyc += 3;
                n.r[11] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220B70;
            }
            0x80220B70 => {
                cyc += 3;
                n.r[23] = n.r[11] & n.r[12];
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220B80; return;
                } else {
                    cur_pc = 0x80220B7C;
                }
            }
            0x80220B7C => {
                cyc += 2;
                n.r[2] = n.r[2] | n.r[7];
                n.cycles = cyc; n.pc = 0x80220B80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220b80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220B80 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32) >> 1) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[7] = ((n.r[7] as u32) >> 1) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80220B90;
                } else {
                    cur_pc = 0x80220B8C;
                }
            }
            0x80220B8C => {
                cyc += 2;
                n.r[12] = n.r[20];
                cur_pc = 0x80220B90;
            }
            0x80220B90 => {
                cyc += 2;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220B60; return;
                } else {
                    cur_pc = 0x80220B98;
                }
            }
            0x80220B98 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220BA0 => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (12i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[3] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220C1C; return;
                } else {
                    cur_pc = 0x80220BAC;
                }
            }
            0x80220BAC => {
                cyc += 3;
                n.r[3] = n.r[3] & 0x3u64;
                let b_taken = n.r[3] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80220BC0;
                } else {
                    cur_pc = 0x80220BB8;
                }
            }
            0x80220BB8 => {
                cyc += 3;
                n.swl(n.r[4] as u32, 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220BC0;
            }
            0x80220BC0 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFFFFE0u64;
                n.r[7] = n.r[5] & n.r[1];
                let b_taken = n.r[7] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220BFC; return;
                } else {
                    cur_pc = 0x80220BD0;
                }
            }
            0x80220BD0 => {
                cyc += 2;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220BD4;
            }
            0x80220BD4 => {
                cyc += 10;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x1C), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x18), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x14), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x10), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0xC), 0u32);
                n.w32((n.r[4] as u32).wrapping_sub(0x8), 0u32);
                let b_taken = n.r[4] != n.r[7];
                n.w32((n.r[4] as u32).wrapping_sub(0x4), 0u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220BD4; return; }
                    cur_pc = 0x80220BD4;
                } else {
                    n.cycles = cyc; n.pc = 0x80220BFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220BFC => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[7] = n.r[5] & n.r[1];
                let b_taken = n.r[7] == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80220C1C;
                } else {
                    cur_pc = 0x80220C0C;
                }
            }
            0x80220C0C => {
                cyc += 2;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220C10;
            }
            0x80220C10 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[7];
                n.w32((n.r[4] as u32).wrapping_sub(0x4), 0u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220C10; return; }
                    cur_pc = 0x80220C10;
                } else {
                    cur_pc = 0x80220C1C;
                }
            }
            0x80220C1C => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80220C34;
                } else {
                    cur_pc = 0x80220C24;
                }
            }
            0x80220C24 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80220C28;
            }
            0x80220C28 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[5];
                n.w8((n.r[4] as u32).wrapping_sub(0x1), 0u64 as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220C28; return; }
                    cur_pc = 0x80220C28;
                } else {
                    cur_pc = 0x80220C34;
                }
            }
            0x80220C34 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220C40 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[31] = 0xFFFFFFFF80220C60u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A40), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80220F70; return;
            }
            0x80220C60 => {
                cyc += 4;
                n.r[16] = n.r[2];
                n.r[1] = 0x20000000u64;
                n.r[31] = 0xFFFFFFFF80220C70u64;
                n.r[4] = n.r[16] | n.r[1];
                n.cycles = cyc; n.pc = 0x80220F60; return;
            }
            0x80220C70 => {
                cyc += 3;
                n.r[4] = 0x1000000u64;
                n.r[31] = 0xFFFFFFFF80220C7Cu64;
                n.r[4] = n.r[4] | 0x800u64;
                n.cycles = cyc; n.pc = 0x80220F80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220c7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220C7C => {
                cyc += 4;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[31] = 0xFFFFFFFF80220C8Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80220F90; return;
            }
            0x80220C8C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x80220CAC;
                } else {
                    cur_pc = 0x80220C94;
                }
            }
            0x80220C94 => {
                cyc += 4;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[31] = 0xFFFFFFFF80220CA4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80220F90; return;
            }
            0x80220CA4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220C94; return; }
                    cur_pc = 0x80220C94;
                } else {
                    cur_pc = 0x80220CAC;
                }
            }
            0x80220CAC => {
                cyc += 6;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[15] = n.r[5] | 0x8u64;
                n.r[31] = 0xFFFFFFFF80220CC4u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x80220FE0; return;
            }
            0x80220CC4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220CEC; return;
                } else {
                    cur_pc = 0x80220CCC;
                }
            }
            0x80220CCC => {
                cyc += 6;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0x1FC00000u64;
                n.r[4] = n.r[4] | 0x7FCu64;
                n.r[24] = n.r[5] | 0x8u64;
                n.r[31] = 0xFFFFFFFF80220CE4u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x80220FE0; return;
            }
            0x80220CE4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220CCC; return; }
                    cur_pc = 0x80220CCC;
                } else {
                    n.cycles = cyc; n.pc = 0x80220CEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220cec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220CEC => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1030)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80000000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.w32(n.r[25] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1030)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[1] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x80u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1030)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[1] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x100u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.w32(n.r[12] as u32, n.r[1] as u32);
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1030)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[1] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x180u64;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x80220D6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220d6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220D6C => {
                cyc += 18;
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[1] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[1] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80220DB4u64;
                n.w32((n.r[15] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802218A0; return;
            }
            0x80220DB4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[31] = 0xFFFFFFFF80220DC0u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x80221920; return;
            }
            0x80220DC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220DC8u64;
                n.cycles = cyc; n.pc = 0x802219A0; return;
            }
            0x80220DC8 => {
                cyc += 3;
                n.r[4] = 0x4u64;
                n.r[31] = 0xFFFFFFFF80220DD4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221A00; return;
            }
            0x80220DD4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                n.r[25] = n.r[8] & n.r[1];
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80220DFC;
                } else {
                    cur_pc = 0x80220DE8;
                }
            }
            0x80220DE8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r[25];
                n.r[10] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2860), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x2864), n.r[11] as u32);
                cur_pc = 0x80220DFC;
            }
            0x80220DFC => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x2864)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x2860)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80220E18u64;
                n.r[7] = 0x3u64;
                n.cycles = cyc; n.pc = 0x80221BC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220e18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220E18 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80220E34u64;
                n.r[7] = 0x4u64;
                n.cycles = cyc; n.pc = 0x80221AC8; return;
            }
            0x80220E34 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x30C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2860), n.r[2] as u32);
                let b_taken = n.r[9] != 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2864), n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x80220E5C;
                } else {
                    cur_pc = 0x80220E4C;
                }
            }
            0x80220E4C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x31C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80220E5Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80220BA0; return;
            }
            0x80220E5C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220E70 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[14] = 0xFFFFFFFFA4600000u64;
                n.r[16] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r[16] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80220EB8;
                } else {
                    cur_pc = 0x80220EA4;
                }
            }
            0x80220EA4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[16] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = n.r[16] & 0x3u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80220EA4; return; }
                    cur_pc = 0x80220EA4;
                } else {
                    cur_pc = 0x80220EB8;
                }
            }
            0x80220EB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80220EC0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221D60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220ec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220EC0 => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFFA4600000u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x308)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[11] = n.r[9] | n.r[10];
                n.r[12] = n.r[11] & n.r[1];
                n.r[13] = 0xFFFFFFFFA4600000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80220F08;
                } else {
                    cur_pc = 0x80220EF8;
                }
            }
            0x80220EF8 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    cur_pc = 0x80220F1C;
                } else {
                    cur_pc = 0x80220F00;
                }
            }
            0x80220F00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80220F30;
                } else {
                    cur_pc = 0x80220F08;
                }
            }
            0x80220F08 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80220F38;
                } else {
                    cur_pc = 0x80220F1C;
                }
            }
            0x80220F1C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFA4600000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80220F38;
                } else {
                    cur_pc = 0x80220F30;
                }
            }
            0x80220F30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80220F3C;
                } else {
                    cur_pc = 0x80220F38;
                }
            }
            0x80220F38 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80220F3C;
            }
            0x80220F3C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220F50 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4600000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220F60 => {
                cyc += 4;
                n.cop0_w32(12, n.r[4] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80220f70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80220F70 => {
                cyc += 3;
                n.r[2] = n.cop0_r32(12, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220F80 => {
                cyc += 4;
                n.r[2] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[4] as u32);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220F90 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80220FA4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x80221DE0; return;
            }
            0x80220FA4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x80220FB4;
                } else {
                    cur_pc = 0x80220FAC;
                }
            }
            0x80220FAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80220FD0;
                } else {
                    cur_pc = 0x80220FB4;
                }
            }
            0x80220FB4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                cur_pc = 0x80220FD0;
            }
            0x80220FD0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80220FE0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80220FF4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x80221DE0; return;
            }
            0x80220FF4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221004; return;
                } else {
                    cur_pc = 0x80220FFC;
                }
            }
            0x80220FFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022101C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221000 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x80221004;
            }
            0x80221004 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[2] = 0u64;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                cur_pc = 0x8022101C;
            }
            0x8022101C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221030 => {
                cyc += 4;
                n.r[26] = 0xFFFFFFFF80220000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                let j_tgt = n.r[26] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221040 => {
                cyc += 17;
                n.r[26] = 0xFFFFFFFF80220000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0x4B50)) as i32 as i64 as u64;
                n.w64((n.r[26] as u32).wrapping_add(0x20), n.r[1]);
                n.r[27] = n.cop0_r32(12, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[27] = n.r[27] & n.r[1];
                n.cop0_w32(12, n.r[27] as u32, cyc);
                n.w64((n.r[26] as u32).wrapping_add(0x58), n.r[8]);
                n.w64((n.r[26] as u32).wrapping_add(0x60), n.r[9]);
                n.w64((n.r[26] as u32).wrapping_add(0x68), n.r[10]);
                n.w32((n.r[26] as u32).wrapping_add(0x18), 0u32);
                n.r[8] = n.cop0_r32(13, cyc);
                n.r[9] = n.r[8] & 0x7Cu64;
                n.r[10] = 0x0u64;
                let b_taken = n.r[9] != n.r[10];
                n.cycles = cyc; n.pc = if b_taken { 0x802210C0 } else { 0x80221084 }; return;
            }
            0x80221084 => {
                cyc += 4;
                n.r[9] = n.r[27] & n.r[8];
                n.r[10] = n.r[9] & 0x4000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802210A4; return;
                } else {
                    cur_pc = 0x80221094;
                }
            }
            0x80221094 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2884), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221104; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802210A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802210a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802210A4 => {
                cyc += 3;
                n.r[10] = n.r[9] & 0x2000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802210C0;
                } else {
                    cur_pc = 0x802210B0;
                }
            }
            0x802210B0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2888), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80221104;
                } else {
                    cur_pc = 0x802210C0;
                }
            }
            0x802210C0 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2884), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r[26];
                n.w32((n.r[1] as u32).wrapping_add(0x2888), 0u32);
                n.r[26] = 0xFFFFFFFF80220000u64;
                n.r[26] = n.r32((n.r[26] as u32).wrapping_add(0x28B0)) as i32 as i64 as u64;
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x20));
                n.w64((n.r[26] as u32).wrapping_add(0x20), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x118));
                n.w64((n.r[26] as u32).wrapping_add(0x118), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x58));
                n.w64((n.r[26] as u32).wrapping_add(0x58), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x60));
                n.w64((n.r[26] as u32).wrapping_add(0x60), n.r[9]);
                n.r[9] = n.r64((n.r[8] as u32).wrapping_add(0x68));
                n.w64((n.r[26] as u32).wrapping_add(0x68), n.r[9]);
                cur_pc = 0x80221104;
            }
            0x80221104 => {
                cyc += 16;
                n.r[8] = n.lo;
                n.w64((n.r[26] as u32).wrapping_add(0x108), n.r[8]);
                n.r[8] = n.hi;
                n.w64((n.r[26] as u32).wrapping_add(0x28), n.r[2]);
                n.w64((n.r[26] as u32).wrapping_add(0x30), n.r[3]);
                n.w64((n.r[26] as u32).wrapping_add(0x38), n.r[4]);
                n.w64((n.r[26] as u32).wrapping_add(0x40), n.r[5]);
                n.w64((n.r[26] as u32).wrapping_add(0x48), n.r[6]);
                n.w64((n.r[26] as u32).wrapping_add(0x50), n.r[7]);
                n.w64((n.r[26] as u32).wrapping_add(0x70), n.r[11]);
                n.w64((n.r[26] as u32).wrapping_add(0x78), n.r[12]);
                n.w64((n.r[26] as u32).wrapping_add(0x80), n.r[13]);
                n.w64((n.r[26] as u32).wrapping_add(0x88), n.r[14]);
                n.w64((n.r[26] as u32).wrapping_add(0x90), n.r[15]);
                n.w64((n.r[26] as u32).wrapping_add(0x98), n.r[16]);
                n.cycles = cyc; n.pc = 0x80221140; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221140 => {
                cyc += 18;
                n.w64((n.r[26] as u32).wrapping_add(0xA0), n.r[17]);
                n.w64((n.r[26] as u32).wrapping_add(0xA8), n.r[18]);
                n.w64((n.r[26] as u32).wrapping_add(0xB0), n.r[19]);
                n.w64((n.r[26] as u32).wrapping_add(0xB8), n.r[20]);
                n.w64((n.r[26] as u32).wrapping_add(0xC0), n.r[21]);
                n.w64((n.r[26] as u32).wrapping_add(0xC8), n.r[22]);
                n.w64((n.r[26] as u32).wrapping_add(0xD0), n.r[23]);
                n.w64((n.r[26] as u32).wrapping_add(0xD8), n.r[24]);
                n.w64((n.r[26] as u32).wrapping_add(0xE0), n.r[25]);
                n.w64((n.r[26] as u32).wrapping_add(0xE8), n.r[28]);
                n.w64((n.r[26] as u32).wrapping_add(0xF0), n.r[29]);
                n.w64((n.r[26] as u32).wrapping_add(0xF8), n.r[30]);
                n.w64((n.r[26] as u32).wrapping_add(0x100), n.r[31]);
                n.w64((n.r[26] as u32).wrapping_add(0x110), n.r[8]);
                n.r[8] = n.cop0_r32(14, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x11C), n.r[8] as u32);
                n.r[8] = n.r32((n.r[26] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x80221184;
            }
            0x80221184 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802211D8; return;
                } else {
                    cur_pc = 0x8022118C;
                }
            }
            0x8022118C => {
                cyc += 20;
                n.r[8] = n.fpu_cfc1(31);
                n.w32((n.r[26] as u32).wrapping_add(0x12C), n.r[8] as u32);
                n.fpu_sdc1(0, (n.r[26] as u32).wrapping_add(0x130));
                n.fpu_sdc1(2, (n.r[26] as u32).wrapping_add(0x138));
                n.fpu_sdc1(4, (n.r[26] as u32).wrapping_add(0x140));
                n.fpu_sdc1(6, (n.r[26] as u32).wrapping_add(0x148));
                n.fpu_sdc1(8, (n.r[26] as u32).wrapping_add(0x150));
                n.fpu_sdc1(10, (n.r[26] as u32).wrapping_add(0x158));
                n.fpu_sdc1(12, (n.r[26] as u32).wrapping_add(0x160));
                n.fpu_sdc1(14, (n.r[26] as u32).wrapping_add(0x168));
                n.fpu_sdc1(16, (n.r[26] as u32).wrapping_add(0x170));
                n.fpu_sdc1(18, (n.r[26] as u32).wrapping_add(0x178));
                n.fpu_sdc1(20, (n.r[26] as u32).wrapping_add(0x180));
                n.fpu_sdc1(22, (n.r[26] as u32).wrapping_add(0x188));
                n.fpu_sdc1(24, (n.r[26] as u32).wrapping_add(0x190));
                n.fpu_sdc1(26, (n.r[26] as u32).wrapping_add(0x198));
                n.fpu_sdc1(28, (n.r[26] as u32).wrapping_add(0x1A0));
                n.fpu_sdc1(30, (n.r[26] as u32).wrapping_add(0x1A8));
                n.cycles = cyc; n.pc = 0x802211D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802211d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802211D8 => {
                cyc += 11;
                n.r[8] = n.cop0_r32(13, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x120), n.r[8] as u32);
                n.r[9] = 0xFFFFFFFFA4300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[26] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.r[9] = 0x2u64;
                n.w16((n.r[26] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x2884)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80221224;
                } else {
                    cur_pc = 0x80221204;
                }
            }
            0x80221204 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), 0u32);
                n.r[4] = 0xFFFFFFFFC0000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8022121Cu64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802220A8; return;
            }
            0x8022121C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221778; return;
                } else {
                    cur_pc = 0x80221224;
                }
            }
            0x80221224 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x2888)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80221270;
                } else {
                    cur_pc = 0x80221234;
                }
            }
            0x80221234 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), 0u32);
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x28C0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80221258;
                } else {
                    cur_pc = 0x80221250;
                }
            }
            0x80221250 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221258u64;
                n.r[4] = 0x78u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221258 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x28C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28C4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221778; return;
                } else {
                    cur_pc = 0x80221270;
                }
            }
            0x80221270 => {
                cyc += 4;
                n.r[9] = n.r[8] & 0x7Cu64;
                n.r[10] = 0x24u64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802214F4; return;
                } else {
                    cur_pc = 0x80221280;
                }
            }
            0x80221280 => {
                cyc += 3;
                n.r[10] = 0x2Cu64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022163C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8022128C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022128c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022128C => {
                cyc += 3;
                n.r[10] = 0x0u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221558; return;
                } else {
                    cur_pc = 0x80221298;
                }
            }
            0x80221298 => {
                cyc += 2;
                n.r[16] = n.r[27] & n.r[8];
                cur_pc = 0x8022129C;
            }
            0x8022129C => {
                cyc += 4;
                n.r[9] = n.r[16] & 0xFF00u64;
                n.r[10] = ((n.r[9] as u32) >> 12) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802212B4;
                } else {
                    cur_pc = 0x802212AC;
                }
            }
            0x802212AC => {
                cyc += 3;
                n.r[10] = ((n.r[9] as u32) >> 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802212B4;
            }
            0x802212B4 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[1] as u32).wrapping_add(0x2910)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_add(0x2930)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802212D4 => {
                cyc += 4;
                n.r[9] = n.cop0_r32(11, cyc);
                n.cop0_w32(11, n.r[9] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802212E4u64;
                n.r[4] = 0x18u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x802212E4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.r[1] = n.r[1] | 0x7FFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8022129C; return; }
                    cur_pc = 0x8022129C;
                } else {
                    cur_pc = 0x802212F4;
                }
            }
            0x802212F4 => {
                cyc += 6;
                n.r[10] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_add(0x2870)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80221314;
                } else {
                    cur_pc = 0x8022130C;
                }
            }
            0x8022130C => {
                cyc += 2;
                let j_tgt = n.r[10] as u32;
                n.r[31] = 0xFFFFFFFF80221314u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221314 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8022131Cu64;
                n.r[4] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022131c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022131C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFF7FFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022129C; return;
                } else {
                    cur_pc = 0x80221328;
                }
            }
            0x80221328 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFFA4300000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[17] = n.r[17] & 0x3Fu64;
                n.r[9] = n.r[17] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80221388;
                } else {
                    cur_pc = 0x80221340;
                }
            }
            0x80221340 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFFA4040000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = 0x8u64;
                n.r[1] = 0xFFFFFFFFA4040000u64;
                n.r[12] = n.r[12] & 0x300u64;
                n.r[17] = n.r[17] & 0x3Eu64;
                let b_taken = n.r[12] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80221378;
                } else {
                    cur_pc = 0x80221360;
                }
            }
            0x80221360 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221368u64;
                n.r[4] = 0x20u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221368 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    cur_pc = 0x80221370;
                }
            }
            0x80221370 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80221388;
                } else {
                    cur_pc = 0x80221378;
                }
            }
            0x80221378 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221380u64;
                n.r[4] = 0x58u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221380 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    cur_pc = 0x80221388;
                }
            }
            0x80221388 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x8u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFFA4400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802213AC; return;
                } else {
                    cur_pc = 0x80221394;
                }
            }
            0x80221394 => {
                cyc += 4;
                n.r[17] = n.r[17] & 0x37u64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF802213A4u64;
                n.r[4] = 0x38u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802213a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802213A4 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    cur_pc = 0x802213AC;
                }
            }
            0x802213AC => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x4u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802213D8;
                } else {
                    cur_pc = 0x802213B8;
                }
            }
            0x802213B8 => {
                cyc += 6;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFFA4500000u64;
                n.r[17] = n.r[17] & 0x3Bu64;
                n.w32((n.r[1] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802213D0u64;
                n.r[4] = 0x30u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x802213D0 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    cur_pc = 0x802213D8;
                }
            }
            0x802213D8 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x2u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFFA4800000u64;
                if b_taken {
                    cur_pc = 0x802213FC;
                } else {
                    cur_pc = 0x802213E4;
                }
            }
            0x802213E4 => {
                cyc += 4;
                n.r[17] = n.r[17] & 0x3Du64;
                n.w32((n.r[1] as u32).wrapping_add(0x18), 0u32);
                n.r[31] = 0xFFFFFFFF802213F4u64;
                n.r[4] = 0x28u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x802213F4 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    cur_pc = 0x802213FC;
                }
            }
            0x802213FC => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x10u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221428; return;
                } else {
                    cur_pc = 0x80221408;
                }
            }
            0x80221408 => {
                cyc += 6;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFFA4600000u64;
                n.r[17] = n.r[17] & 0x2Fu64;
                n.w32((n.r[1] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF80221420u64;
                n.r[4] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221420 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022144C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221428; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221428 => {
                cyc += 3;
                n.r[9] = n.r[17] & 0x20u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8022144C;
                } else {
                    cur_pc = 0x80221434;
                }
            }
            0x80221434 => {
                cyc += 6;
                n.r[9] = 0x800u64;
                n.r[1] = 0xFFFFFFFFA4300000u64;
                n.r[17] = n.r[17] & 0x1Fu64;
                n.w32(n.r[1] as u32, n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF8022144Cu64;
                n.r[4] = 0x48u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x8022144C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFBFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022129C; return;
                } else {
                    cur_pc = 0x80221458;
                }
            }
            0x80221458 => {
                cyc += 9;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[27] = n.r[27] & n.r[1];
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2868)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                if b_taken {
                    cur_pc = 0x80221484;
                } else {
                    cur_pc = 0x8022147C;
                }
            }
            0x8022147C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022150C; return;
                } else {
                    cur_pc = 0x80221484;
                }
            }
            0x80221484 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80221494u64;
                n.r[4] = 0x70u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221494 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                n.r[16] = n.r[16] & n.r[1];
                n.r[27] = n.r32((n.r[10] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[27] = n.r[27] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x118), n.r[27] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022150C; return;
                } else {
                    cur_pc = 0x802214B4;
                }
            }
            0x802214B4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFFFFFFFDFFu64;
                n.r[8] = n.r[8] & n.r[1];
                n.cop0_w32(13, n.r[8] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802214C8u64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x802214C8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFDFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022129C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802214D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802214d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802214D4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFFFFFFFEFFu64;
                n.r[8] = n.r[8] & n.r[1];
                n.cop0_w32(13, n.r[8] as u32, cyc);
                n.r[31] = 0xFFFFFFFF802214E8u64;
                n.r[4] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x802214E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFEFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[16] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022129C; return;
                } else {
                    cur_pc = 0x802214F4;
                }
            }
            0x802214F4 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.w16((n.r[26] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF80221504u64;
                n.r[4] = 0x50u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221504 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8022150C;
                } else {
                    cur_pc = 0x8022150C;
                }
            }
            0x8022150C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[26] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80221540;
                } else {
                    cur_pc = 0x80221528;
                }
            }
            0x80221528 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r[26];
                n.r[31] = 0xFFFFFFFF80221538u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221700; return;
            }
            0x80221538 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x80221758; return;
            }
            0x80221540 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32(n.r[26] as u32, n.r[10] as u32);
                n.w32(n.r[9] as u32, n.r[26] as u32);
                n.cycles = cyc; n.pc = 0x80221758; return;
            }
            0x80221558 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28B4), n.r[26] as u32);
                n.r[9] = 0x1u64;
                n.w16((n.r[26] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[26] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[10] = n.cop0_r32(8, cyc);
                n.w32((n.r[26] as u32).wrapping_add(0x124), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80221580u64;
                n.r[4] = 0x60u64;
                n.cycles = cyc; n.pc = 0x80221588; return;
            }
            0x80221580 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x80221758; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221588 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4D00)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[18] = n.r[31];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221634; return;
                } else {
                    cur_pc = 0x802215A4;
                }
            }
            0x802215A4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221634; return;
                } else {
                    cur_pc = 0x802215B8;
                }
            }
            0x802215B8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[12] as i32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802215D0;
                } else {
                    cur_pc = 0x802215CC;
                }
            }
            0x802215CC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802215CC); return;
            }
            0x802215D0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802215E8;
                } else {
                    cur_pc = 0x802215DC;
                }
            }
            0x802215DC => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802215E8;
                } else {
                    cur_pc = 0x802215E4;
                }
            }
            0x802215E4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802215E4); return;
            }
            0x802215E8 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.hi;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221634; return;
                } else {
                    cur_pc = 0x80221618;
                }
            }
            0x80221618 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221620u64;
                n.r[4] = n.r[9];
                n.cycles = cyc; n.pc = 0x80221748; return;
            }
            0x80221620 => {
                cyc += 5;
                n.r[10] = n.r[2];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF80221634u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221700; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221634 => {
                cyc += 2;
                let j_tgt = n.r[18] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8022163C => {
                cyc += 6;
                n.r[1] = 0x30000000u64;
                n.r[9] = n.r[8] & n.r[1];
                n.r[9] = ((n.r[9] as u32) >> 28) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221558; return;
                } else {
                    cur_pc = 0x80221654;
                }
            }
            0x80221654 => {
                cyc += 7;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[9] = 0x1u64;
                n.r[27] = n.r[27] | n.r[1];
                n.w32((n.r[26] as u32).wrapping_add(0x18), n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221540; return;
                } else {
                    cur_pc = 0x80221670;
                }
            }
            0x80221670 => {
                cyc += 20;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x28B0)) as i32 as i64 as u64;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[27] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x2u64;
                n.w32((n.r[5] as u32).wrapping_add(0x118), n.r[8] as u32);
                n.w64((n.r[5] as u32).wrapping_add(0x98), n.r[16]);
                n.w64((n.r[5] as u32).wrapping_add(0xA0), n.r[17]);
                n.w64((n.r[5] as u32).wrapping_add(0xA8), n.r[18]);
                n.w64((n.r[5] as u32).wrapping_add(0xB0), n.r[19]);
                n.w64((n.r[5] as u32).wrapping_add(0xB8), n.r[20]);
                n.w64((n.r[5] as u32).wrapping_add(0xC0), n.r[21]);
                n.w64((n.r[5] as u32).wrapping_add(0xC8), n.r[22]);
                n.w64((n.r[5] as u32).wrapping_add(0xD0), n.r[23]);
                n.w64((n.r[5] as u32).wrapping_add(0xE8), n.r[28]);
                n.w64((n.r[5] as u32).wrapping_add(0xF0), n.r[29]);
                n.w64((n.r[5] as u32).wrapping_add(0xF8), n.r[30]);
                n.w64((n.r[5] as u32).wrapping_add(0x100), n.r[31]);
                let b_taken = n.r[27] == 0u64;
                n.w32((n.r[5] as u32).wrapping_add(0x11C), n.r[31] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802216E0; return;
                } else {
                    cur_pc = 0x802216C0;
                }
            }
            0x802216C0 => {
                cyc += 9;
                n.r[27] = n.fpu_cfc1(31);
                n.fpu_sdc1(20, (n.r[5] as u32).wrapping_add(0x180));
                n.fpu_sdc1(22, (n.r[5] as u32).wrapping_add(0x188));
                n.fpu_sdc1(24, (n.r[5] as u32).wrapping_add(0x190));
                n.fpu_sdc1(26, (n.r[5] as u32).wrapping_add(0x198));
                n.fpu_sdc1(28, (n.r[5] as u32).wrapping_add(0x1A0));
                n.fpu_sdc1(30, (n.r[5] as u32).wrapping_add(0x1A8));
                n.w32((n.r[5] as u32).wrapping_add(0x12C), n.r[27] as u32);
                n.cycles = cyc; n.pc = 0x802216E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802216e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802216E0 => {
                cyc += 4;
                n.r[27] = 0xFFFFFFFFA4300000u64;
                n.r[27] = n.r32((n.r[27] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                n.w32((n.r[5] as u32).wrapping_add(0x128), n.r[27] as u32);
                if b_taken {
                    cur_pc = 0x802216F8;
                } else {
                    cur_pc = 0x802216F0;
                }
            }
            0x802216F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802216F8u64;
                n.cycles = cyc; n.pc = 0x80221700; return;
            }
            0x802216F8 => {
                cyc += 2;
                cur_pc = 0x80221758;
            }
            0x80221700 => {
                cyc += 7;
                n.r[24] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[4];
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80221734;
                } else {
                    cur_pc = 0x8022171C;
                }
            }
            0x8022171C => {
                cyc += 6;
                n.r[25] = n.r[24];
                n.r[24] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8022171C; return; }
                    cur_pc = 0x8022171C;
                } else {
                    cur_pc = 0x80221734;
                }
            }
            0x80221734 => {
                cyc += 5;
                n.r[24] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[5] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221748 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221758 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF80221764u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221748; return;
            }
            0x80221764 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28B0), n.r[2] as u32);
                n.r[8] = 0x4u64;
                n.w16((n.r[2] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.r[26] = n.r[2];
                n.cycles = cyc; n.pc = 0x80221778; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221778(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221778 => {
                cyc += 28;
                n.r[27] = n.r64((n.r[26] as u32).wrapping_add(0x108));
                n.r[1] = n.r64((n.r[26] as u32).wrapping_add(0x20));
                n.r[2] = n.r64((n.r[26] as u32).wrapping_add(0x28));
                n.lo = n.r[27];
                n.r[27] = n.r64((n.r[26] as u32).wrapping_add(0x110));
                n.r[3] = n.r64((n.r[26] as u32).wrapping_add(0x30));
                n.r[4] = n.r64((n.r[26] as u32).wrapping_add(0x38));
                n.r[5] = n.r64((n.r[26] as u32).wrapping_add(0x40));
                n.r[6] = n.r64((n.r[26] as u32).wrapping_add(0x48));
                n.r[7] = n.r64((n.r[26] as u32).wrapping_add(0x50));
                n.r[8] = n.r64((n.r[26] as u32).wrapping_add(0x58));
                n.r[9] = n.r64((n.r[26] as u32).wrapping_add(0x60));
                n.r[10] = n.r64((n.r[26] as u32).wrapping_add(0x68));
                n.r[11] = n.r64((n.r[26] as u32).wrapping_add(0x70));
                n.r[12] = n.r64((n.r[26] as u32).wrapping_add(0x78));
                n.r[13] = n.r64((n.r[26] as u32).wrapping_add(0x80));
                n.r[14] = n.r64((n.r[26] as u32).wrapping_add(0x88));
                n.r[15] = n.r64((n.r[26] as u32).wrapping_add(0x90));
                n.r[16] = n.r64((n.r[26] as u32).wrapping_add(0x98));
                n.r[17] = n.r64((n.r[26] as u32).wrapping_add(0xA0));
                n.r[18] = n.r64((n.r[26] as u32).wrapping_add(0xA8));
                n.r[19] = n.r64((n.r[26] as u32).wrapping_add(0xB0));
                n.r[20] = n.r64((n.r[26] as u32).wrapping_add(0xB8));
                n.r[21] = n.r64((n.r[26] as u32).wrapping_add(0xC0));
                n.r[22] = n.r64((n.r[26] as u32).wrapping_add(0xC8));
                n.r[23] = n.r64((n.r[26] as u32).wrapping_add(0xD0));
                n.r[24] = n.r64((n.r[26] as u32).wrapping_add(0xD8));
                cur_pc = 0x802217E4;
            }
            0x802217E4 => {
                cyc += 6;
                n.r[25] = n.r64((n.r[26] as u32).wrapping_add(0xE0));
                n.r[28] = n.r64((n.r[26] as u32).wrapping_add(0xE8));
                n.hi = n.r[27];
                n.r[29] = n.r64((n.r[26] as u32).wrapping_add(0xF0));
                n.r[30] = n.r64((n.r[26] as u32).wrapping_add(0xF8));
                cur_pc = 0x802217F8;
            }
            0x802217F8 => {
                cyc += 8;
                n.r[31] = n.r64((n.r[26] as u32).wrapping_add(0x100));
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cop0_w32(14, n.r[27] as u32, cyc);
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.cop0_w32(12, n.r[27] as u32, cyc);
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[27] == 0u64;
                n.cycles = cyc; n.pc = if b_taken { 0x80221860 } else { 0x80221818 }; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221818(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221818 => {
                cyc += 19;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[27] as u32);
                n.fpu_ldc1(0, (n.r[26] as u32).wrapping_add(0x130));
                n.fpu_ldc1(2, (n.r[26] as u32).wrapping_add(0x138));
                n.fpu_ldc1(4, (n.r[26] as u32).wrapping_add(0x140));
                n.fpu_ldc1(6, (n.r[26] as u32).wrapping_add(0x148));
                n.fpu_ldc1(8, (n.r[26] as u32).wrapping_add(0x150));
                n.fpu_ldc1(10, (n.r[26] as u32).wrapping_add(0x158));
                n.fpu_ldc1(12, (n.r[26] as u32).wrapping_add(0x160));
                n.fpu_ldc1(14, (n.r[26] as u32).wrapping_add(0x168));
                n.fpu_ldc1(16, (n.r[26] as u32).wrapping_add(0x170));
                n.fpu_ldc1(18, (n.r[26] as u32).wrapping_add(0x178));
                n.fpu_ldc1(20, (n.r[26] as u32).wrapping_add(0x180));
                n.fpu_ldc1(22, (n.r[26] as u32).wrapping_add(0x188));
                n.fpu_ldc1(24, (n.r[26] as u32).wrapping_add(0x190));
                n.fpu_ldc1(26, (n.r[26] as u32).wrapping_add(0x198));
                n.fpu_ldc1(28, (n.r[26] as u32).wrapping_add(0x1A0));
                n.fpu_ldc1(30, (n.r[26] as u32).wrapping_add(0x1A8));
                cur_pc = 0x80221860;
            }
            0x80221860 => {
                cyc += 14;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[27] = ((n.r[27] as u32) << 1) as i32 as i64 as u64;
                n.r[26] = 0xFFFFFFFF80220000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0x2960)) as i32 as i64 as u64;
                n.r[27] = ((n.r[27] as u32).wrapping_add(n.r[26] as u32)) as i32 as i64 as u64;
                n.r[27] = n.r16(n.r[27] as u32) as u64;
                n.r[26] = 0xFFFFFFFFA4300000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[26] as u32, n.r[27] as u32);
                n.cycles = cyc; n.cop0_eret(); return;
            }
            0x802218A0 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802218E8; return;
                } else {
                    cur_pc = 0x802218A8;
                }
            }
            0x802218A8 => {
                cyc += 4;
                n.r[11] = 0x2000u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802218F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802218B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802218b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802218B8 => {
                cyc += 5;
                n.r[8] = n.r[4];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802218E8;
                } else {
                    cur_pc = 0x802218CC;
                }
            }
            0x802218CC => {
                cyc += 4;
                n.r[10] = n.r[8] & 0xFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802218D8;
            }
            0x802218D8 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802218D8; return; }
                    cur_pc = 0x802218D8;
                } else {
                    cur_pc = 0x802218E8;
                }
            }
            0x802218E8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802218F0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x802218FC;
            }
            0x802218FC => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802218FC; return; }
                    cur_pc = 0x802218FC;
                } else {
                    cur_pc = 0x8022190C;
                }
            }
            0x8022190C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221920 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221968; return;
                } else {
                    cur_pc = 0x80221928;
                }
            }
            0x80221928 => {
                cyc += 4;
                n.r[11] = 0x4000u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221970; return;
                } else {
                    cur_pc = 0x80221938;
                }
            }
            0x80221938 => {
                cyc += 5;
                n.r[8] = n.r[4];
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221968; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8022194C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022194c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022194C => {
                cyc += 4;
                n.r[10] = n.r[8] & 0x1Fu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80221958;
            }
            0x80221958 => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221958; return; }
                    cur_pc = 0x80221958;
                } else {
                    cur_pc = 0x80221968;
                }
            }
            0x80221968 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221970 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                cur_pc = 0x8022197C;
            }
            0x8022197C => {
                cyc += 4;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8022197C; return; }
                    cur_pc = 0x8022197C;
                } else {
                    cur_pc = 0x8022198C;
                }
            }
            0x8022198C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802219A0 => {
                cyc += 22;
                n.r[8] = n.cop0_r32(10, cyc);
                n.r[9] = 0x1Fu64;
                n.cop0_w32(0, n.r[9] as u32, cyc);
                n.cop0_w32(5, 0u32, cyc);
                n.r[10] = 0x17u64;
                n.r[9] = 0xFFFFFFFFC0000000u64;
                n.cop0_w32(10, n.r[9] as u32, cyc);
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[11] = ((n.r[9] as u32) >> 6) as i32 as i64 as u64;
                n.r[11] = n.r[11] | n.r[10];
                n.cop0_w32(2, n.r[11] as u32, cyc);
                n.r[9] = 0x1u64;
                n.cop0_w32(3, n.r[9] as u32, cyc);
                n.cop0_tlb(2);
                n.cop0_w32(10, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221a00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221A00 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4600000u64;
                n.r[6] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x80221A08;
            }
            0x80221A08 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[6] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80221A2C;
                } else {
                    cur_pc = 0x80221A18;
                }
            }
            0x80221A18 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[6] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = n.r[6] & 0x3u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221A18; return; }
                    cur_pc = 0x80221A18;
                } else {
                    cur_pc = 0x80221A2C;
                }
            }
            0x80221A2C => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x308)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[2] = 0u64;
                n.r[9] = n.r[8] | n.r[4];
                n.r[10] = n.r[9] | n.r[1];
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[5] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221A60 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[14] >> (n.r[15] as u32 & 63);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221A8C => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221AB4; return;
                } else {
                    cur_pc = 0x80221AB0;
                }
            }
            0x80221AB0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221AB0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221ab4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221AB4 => {
                cyc += 5;
                n.r[2] = n.hi;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221AC8 => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80221AF0;
                } else {
                    cur_pc = 0x80221AEC;
                }
            }
            0x80221AEC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221AEC); return;
            }
            0x80221AF0 => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221B04 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[14] << (n.r[15] as u32 & 63);
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221B30 => {
                cyc += 9;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddivu(n.r[14], n.r[15]);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221B58; return;
                } else {
                    cur_pc = 0x80221B54;
                }
            }
            0x80221B54 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221B54); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221B58 => {
                cyc += 5;
                n.r[2] = n.hi;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221B6C => {
                cyc += 10;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.ddiv(n.r[14] as i64, n.r[15] as i64);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80221B98;
                } else {
                    cur_pc = 0x80221B94;
                }
            }
            0x80221B94 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221B94); return;
            }
            0x80221B98 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    cur_pc = 0x80221BB4;
                } else {
                    cur_pc = 0x80221BA4;
                }
            }
            0x80221BA4 => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80221BB4;
                } else {
                    cur_pc = 0x80221BB0;
                }
            }
            0x80221BB0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221BB0); return;
            }
            0x80221BB4 => {
                cyc += 5;
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221BC8 => {
                cyc += 12;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.dmultu(n.r[14], n.r[15]);
                n.r[2] = n.lo;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221bf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221BF8 => {
                cyc += 9;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[24] = n.r[15];
                n.r[25] = n.r[24];
                n.ddivu(n.r[14], n.r[25]);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80221C20;
                } else {
                    cur_pc = 0x80221C1C;
                }
            }
            0x80221C1C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221C1C); return;
            }
            0x80221C20 => {
                cyc += 9;
                n.r[8] = n.lo;
                n.w64(n.r[4] as u32, n.r[8]);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[11] = n.r[10];
                n.r[12] = n.r[11];
                n.ddivu(n.r[9], n.r[12]);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80221C48;
                } else {
                    cur_pc = 0x80221C44;
                }
            }
            0x80221C44 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221C44); return;
            }
            0x80221C48 => {
                cyc += 4;
                n.r[13] = n.hi;
                n.w64(n.r[5] as u32, n.r[13]);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221C58 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.ddiv(n.r[14] as i64, n.r[15] as i64);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80221C88;
                } else {
                    cur_pc = 0x80221C84;
                }
            }
            0x80221C84 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221C84); return;
            }
            0x80221C88 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221CA4; return;
                } else {
                    cur_pc = 0x80221C94;
                }
            }
            0x80221C94 => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221CA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221CA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221CA0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80221CA0); return;
            }
            0x80221CA4 => {
                cyc += 4;
                n.r[24] = n.hi;
                n.w64(n.r[29] as u32, n.r[24]);
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80221CBC;
                } else {
                    cur_pc = 0x80221CB4;
                }
            }
            0x80221CB4 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80221CD4;
                } else {
                    cur_pc = 0x80221CBC;
                }
            }
            0x80221CBC => {
                cyc += 3;
                n.r[25] = n.r64(n.r[29] as u32);
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80221CE4;
                } else {
                    cur_pc = 0x80221CC8;
                }
            }
            0x80221CC8 => {
                cyc += 3;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80221CE4;
                } else {
                    cur_pc = 0x80221CD4;
                }
            }
            0x80221CD4 => {
                cyc += 5;
                n.r[9] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r[9].wrapping_add(n.r[10]);
                n.w64(n.r[29] as u32, n.r[11]);
                cur_pc = 0x80221CE4;
            }
            0x80221CE4 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221CF4 => {
                cyc += 11;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[14] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[14] as i64) >> (n.r[15] as u32 & 63)) as u64;
                n.r[3] = n.r[2] << 32;
                n.r[3] = ((n.r[3] as i64) >> 32) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as i64) >> 32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221D60 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221D98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221D80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221d80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221D80 => {
                cyc += 3;
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x1FFF0000u64;
                if b_taken {
                    cur_pc = 0x80221D98;
                } else {
                    cur_pc = 0x80221D8C;
                }
            }
            0x80221D8C => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14] & n.r[1];
                if b_taken {
                    cur_pc = 0x80221DCC;
                } else {
                    cur_pc = 0x80221D98;
                }
            }
            0x80221D98 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFA0000000u64;
                n.r[1] = if n.r[15] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFFC0000000u64;
                if b_taken {
                    cur_pc = 0x80221DC4;
                } else {
                    cur_pc = 0x80221DAC;
                }
            }
            0x80221DAC => {
                cyc += 3;
                n.r[1] = if n.r[15] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x1FFF0000u64;
                if b_taken {
                    cur_pc = 0x80221DC4;
                } else {
                    cur_pc = 0x80221DB8;
                }
            }
            0x80221DB8 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x80221DCC;
                } else {
                    cur_pc = 0x80221DC4;
                }
            }
            0x80221DC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221DCCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802225D0; return;
            }
            0x80221DCC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221DE0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4800000u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x80221DE8;
            }
            0x80221DE8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[4] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221E00; return;
                } else {
                    cur_pc = 0x80221DF8;
                }
            }
            0x80221DF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221E04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221E00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221e00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221E00 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80221E04;
            }
            0x80221E04 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221E10 => {
                cyc += 12;
                n.r[14] = ((n.r[4] as u32) >> 24) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32) >> 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[10] = n.r[4] & 0xFFu64;
                n.w8(n.r[5] as u32, n.r[15] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x1), n.r[25] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x2), n.r[9] as u8);
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[5] as u32).wrapping_add(0x3), n.r[10] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221E40 => {
                cyc += 2;
                n.r[14] = n.r8(n.r[4] as u32) as u64;
                cur_pc = 0x80221E44;
            }
            0x80221E44 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[24] = ((n.r[15] as u32) << 24) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r8((n.r[4] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = n.r[25] & 0xFFu64;
                n.r[9] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[10] | n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = n.r[15] & 0xFFu64;
                n.r[8] = n.r[14] | n.r[25];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[8];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221e98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221E98 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFF3Fu64;
                n.r[24] = n.r[15] | 0x80u64;
                n.r[10] = n.r[24] & 0xFFu64;
                n.r[8] = n.r[25] & 0x3u64;
                n.r[9] = n.r[8] & 0x3u64;
                n.r[11] = n.r[10] & 0xFFFCu64;
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u8);
                n.r[12] = n.r[9] | n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u8);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                if b_taken {
                    cur_pc = 0x80221F0C;
                } else {
                    cur_pc = 0x80221EDC;
                }
            }
            0x80221EDC => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1D), n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221EDC; return; }
                    cur_pc = 0x80221EDC;
                } else {
                    cur_pc = 0x80221F0C;
                }
            }
            0x80221F0C => {
                cyc += 5;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFC0000000u64;
                n.r[31] = 0xFFFFFFFF80221F20u64;
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x80221F20 => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x2000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80221F40; return;
                } else {
                    cur_pc = 0x80221F2C;
                }
            }
            0x80221F2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221F34u64;
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x80221F34 => {
                cyc += 3;
                n.r[8] = n.r[2] & 0x2000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221F2C; return; }
                    cur_pc = 0x80221F2C;
                } else {
                    n.cycles = cyc; n.pc = 0x80221F40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221f40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221F40 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80221F58 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x28C4)) as i32 as i64 as u64;
                cur_pc = 0x80221F60;
            }
            0x80221F60 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x80221FB0;
                } else {
                    cur_pc = 0x80221F74;
                }
            }
            0x80221F74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221F7Cu64;
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x80221F7C => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x2000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80221F9C;
                } else {
                    cur_pc = 0x80221F88;
                }
            }
            0x80221F88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80221F90u64;
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x80221F90 => {
                cyc += 3;
                n.r[24] = n.r[2] & 0x2000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221F88; return; }
                    cur_pc = 0x80221F88;
                } else {
                    cur_pc = 0x80221F9C;
                }
            }
            0x80221F9C => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), 0u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28C4), n.r[8] as u32);
                cur_pc = 0x80221FB0;
            }
            0x80221FB0 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[10] = n.hi;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222000; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80221FD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80221fd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80221FD4 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[31] = 0xFFFFFFFF80221FE8u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221E98; return;
            }
            0x80221FE8 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80221FD4; return; }
                    cur_pc = 0x80221FD4;
                } else {
                    n.cycles = cyc; n.pc = 0x80222000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

