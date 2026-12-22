// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80270ECC {
            if v_pc < 0x802706D0 {
                if v_pc < 0x80270350 {
                    if v_pc < 0x802701A8 {
                        if v_pc >= 0x80270028 && v_pc <= 0x80270084 { f_80270028(n); }
                        else                         if v_pc >= 0x802700CC && v_pc <= 0x80270160 { f_802700cc(n); }
                        else                         if v_pc >= 0x80270174 && v_pc <= 0x80270194 { f_80270174(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802701A8 && v_pc <= 0x802701A8 { f_802701a8(n); }
                        else                         if v_pc >= 0x80270228 && v_pc <= 0x80270228 { f_80270228(n); }
                        else                         if v_pc >= 0x802702A8 && v_pc <= 0x8027034C { f_802702a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802704F8 {
                        if v_pc >= 0x80270350 && v_pc <= 0x802703F4 { f_80270350(n); }
                        else                         if v_pc >= 0x802703F8 && v_pc <= 0x80270474 { f_802703f8(n); }
                        else                         if v_pc >= 0x80270478 && v_pc <= 0x802704F4 { f_80270478(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802704F8 && v_pc <= 0x8027054C { f_802704f8(n); }
                        else                         if v_pc >= 0x80270574 && v_pc <= 0x80270574 { f_80270574(n); }
                        else                         if v_pc >= 0x802705F4 && v_pc <= 0x80270674 { f_802705f4(n); }
                        else                         if v_pc >= 0x8027068C && v_pc <= 0x802706C8 { f_8027068c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80270A54 {
                    if v_pc < 0x80270864 {
                        if v_pc >= 0x802706D0 && v_pc <= 0x802706D0 { f_802706d0(n); }
                        else                         if v_pc >= 0x80270750 && v_pc <= 0x80270798 { f_80270750(n); }
                        else                         if v_pc >= 0x802707E4 && v_pc <= 0x802707E4 { f_802707e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80270864 && v_pc <= 0x802708E4 { f_80270864(n); }
                        else                         if v_pc >= 0x802708FC && v_pc <= 0x80270938 { f_802708fc(n); }
                        else                         if v_pc >= 0x80270940 && v_pc <= 0x80270940 { f_80270940(n); }
                        else                         if v_pc >= 0x802709C0 && v_pc <= 0x80270A08 { f_802709c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80270C50 {
                        if v_pc >= 0x80270A54 && v_pc <= 0x80270AE0 { f_80270a54(n); }
                        else                         if v_pc >= 0x80270AF8 && v_pc <= 0x80270B98 { f_80270af8(n); }
                        else                         if v_pc >= 0x80270BA0 && v_pc <= 0x80270C48 { f_80270ba0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80270C50 && v_pc <= 0x80270CC0 { f_80270c50(n); }
                        else                         if v_pc >= 0x80270CD8 && v_pc <= 0x80270D74 { f_80270cd8(n); }
                        else                         if v_pc >= 0x80270D88 && v_pc <= 0x80270E08 { f_80270d88(n); }
                        else                         if v_pc >= 0x80270E34 && v_pc <= 0x80270EBC { f_80270e34(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027176C {
                if v_pc < 0x802712FC {
                    if v_pc < 0x802710B0 {
                        if v_pc >= 0x80270ECC && v_pc <= 0x80270F74 { f_80270ecc(n); }
                        else                         if v_pc >= 0x80270F7C && v_pc <= 0x80271008 { f_80270f7c(n); }
                        else                         if v_pc >= 0x8027101C && v_pc <= 0x80271098 { f_8027101c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802710B0 && v_pc <= 0x8027113C { f_802710b0(n); }
                        else                         if v_pc >= 0x80271144 && v_pc <= 0x802711C8 { f_80271144(n); }
                        else                         if v_pc >= 0x802711D0 && v_pc <= 0x8027125C { f_802711d0(n); }
                        else                         if v_pc >= 0x80271264 && v_pc <= 0x802712EC { f_80271264(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802714E8 {
                        if v_pc >= 0x802712FC && v_pc <= 0x80271398 { f_802712fc(n); }
                        else                         if v_pc >= 0x802713A0 && v_pc <= 0x80271434 { f_802713a0(n); }
                        else                         if v_pc >= 0x8027143C && v_pc <= 0x802714E0 { f_8027143c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802714E8 && v_pc <= 0x80271584 { f_802714e8(n); }
                        else                         if v_pc >= 0x80271594 && v_pc <= 0x8027163C { f_80271594(n); }
                        else                         if v_pc >= 0x80271644 && v_pc <= 0x802716E4 { f_80271644(n); }
                        else                         if v_pc >= 0x802716E8 && v_pc <= 0x8027175C { f_802716e8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80271BC8 {
                    if v_pc < 0x80271940 {
                        if v_pc >= 0x8027176C && v_pc <= 0x802717D0 { f_8027176c(n); }
                        else                         if v_pc >= 0x80271808 && v_pc <= 0x80271894 { f_80271808(n); }
                        else                         if v_pc >= 0x802718B4 && v_pc <= 0x80271920 { f_802718b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80271940 && v_pc <= 0x802719EC { f_80271940(n); }
                        else                         if v_pc >= 0x802719F4 && v_pc <= 0x80271A74 { f_802719f4(n); }
                        else                         if v_pc >= 0x80271A84 && v_pc <= 0x80271B0C { f_80271a84(n); }
                        else                         if v_pc >= 0x80271B2C && v_pc <= 0x80271BC4 { f_80271b2c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80271DAC {
                        if v_pc >= 0x80271BC8 && v_pc <= 0x80271C54 { f_80271bc8(n); }
                        else                         if v_pc >= 0x80271C74 && v_pc <= 0x80271CE4 { f_80271c74(n); }
                        else                         if v_pc >= 0x80271D04 && v_pc <= 0x80271D9C { f_80271d04(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80271DAC && v_pc <= 0x80271E44 { f_80271dac(n); }
                        else                         if v_pc >= 0x80271E50 && v_pc <= 0x80271EE4 { f_80271e50(n); }
                        else                         if v_pc >= 0x80271EF4 && v_pc <= 0x80271F60 { f_80271ef4(n); }
                        else                         if v_pc >= 0x80271FA4 && v_pc <= 0x80271FFC { f_80271fa4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80270028 || nxt > 0x80271FFC { return; }
    }
}

pub fn f_80270028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270028 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x1584)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1584), n.r[12] as u16);
                n.r[13] = n.r[12] & 0xFFFFu64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80270064;
                } else {
                    cur_pc = 0x8027004C;
                }
            }
            0x8027004C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80270064;
                } else {
                    cur_pc = 0x8027005C;
                }
            }
            0x8027005C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80270064u64;
                n.r[4] = 0x46u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x80270064 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80270084;
                } else {
                    cur_pc = 0x8027007C;
                }
            }
            0x8027007C => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802700CC; return;
                } else {
                    cur_pc = 0x80270084;
                }
            }
            0x80270084 => {
                cyc += 19;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x412C)) as i32 as i64 as u64;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x412C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x444E), n.r[16] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x412C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4450), n.r[16] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x412C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802700CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802700cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802700CC => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802700FCu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC544; return;
            }
            0x802700FC => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x6), n.r[25] as u8);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270174; return;
                } else {
                    cur_pc = 0x8027012C;
                }
            }
            0x8027012C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[12] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x2A), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80270160;
                } else {
                    cur_pc = 0x80270144;
                }
            }
            0x80270144 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x3Bu64;
                n.r[31] = 0xFFFFFFFF80270158u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80270158 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270174; return;
                } else {
                    cur_pc = 0x80270160;
                }
            }
            0x80270160 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x27u64;
                n.r[31] = 0xFFFFFFFF80270174u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270174(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270174 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x1470)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FF7C; return;
                } else {
                    cur_pc = 0x80270194;
                }
            }
            0x80270194 => {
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

pub fn f_802701a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802701A8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB7000000u64;
                n.r[14] = 0x205u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1402u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270228; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270228(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270228 => {
                cyc += 33;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = 0x500000u64;
                n.r[10] = n.r[10] | 0x4A50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFC120000u64;
                n.r[14] = n.r[14] | 0x1824u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF330000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.r[10] = n.r[10] | 0x1u64;
                n.cycles = cyc; n.pc = 0x802702A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802702a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802702A8 => {
                cyc += 23;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x4124));
                n.fpu_s(50, 0, 4, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027054C; return;
                } else {
                    cur_pc = 0x80270304;
                }
            }
            0x80270304 => {
                cyc += 18;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4120)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 8, 4, 0);
                n.r[24] = n.r[14] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4120), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x4038));
                n.fpu_mtc1(6, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.fpu_d(1, 16, 8, 10);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(32, 18, 16, 0);
                n.r[5] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF8027034Cu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8027034C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                n.cycles = cyc; n.pc = 0x80270350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270350(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270350 => {
                cyc += 31;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF99C0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_mtc1(8, n.r[11] as u32);
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_w(32, 4, 4);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 8, 8);
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 10);
                n.r[6] = n.fpu_mfc1(8);
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[7] = n.fpu_mfc1(10);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802703CCu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x802703CC => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270350; return; }
                    cur_pc = 0x80270350;
                } else {
                    cur_pc = 0x802703E0;
                }
            }
            0x802703E0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1470)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027054C; return;
                } else {
                    cur_pc = 0x802703F4;
                }
            }
            0x802703F4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), 0u32);
                n.cycles = cyc; n.pc = 0x802703F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802703f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802703F8 => {
                cyc += 32;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[13] as u32).wrapping_add(0xBC));
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x4120)) as u64;
                n.r[24] = n.fpu_mfc1(18);
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[24] as u32).wrapping_add(0xAC));
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                cur_pc = 0x80270474;
            }
            0x80270474 => {
                cyc += 2;
                n.r[12] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270478; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270478(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270478 => {
                cyc += 32;
                n.fpu_s(13, 4, 6, 0);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4120)) as u64;
                n.r[8] = n.fpu_mfc1(4);
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0xA), n.r[12] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x9C));
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x4120)) as u64;
                n.r[15] = n.fpu_mfc1(10);
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802704F4;
            }
            0x802704F4 => {
                cyc += 2;
                n.r[24] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802704F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802704f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802704F8 => {
                cyc += 13;
                n.r[11] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0xC), n.r[14] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802703F8; return;
                } else {
                    cur_pc = 0x8027052C;
                }
            }
            0x8027052C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[25] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802703F4; return;
                } else {
                    cur_pc = 0x8027054C;
                }
            }
            0x8027054C => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFD180000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[12] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9A00)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270574u64;
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270574(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270574 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5180000u64;
                n.r[8] = 0x7080000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[9] = 0x70F0000u64;
                n.r[9] = n.r[9] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802705F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802705f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802705F4 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5180000u64;
                n.r[8] = n.r[8] | 0x800u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0x30000u64;
                n.r[10] = n.r[10] | 0xC03Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[24] as u32);
                cur_pc = 0x80270674;
            }
            0x80270674 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270798; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027068C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027068c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027068C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270778; return;
                } else {
                    cur_pc = 0x802706B4;
                }
            }
            0x802706B4 => {
                cyc += 5;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802706C8u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270A54; return;
            }
            0x802706C8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270778; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802706D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802706d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802706D0 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[25] = 0x4300000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x4120)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.r[24] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[14] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.cycles = cyc; n.pc = 0x80270750; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270750(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270750 => {
                cyc += 11;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x80270778;
            }
            0x80270778 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1470)) as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[11] as u32);
                n.r[1] = if (n.r[11] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027068C; return;
                } else {
                    cur_pc = 0x80270798;
                }
            }
            0x80270798 => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFFD180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9E00)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802707E4u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802707e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802707E4 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5180000u64;
                n.r[25] = 0x7080000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = 0x70F0000u64;
                n.r[8] = n.r[8] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80270864; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270864(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270864 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5180000u64;
                n.r[25] = n.r[25] | 0x800u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[14] = 0x80000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = 0x30000u64;
                n.r[13] = n.r[13] | 0xC03Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                cur_pc = 0x802708E4;
            }
            0x802708E4 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x1470)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270A08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802708FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802708fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802708FC => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802709E8; return;
                } else {
                    cur_pc = 0x80270924;
                }
            }
            0x80270924 => {
                cyc += 5;
                n.r[12] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270938u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270A54; return;
            }
            0x80270938 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802709E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80270940; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270940(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270940 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = 0x4300000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x4120)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.r[12] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.cycles = cyc; n.pc = 0x802709C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802709c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802709C0 => {
                cyc += 11;
                n.r[25] = 0x141Eu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x802709E8;
            }
            0x802709E8 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x1470)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[24] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802708FC; return;
                } else {
                    cur_pc = 0x80270A08;
                }
            }
            0x80270A08 => {
                cyc += 19;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x4124));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270a54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270A54 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x7)) as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[14] as u8);
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x80270AD4;
                } else {
                    cur_pc = 0x80270A7C;
                }
            }
            0x80270A7C => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xB)) as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x30A8)) as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[5] = n.r[9] ^ n.r[10];
                n.r[5] = if n.r[5] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x80270AB4;
                } else {
                    cur_pc = 0x80270AAC;
                }
            }
            0x80270AAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80270AD8;
                } else {
                    cur_pc = 0x80270AB4;
                }
            }
            0x80270AB4 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[1] = 0xFFFFu64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x30A8)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270A7C; return; }
                    cur_pc = 0x80270A7C;
                } else {
                    cur_pc = 0x80270AD4;
                }
            }
            0x80270AD4 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80270AD8;
            }
            0x80270AD8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80270AE0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                let b_taken = n.r[4] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270D18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80270AF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270af8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270AF8 => {
                cyc += 3;
                n.r[24] = n.r8(n.r[4] as u32) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270D18; return;
                } else {
                    cur_pc = 0x80270B04;
                }
            }
            0x80270B04 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270BD4; return;
                } else {
                    cur_pc = 0x80270B18;
                }
            }
            0x80270B18 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x20u64;
                if b_taken {
                    cur_pc = 0x80270B5C;
                } else {
                    cur_pc = 0x80270B28;
                }
            }
            0x80270B28 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80270B5C;
                } else {
                    cur_pc = 0x80270B30;
                }
            }
            0x80270B30 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, 0u64 as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x20u64;
                if b_taken {
                    cur_pc = 0x80270B5C;
                } else {
                    cur_pc = 0x80270B54;
                }
            }
            0x80270B54 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270B30; return; }
                    cur_pc = 0x80270B30;
                } else {
                    cur_pc = 0x80270B5C;
                }
            }
            0x80270B5C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80270B88;
                } else {
                    cur_pc = 0x80270B6C;
                }
            }
            0x80270B6C => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[12] as u32);
                cur_pc = 0x80270B88;
            }
            0x80270B88 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x20u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270BC4; return;
                } else {
                    cur_pc = 0x80270B98;
                }
            }
            0x80270B98 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270BC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80270BA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270ba0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270BA0 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0x20u64;
                if b_taken {
                    cur_pc = 0x80270BC4;
                } else {
                    cur_pc = 0x80270BBC;
                }
            }
            0x80270BBC => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270BA0; return; }
                    cur_pc = 0x80270BA0;
                } else {
                    cur_pc = 0x80270BC4;
                }
            }
            0x80270BC4 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270B18; return;
                } else {
                    cur_pc = 0x80270BD4;
                }
            }
            0x80270BD4 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270D18; return;
                } else {
                    cur_pc = 0x80270BE4;
                }
            }
            0x80270BE4 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x2Du64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270D18; return;
                } else {
                    cur_pc = 0x80270BFC;
                }
            }
            0x80270BFC => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = if (n.r[5] as i64) < (68i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80270C3C;
                } else {
                    cur_pc = 0x80270C14;
                }
            }
            0x80270C14 => {
                cyc += 4;
                n.r[8] = ((n.r[5] as u32).wrapping_add(0xFFFFFF9D)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x14u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270C24;
                }
            }
            0x80270C24 => {
                cyc += 6;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[1] as u32).wrapping_sub(0x4030)) as i32 as i64 as u64;
                let j_tgt = n.r[8] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80270C3C => {
                cyc += 3;
                n.r[1] = 0x43u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CC0; return;
                } else {
                    cur_pc = 0x80270C48;
                }
            }
            0x80270C48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80270C50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270c50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270C50 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5DAC), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270C60;
                }
            }
            0x80270C60 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5DB0), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270C70;
                }
            }
            0x80270C70 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5DA8), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270C80;
                }
            }
            0x80270C80 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5DA4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270C90;
                }
            }
            0x80270C90 => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5DA0), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270CA0;
                }
            }
            0x80270CA0 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5D9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270CB0;
                }
            }
            0x80270CB0 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5D98), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270CD8; return;
                } else {
                    cur_pc = 0x80270CC0;
                }
            }
            0x80270CC0 => {
                cyc += 7;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5D94), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5D98), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80270CD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270cd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270CD8 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[1] = if (n.r[11] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80270D18;
                } else {
                    cur_pc = 0x80270D00;
                }
            }
            0x80270D00 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x2Du64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270BFC; return;
                } else {
                    cur_pc = 0x80270D18;
                }
            }
            0x80270D18 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80270D20 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x26C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0x10u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x270), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40F0), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E4), 0u32);
                n.r[4] = n.r[8];
                n.r[31] = 0xFFFFFFFF80270D74u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80270D74 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0x10u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270D88u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270d88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270D88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80270D90u64;
                n.r[4] = 0xFEu64;
                n.cycles = cyc; n.pc = 0x802DA610; return;
            }
            0x80270D90 => {
                cyc += 8;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x6E70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270DB0u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DA970; return;
            }
            0x80270DB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80270DB8u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80270DB8 => {
                cyc += 4;
                n.r[4] = 0x4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270DC8u64;
                n.r[6] = 0x29Bu64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x80270DC8 => {
                cyc += 4;
                n.r[4] = 0x9u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270DD8u64;
                n.r[6] = 0x29Cu64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x80270DD8 => {
                cyc += 4;
                n.r[4] = 0xEu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270DE8u64;
                n.r[6] = 0x29Du64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x80270DE8 => {
                cyc += 4;
                n.r[4] = 0xCu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270DF8u64;
                n.r[6] = 0x2A0u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x80270DF8 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = 0x29Au64;
                n.r[31] = 0xFFFFFFFF80270E08u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.cycles = cyc; n.pc = 0x802DAA50; return;
            }
            0x80270E08 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80270000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xF7C)) as i32 as i64 as u64;
                n.r[5] = 0x5u64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[7] = n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF80270E34u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270e34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270E34 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270E40u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x80270E40 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80270E50 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF80270E70u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80270E70 => {
                cyc += 19;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x260), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80270EBCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80270EBC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270ecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270ECC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.r[4] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80270EF4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80270EF4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80270F5C;
                } else {
                    cur_pc = 0x80270F04;
                }
            }
            0x80270F04 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    cur_pc = 0x80270F40;
                } else {
                    cur_pc = 0x80270F14;
                }
            }
            0x80270F14 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80270F2C;
                } else {
                    cur_pc = 0x80270F20;
                }
            }
            0x80270F20 => {
                cyc += 3;
                n.r[10] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80270F5C;
                } else {
                    cur_pc = 0x80270F2C;
                }
            }
            0x80270F2C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x260), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80270F5C;
                } else {
                    cur_pc = 0x80270F40;
                }
            }
            0x80270F40 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270F04; return; }
                    cur_pc = 0x80270F04;
                } else {
                    cur_pc = 0x80270F5C;
                }
            }
            0x80270F5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80270F64u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80270F64 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80270F74 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[4] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80270f7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80270F7C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                cur_pc = 0x80270F94;
            }
            0x80270F94 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80270FA4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80270FA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80270FACu64;
                n.cycles = cyc; n.pc = 0x802A1320; return;
            }
            0x80270FAC => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x1000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271084; return;
                } else {
                    cur_pc = 0x80270FB8;
                }
            }
            0x80270FB8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80270FEC;
                } else {
                    cur_pc = 0x80270FC8;
                }
            }
            0x80270FC8 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x29Du64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80270FDCu64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80270FDC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80270FC8; return; }
                    cur_pc = 0x80270FC8;
                } else {
                    cur_pc = 0x80270FEC;
                }
            }
            0x80270FEC => {
                cyc += 5;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40F0), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF80271000u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80271000 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271008u64;
                n.cycles = cyc; n.pc = 0x802DAAC0; return;
            }
            0x80271008 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC020)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027101Cu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027101c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027101C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271024u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x80271024 => {
                cyc += 15;
                n.r[12] = 0xFFFFFFFFA4100000u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFA4100000u64;
                n.r[6] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFA4100000u64;
                n.r[7] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFA4100000u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFA4040000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC028)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271060u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271060 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271068u64;
                n.cycles = cyc; n.pc = 0x802DAAC0; return;
            }
            0x80271068 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC058)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027107Cu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027107C => {
                cyc += 2;
                if cyc < n.next_event { cyc = n.next_event; }
                n.cycles = cyc; n.pc = 0x8027107C; return;
            }
            0x80271084 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFD66)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027127C; return;
                } else {
                    cur_pc = 0x80271098;
                }
            }
            0x80271098 => {
                cyc += 6;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_sub(0x3B54)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802710b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802710B0 => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4048)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4048), n.r[12] as u32);
                n.r[1] = 0x1E0u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.hi;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80271104;
                } else {
                    cur_pc = 0x802710D8;
                }
            }
            0x802710D8 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40FC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4100)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x40F4)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4104), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x4108), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40F8), n.r[24] as u32);
                cur_pc = 0x80271104;
            }
            0x80271104 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027110Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271358; return;
            }
            0x8027110C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    cur_pc = 0x80271114;
                }
            }
            0x80271114 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027111Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802712FC; return;
            }
            0x8027111C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    cur_pc = 0x80271124;
                }
            }
            0x80271124 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027112Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802715DC; return;
            }
            0x8027112C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    cur_pc = 0x80271134;
                }
            }
            0x80271134 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027113Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271904; return;
            }
            0x8027113C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80271144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271144 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x406C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x4070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027115Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x8027115C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    cur_pc = 0x80271164;
                }
            }
            0x80271164 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80271198;
                } else {
                    cur_pc = 0x80271174;
                }
            }
            0x80271174 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x29Du64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80271188u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80271188 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80271174; return; }
                    cur_pc = 0x80271174;
                } else {
                    cur_pc = 0x80271198;
                }
            }
            0x80271198 => {
                cyc += 5;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40F0), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF802711ACu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x802711AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802711B4u64;
                n.cycles = cyc; n.pc = 0x802DAAC0; return;
            }
            0x802711B4 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC060)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802711C8u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802711C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802711D0u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802711d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802711D0 => {
                cyc += 15;
                n.r[13] = 0xFFFFFFFFA4100000u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFA4100000u64;
                n.r[6] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFA4100000u64;
                n.r[7] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFA4100000u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFA4040000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC064)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027120Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027120C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271214u64;
                n.cycles = cyc; n.pc = 0x802DAAC0; return;
            }
            0x80271214 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC094)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271228u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271228 => {
                cyc += 2;
                if cyc < n.next_event { cyc = n.next_event; }
                n.cycles = cyc; n.pc = 0x80271228; return;
            }
            0x80271230 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8027123Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC098)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027123C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271244u64;
                n.cycles = cyc; n.pc = 0x802DAAD0; return;
            }
            0x80271244 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027124Cu64;
                n.r[16] = n.r[2];
                n.cycles = cyc; n.pc = 0x802DAB10; return;
            }
            0x8027124C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027126C; return;
                } else {
                    cur_pc = 0x80271254;
                }
            }
            0x80271254 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027125Cu64;
                n.cycles = cyc; n.pc = 0x802DAAD0; return;
            }
            0x8027125C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271264u64;
                n.r[16] = n.r[2];
                n.cycles = cyc; n.pc = 0x802DAB10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271264(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271264 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271254; return;
                } else {
                    cur_pc = 0x8027126C;
                }
            }
            0x8027126C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271274u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x80271274 => {
                cyc += 2;
                if cyc < n.next_event { cyc = n.next_event; }
                n.cycles = cyc; n.pc = 0x80271274; return;
            }
            0x8027127C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271288u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802712B4; return;
            }
            0x80271288 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270F94; return;
                } else {
                    cur_pc = 0x80271290;
                }
            }
            0x80271290 => {
                cyc += 9;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802712B4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802712D0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271C24; return;
            }
            0x802712D0 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802712EC;
                } else {
                    cur_pc = 0x802712E0;
                }
            }
            0x802712E0 => {
                cyc += 3;
                n.r[4] = n.r[14];
                n.r[31] = 0xFFFFFFFF802712ECu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80271CE4; return;
            }
            0x802712EC => {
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

pub fn f_802712fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802712FC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80271328;
                } else {
                    cur_pc = 0x80271318;
                }
            }
            0x80271318 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271320u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x80271E88; return;
            }
            0x80271320 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80271348;
                } else {
                    cur_pc = 0x80271328;
                }
            }
            0x80271328 => {
                cyc += 8;
                n.r[24] = 0x0u64;
                n.r[25] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4100), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x40FC), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271348u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80271CE4; return;
            }
            0x80271348 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271358 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x284), n.r[24] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80271398;
                } else {
                    cur_pc = 0x80271388;
                }
            }
            0x80271388 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x280), n.r[10] as u32);
                cur_pc = 0x80271398;
            }
            0x80271398 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802713A0u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802713a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802713A0 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x40E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40C8), n.r[2] as u32);
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40C4), n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x8027141C;
                } else {
                    cur_pc = 0x802713B8;
                }
            }
            0x802713B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802713C0u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAB50; return;
            }
            0x802713C0 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x40EC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E8), n.r[12] as u32);
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0x8u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802713ECu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40EC), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x802713EC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40E4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80271410;
                } else {
                    cur_pc = 0x80271400;
                }
            }
            0x80271400 => {
                cyc += 4;
                n.r[4] = n.r[25];
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271410u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80271F48; return;
            }
            0x80271410 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271464; return;
                } else {
                    cur_pc = 0x8027141C;
                }
            }
            0x8027141C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271424u64;
                n.cycles = cyc; n.pc = 0x802DAAD0; return;
            }
            0x80271424 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027142Cu64;
                n.r[16] = n.r[2];
                n.cycles = cyc; n.pc = 0x802DAB10; return;
            }
            0x8027142C => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271464; return;
                } else {
                    cur_pc = 0x80271434;
                }
            }
            0x80271434 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027143Cu64;
                n.cycles = cyc; n.pc = 0x802DAAC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027143c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027143C => {
                cyc += 3;
                n.r[9] = n.r[2] & 0x2u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80271464;
                } else {
                    cur_pc = 0x80271448;
                }
            }
            0x80271448 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271450u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271450 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[4] = 0x4u64;
                n.w32((n.r[10] as u32).wrapping_add(0x288), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80271464u64;
                n.w32((n.r[10] as u32).wrapping_add(0x28C), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x80271464 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271528; return;
                } else {
                    cur_pc = 0x80271478;
                }
            }
            0x80271478 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8027148Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8027148C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802714B8;
                } else {
                    cur_pc = 0x80271498;
                }
            }
            0x80271498 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC130)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC0EC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC0C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802714B8u64;
                n.r[7] = 0x1BDu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802714B8 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.divu(n.r[13] as u32, n.r[25] as u32);
                n.r[14] = n.hi;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802714E0;
                } else {
                    cur_pc = 0x802714DC;
                }
            }
            0x802714DC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802714DC); return;
            }
            0x802714E0 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802714FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802714E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802714e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802714E8 => {
                cyc += 3;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF802714F4u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x80271C24; return;
            }
            0x802714F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80271510;
                } else {
                    cur_pc = 0x802714FC;
                }
            }
            0x802714FC => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80271510u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80271510 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271478; return;
                } else {
                    cur_pc = 0x80271528;
                }
            }
            0x80271528 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[11] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80271584;
                } else {
                    cur_pc = 0x80271538;
                }
            }
            0x80271538 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[25] = n.r[13] & 0x1u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80271584;
                } else {
                    cur_pc = 0x80271548;
                }
            }
            0x80271548 => {
                cyc += 15;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0x40000u64;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = 0x5u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[7] = n.r[7] | 0x45C0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBF78)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80271584u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802DABA0; return;
            }
            0x80271584 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802715C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80271594; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271594(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271594 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802715B8;
                } else {
                    cur_pc = 0x802715A8;
                }
            }
            0x802715A8 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = 0x29Au64;
                n.r[31] = 0xFFFFFFFF802715B8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802715B8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80271594; return; }
                    cur_pc = 0x80271594;
                } else {
                    cur_pc = 0x802715C8;
                }
            }
            0x802715C8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802715DC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80271618;
                } else {
                    cur_pc = 0x802715F8;
                }
            }
            0x802715F8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC174)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC164)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC138)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271618u64;
                n.r[7] = 0x1F2u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271618 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[24] as u32).wrapping_add(0x274), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802717B4; return;
                } else {
                    cur_pc = 0x8027163C;
                }
            }
            0x8027163C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271644u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271644 => {
                cyc += 17;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x410C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4110)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[1] = if n.r[3] < n.r[11] { 1 } else { 0 };
                n.r[12] = ((n.r[2] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[3] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40FC), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x4100), n.r[12] as u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40FC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4100)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    cur_pc = 0x80271698;
                } else {
                    cur_pc = 0x80271688;
                }
            }
            0x80271688 => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x6471u64;
                n.r[1] = if n.r[15] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802716AC;
                } else {
                    cur_pc = 0x80271698;
                }
            }
            0x80271698 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC17C)) as i32 as i64 as u64;
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF802716ACu64;
                n.r[7] = n.r[15];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802716AC => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4108)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4100)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[1] = if n.r[24] < n.r[8] { 1 } else { 0 };
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4104)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x40FC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802716F0; return;
                } else {
                    cur_pc = 0x802716D4;
                }
            }
            0x802716D4 => {
                cyc += 3;
                n.r[1] = if n.r[8] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[9] < n.r[25] { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802716E4;
                } else {
                    cur_pc = 0x802716E0;
                }
            }
            0x802716E0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802716F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802716E8; return;
                }
            }
            0x802716E4 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x802716E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802716e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802716E8 => {
                cyc += 3;
                n.w32((n.r[1] as u32).wrapping_sub(0x4108), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x4104), n.r[25] as u32);
                cur_pc = 0x802716F0;
            }
            0x802716F0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802716FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAC80; return;
            }
            0x802716FC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8027172C;
                } else {
                    cur_pc = 0x80271704;
                }
            }
            0x80271704 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0x2u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[13] | 0x4u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027172Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271A84; return;
            }
            0x8027172C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8027175C;
                } else {
                    cur_pc = 0x8027173C;
                }
            }
            0x8027173C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC1DC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC1C8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC19C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027175Cu64;
                n.r[7] = 0x21Au64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027175C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802717A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027176C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027176c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027176C => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4104)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4108)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x40FC)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x4100)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC1E4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF802717A0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802717A0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802717ACu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80271CE4; return;
            }
            0x802717AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802718F4; return;
                } else {
                    cur_pc = 0x802717B4;
                }
            }
            0x802717B4 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0x40u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271824; return;
                } else {
                    cur_pc = 0x802717C8;
                }
            }
            0x802717C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802717D0u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x802717D0 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x294)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[13] < n.r[9] { 1 } else { 0 };
                n.r[4] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80271808u64;
                n.r[5] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271808(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271808 => {
                cyc += 7;
                n.r[24] = n.r[3];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40DC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5D90), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80271868;
                } else {
                    cur_pc = 0x80271824;
                }
            }
            0x80271824 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80271868;
                } else {
                    cur_pc = 0x80271838;
                }
            }
            0x80271838 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271840u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271840 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40B4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40B8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40B0), n.r[2] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x40AC), n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40BC), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x40C0), n.r[14] as u32);
                cur_pc = 0x80271868;
            }
            0x80271868 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = 0x2u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[9] | 0x4u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802718B4; return;
                } else {
                    cur_pc = 0x80271894;
                }
            }
            0x80271894 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC240)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC22C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802718B4u64;
                n.r[7] = 0x230u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802718b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802718B4 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802718C0u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271A84; return;
            }
            0x802718C0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802718F4;
                } else {
                    cur_pc = 0x802718C8;
                }
            }
            0x802718C8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802718F4;
                } else {
                    cur_pc = 0x802718D8;
                }
            }
            0x802718D8 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x47u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x802718F4;
                } else {
                    cur_pc = 0x802718E8;
                }
            }
            0x802718E8 => {
                cyc += 3;
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF802718F4u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80271CE4; return;
            }
            0x802718F4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271904 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271940; return;
                } else {
                    cur_pc = 0x80271920;
                }
            }
            0x80271920 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC284)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC274)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC248)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271940u64;
                n.r[7] = 0x24Au64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271940(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271940 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32((n.r[24] as u32).wrapping_add(0x278), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] | 0x8u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x40EC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[13];
                if b_taken {
                    cur_pc = 0x802719AC;
                } else {
                    cur_pc = 0x80271978;
                }
            }
            0x80271978 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0xFE7u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF9BFF0000u64;
                n.r[1] = n.r[1] | 0x80B0u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x802719AC;
                } else {
                    cur_pc = 0x802719A4;
                }
            }
            0x802719A4 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802719F4; return;
                } else {
                    cur_pc = 0x802719AC;
                }
            }
            0x802719AC => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E4), 0u32);
                n.r[31] = 0xFFFFFFFF802719C0u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAB50; return;
            }
            0x802719C0 => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x40EC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E8), n.r[10] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0x8u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802719ECu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40EC), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x802719EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802719F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802719f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802719F4 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E4), n.r[13] as u32);
                cur_pc = 0x80271A00;
            }
            0x80271A00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271A08u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271A08 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[24] as u32).wrapping_add(0x28C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[15] < n.r[11] { 1 } else { 0 };
                n.r[4] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80271A40u64;
                n.r[5] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80271A40 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[25] = n.r[3];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40E0), n.r[25] as u32);
                n.r[1] = 0x3u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80271A68;
                } else {
                    cur_pc = 0x80271A60;
                }
            }
            0x80271A60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271A68u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80271A68 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271A74u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80271A84; return;
            }
            0x80271A74 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271a84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271A84 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) >> 2) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0x40u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80271ADC;
                } else {
                    cur_pc = 0x80271ACC;
                }
            }
            0x80271ACC => {
                cyc += 5;
                n.r[13] = n.r[24] & 0x1u64;
                n.r[15] = n.r[9] & 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                cur_pc = 0x80271ADC;
            }
            0x80271ADC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271C08; return;
                } else {
                    cur_pc = 0x80271AEC;
                }
            }
            0x80271AEC => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271B54; return;
                } else {
                    cur_pc = 0x80271AFC;
                }
            }
            0x80271AFC => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271B2C; return;
                } else {
                    cur_pc = 0x80271B0C;
                }
            }
            0x80271B0C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC2C8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC2B8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC28C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271B2Cu64;
                n.r[7] = 0x27Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271b2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271B2C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[12] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x268), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80271B54;
                } else {
                    cur_pc = 0x80271B4C;
                }
            }
            0x80271B4C => {
                cyc += 3;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x270), n.r[25] as u32);
                cur_pc = 0x80271B54;
            }
            0x80271B54 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271BF8; return;
                } else {
                    cur_pc = 0x80271B64;
                }
            }
            0x80271B64 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40E4)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80271B84;
                } else {
                    cur_pc = 0x80271B74;
                }
            }
            0x80271B74 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271BF8; return;
                } else {
                    cur_pc = 0x80271B84;
                }
            }
            0x80271B84 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[13] & 0x40u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80271BB0;
                } else {
                    cur_pc = 0x80271B98;
                }
            }
            0x80271B98 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271BA8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80271F48; return;
            }
            0x80271BA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271BC8; return;
                } else {
                    cur_pc = 0x80271BB0;
                }
            }
            0x80271BB0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271BC4u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80271BC4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x80271BC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271bc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271BC8 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80271BF8;
                } else {
                    cur_pc = 0x80271BD8;
                }
            }
            0x80271BD8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC304)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC2FC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC2D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271BF8u64;
                n.r[7] = 0x289u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271BF8 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4044), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80271C10;
                } else {
                    cur_pc = 0x80271C08;
                }
            }
            0x80271C08 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4044), 0u32);
                cur_pc = 0x80271C10;
            }
            0x80271C10 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x4044)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271C24 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271C74; return;
                } else {
                    cur_pc = 0x80271C48;
                }
            }
            0x80271C48 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271C74; return;
                } else {
                    cur_pc = 0x80271C54;
                }
            }
            0x80271C54 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC364)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC338)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC30C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271C74u64;
                n.r[7] = 0x29Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271c74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271C74 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80271CA4;
                } else {
                    cur_pc = 0x80271C84;
                }
            }
            0x80271C84 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x26C)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x26C), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80271CC0;
                } else {
                    cur_pc = 0x80271CA4;
                }
            }
            0x80271CA4 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x270)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x270), n.r[15] as u32);
                cur_pc = 0x80271CC0;
            }
            0x80271CC0 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0x2u64;
                n.w32(n.r[8] as u32, 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271CE4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271D24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80271D04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271d04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271D04 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC3A8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC398)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC36C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271D24u64;
                n.r[7] = 0x2B8u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271D24 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271DAC; return;
                } else {
                    cur_pc = 0x80271D30;
                }
            }
            0x80271D30 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80271D60;
                } else {
                    cur_pc = 0x80271D40;
                }
            }
            0x80271D40 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC3E0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC3DC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC3B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271D60u64;
                n.r[7] = 0x2BDu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271D60 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271E78; return;
                } else {
                    cur_pc = 0x80271D6C;
                }
            }
            0x80271D6C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x264), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80271D94;
                } else {
                    cur_pc = 0x80271D8C;
                }
            }
            0x80271D8C => {
                cyc += 3;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x26C), n.r[15] as u32);
                cur_pc = 0x80271D94;
            }
            0x80271D94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271D9Cu64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271D9C => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40B8), n.r[2] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40B4), n.r[3] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271E2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80271DAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271dac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271DAC => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x5D90)) as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80271E2C;
                } else {
                    cur_pc = 0x80271DC4;
                }
            }
            0x80271DC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80271DCCu64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271DCC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x290), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80271DDCu64;
                n.w32((n.r[9] as u32).wrapping_add(0x294), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271DDC => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x40C4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x40C8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[13] < n.r[11] { 1 } else { 0 };
                n.r[4] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80271E18u64;
                n.r[5] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80271E18 => {
                cyc += 6;
                n.r[14] = n.r[3];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x40D4), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5D90), 0u64 as u8);
                cur_pc = 0x80271E2C;
            }
            0x80271E2C => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271E44u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAE1C; return;
            }
            0x80271E44 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271E50u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DAF7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271E50 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x274), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0x40u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80271E78;
                } else {
                    cur_pc = 0x80271E70;
                }
            }
            0x80271E70 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x278), n.r[9] as u32);
                cur_pc = 0x80271E78;
            }
            0x80271E78 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271E88 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0x2u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80271ECC;
                } else {
                    cur_pc = 0x80271EAC;
                }
            }
            0x80271EAC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC440)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC414)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC3E8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271ECCu64;
                n.r[7] = 0x2DFu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271ECC => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271F38; return;
                } else {
                    cur_pc = 0x80271EE4;
                }
            }
            0x80271EE4 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80271F14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80271EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271ef4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271EF4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC4A4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC474)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC448)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271F14u64;
                n.r[7] = 0x2E3u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80271F14 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = 0x3u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271F28u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271F28 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4110), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80271F38u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x410C), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802DAFC0; return;
            }
            0x80271F38 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271F48 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF80271F60u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80271F60 => {
                cyc += 17;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40C4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0x50000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40C8)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xF852u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < n.r[1] { 1 } else { 0 };
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < n.r[3] { 1 } else { 0 };
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF80271FA4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80271fa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80271FA4 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80271FC0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80271FC0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80271FD0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x403C)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5760)) as i32 as i64 as u64;
                cur_pc = 0x80271FE0;
            }
            0x80271FE0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[6] & 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[4] as u32);
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027200C; return;
                } else {
                    cur_pc = 0x80271FFC;
                }
            }
            0x80271FFC => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802729E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027200C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

