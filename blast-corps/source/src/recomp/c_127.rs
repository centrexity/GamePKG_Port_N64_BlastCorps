// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802E4A24 {
            if v_pc < 0x802E4554 {
                if v_pc < 0x802E4250 {
                    if v_pc >= 0x802E401C && v_pc <= 0x802E4068 { f_802e401c(n); }
                    else                     if v_pc >= 0x802E4080 && v_pc <= 0x802E4118 { f_802e4080(n); }
                    else                     if v_pc >= 0x802E4120 && v_pc <= 0x802E4198 { f_802e4120(n); }
                    else                     if v_pc >= 0x802E41A8 && v_pc <= 0x802E4244 { f_802e41a8(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc < 0x802E4374 {
                        if v_pc >= 0x802E4250 && v_pc <= 0x802E429C { f_802e4250(n); }
                        else                         if v_pc >= 0x802E42C8 && v_pc <= 0x802E4340 { f_802e42c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E4374 && v_pc <= 0x802E43D0 { f_802e4374(n); }
                        else                         if v_pc >= 0x802E4400 && v_pc <= 0x802E4458 { f_802e4400(n); }
                        else                         if v_pc >= 0x802E44A8 && v_pc <= 0x802E4540 { f_802e44a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E478C {
                    if v_pc >= 0x802E4554 && v_pc <= 0x802E45C0 { f_802e4554(n); }
                    else                     if v_pc >= 0x802E45E0 && v_pc <= 0x802E4668 { f_802e45e0(n); }
                    else                     if v_pc >= 0x802E4670 && v_pc <= 0x802E46D4 { f_802e4670(n); }
                    else                     if v_pc >= 0x802E471C && v_pc <= 0x802E4778 { f_802e471c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc < 0x802E4878 {
                        if v_pc >= 0x802E478C && v_pc <= 0x802E478C { f_802e478c(n); }
                        else                         if v_pc >= 0x802E47E8 && v_pc <= 0x802E4850 { f_802e47e8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E4878 && v_pc <= 0x802E4900 { f_802e4878(n); }
                        else                         if v_pc >= 0x802E4914 && v_pc <= 0x802E4914 { f_802e4914(n); }
                        else                         if v_pc >= 0x802E4970 && v_pc <= 0x802E49EC { f_802e4970(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802E4EF8 {
                if v_pc < 0x802E4C04 {
                    if v_pc >= 0x802E4A24 && v_pc <= 0x802E4A7C { f_802e4a24(n); }
                    else                     if v_pc >= 0x802E4A9C && v_pc <= 0x802E4A9C { f_802e4a9c(n); }
                    else                     if v_pc >= 0x802E4B1C && v_pc <= 0x802E4B1C { f_802e4b1c(n); }
                    else                     if v_pc >= 0x802E4B78 && v_pc <= 0x802E4BF8 { f_802e4b78(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc < 0x802E4D40 {
                        if v_pc >= 0x802E4C04 && v_pc <= 0x802E4CA4 { f_802e4c04(n); }
                        else                         if v_pc >= 0x802E4CB0 && v_pc <= 0x802E4D34 { f_802e4cb0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E4D40 && v_pc <= 0x802E4DBC { f_802e4d40(n); }
                        else                         if v_pc >= 0x802E4DD8 && v_pc <= 0x802E4E60 { f_802e4dd8(n); }
                        else                         if v_pc >= 0x802E4E68 && v_pc <= 0x802E4EA8 { f_802e4e68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E5164 {
                    if v_pc >= 0x802E4EF8 && v_pc <= 0x802E4F90 { f_802e4ef8(n); }
                    else                     if v_pc >= 0x802E4F94 && v_pc <= 0x802E5020 { f_802e4f94(n); }
                    else                     if v_pc >= 0x802E5034 && v_pc <= 0x802E50C8 { f_802e5034(n); }
                    else                     if v_pc >= 0x802E50CC && v_pc <= 0x802E5148 { f_802e50cc(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc < 0x802E52A4 {
                        if v_pc >= 0x802E5164 && v_pc <= 0x802E5200 { f_802e5164(n); }
                        else                         if v_pc >= 0x802E5210 && v_pc <= 0x802E5288 { f_802e5210(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E52A4 && v_pc <= 0x802E5328 { f_802e52a4(n); }
                        else                         if v_pc >= 0x802E532C && v_pc <= 0x802E53B8 { f_802e532c(n); }
                        else                         if v_pc >= 0x802E53C8 && v_pc <= 0x802E54E0 { f_802e53c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802E401C || nxt > 0x802E54E0 { return; }
    }
}

pub fn f_802e401c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E401C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[5];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4024 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[6] = n.r[4];
                n.r[31] = 0xFFFFFFFF802E4038u64;
                n.r[7] = n.r[5];
                n.cycles = cyc; n.pc = 0x802E3FD8; return;
            }
            0x802E4038 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[2];
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[1] = 0xFFu64;
                n.r[24] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[2] = n.r[4];
                let b_taken = n.r[4] != n.r[1];
                n.r[5] = n.r[4] & 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4120; return;
                } else {
                    cur_pc = 0x802E4068;
                }
            }
            0x802E4068 => {
                cyc += 6;
                n.r[2] = n.r8(n.r[24] as u32) as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x51u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[25] as u32);
                let b_taken = n.r[2] != n.r[1];
                n.r[8] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E40E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4080; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4080 => {
                cyc += 26;
                n.r[14] = 0x3u64;
                n.w16(n.r[7] as u32, n.r[14] as u16);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0x8), n.r[5] as u8);
                n.w8((n.r[7] as u32).wrapping_add(0x9), n.r[8] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[3] as u32) as u64;
                n.r[15] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0xA), n.r[2] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[24] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0xB), n.r[4] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[3] as u32) as u64;
                n.r[25] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0xC), n.r[5] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[14] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[7] as u32).wrapping_add(0xD), n.r[4] as u8);
                if b_taken {
                    cur_pc = 0x802E4118;
                } else {
                    cur_pc = 0x802E40E8;
                }
            }
            0x802E40E8 => {
                cyc += 3;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[2] != n.r[1];
                n.r[15] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802E4118;
                } else {
                    cur_pc = 0x802E40F4;
                }
            }
            0x802E40F4 => {
                cyc += 10;
                n.w16(n.r[7] as u32, n.r[15] as u16);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0x8), n.r[5] as u8);
                n.w8((n.r[7] as u32).wrapping_add(0x9), n.r[8] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[24] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0xA), n.r[4] as u8);
                cur_pc = 0x802E4118;
            }
            0x802E4118 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[6] as u32).wrapping_add(0x1A), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4198; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4120; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4120 => {
                cyc += 5;
                n.r[25] = 0x1u64;
                n.r[14] = n.r[2] & 0x80u64;
                n.w16(n.r[7] as u32, n.r[25] as u16);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802E4154;
                } else {
                    cur_pc = 0x802E4134;
                }
            }
            0x802E4134 => {
                cyc += 8;
                n.w8((n.r[7] as u32).wrapping_add(0x8), n.r[5] as u8);
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[15] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.w8((n.r[7] as u32).wrapping_add(0x9), n.r[4] as u8);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[6] as u32).wrapping_add(0x1A), n.r[5] as u16);
                if b_taken {
                    cur_pc = 0x802E4160;
                } else {
                    cur_pc = 0x802E4154;
                }
            }
            0x802E4154 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[6] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x9), n.r[4] as u8);
                n.w8((n.r[7] as u32).wrapping_add(0x8), n.r[24] as u8);
                cur_pc = 0x802E4160;
            }
            0x802E4160 => {
                cyc += 5;
                n.r[2] = n.r8((n.r[7] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0xC0u64;
                n.r[25] = n.r[2] & 0xF0u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0xD0u64;
                if b_taken {
                    cur_pc = 0x802E4194;
                } else {
                    cur_pc = 0x802E4174;
                }
            }
            0x802E4174 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.w8((n.r[7] as u32).wrapping_add(0xA), 0u64 as u8);
                    cur_pc = 0x802E4198;
                } else {
                    cur_pc = 0x802E417C;
                }
            }
            0x802E417C => {
                cyc += 6;
                n.r[3] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r8(n.r[3] as u32) as u64;
                n.r[14] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[7] as u32).wrapping_add(0xA), n.r[4] as u8);
                if b_taken {
                    cur_pc = 0x802E4198;
                } else {
                    cur_pc = 0x802E4194;
                }
            }
            0x802E4194 => {
                cyc += 2;
                n.w8((n.r[7] as u32).wrapping_add(0xA), 0u64 as u8);
                cur_pc = 0x802E4198;
            }
            0x802E4198 => {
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

pub fn f_802e41a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E41A8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[16] = n.r[4];
                n.r[17] = n.r[6];
                n.r[23] = n.r[5];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                let b_taken = n.r[6] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                if b_taken {
                    cur_pc = 0x802E41F8;
                } else {
                    cur_pc = 0x802E41E0;
                }
            }
            0x802E41E0 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w16((n.r[5] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w32((n.r[5] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[5] as u32).wrapping_add(0x8), 0u32);
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[5] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E429C; return;
                } else {
                    cur_pc = 0x802E41F8;
                }
            }
            0x802E41F8 => {
                cyc += 15;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[19] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[18] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x1A), 0u64 as u16);
                n.w32((n.r[16] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[20] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E4230;
            }
            0x802E4230 => {
                cyc += 5;
                n.r[21] = n.r16((n.r[16] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[22] = n.r[2];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802E4244u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802E4024; return;
            }
            0x802E4244 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x50)) as i16 as i64 as u64;
                let b_taken = n.r[9] != n.r[19];
                if b_taken {
                    n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E4264; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4250; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4250(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4250 => {
                cyc += 4;
                n.r[20] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[21] = n.r16((n.r[16] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[22] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4270;
                } else {
                    cur_pc = 0x802E4260;
                }
            }
            0x802E4260 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802E4264;
            }
            0x802E4264 => {
                cyc += 3;
                n.r[1] = if n.r[2] < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[20] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E4230; return;
                } else {
                    cur_pc = 0x802E4270;
                }
            }
            0x802E4270 => {
                cyc += 12;
                n.w32(n.r[23] as u32, n.r[20] as u32);
                n.w16((n.r[23] as u32).wrapping_add(0xC), n.r[21] as u16);
                n.w32((n.r[23] as u32).wrapping_add(0x4), n.r[22] as u32);
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x1A), n.r[12] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0xC), n.r[13] as u32);
                cur_pc = 0x802E429C;
            }
            0x802E429C => {
                cyc += 11;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e42c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E42C8 => {
                cyc += 14;
                n.fpu_mtc1(12, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x1CB0));
                n.r[14] = n.r16((n.r[4] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.fpu_s(33, 4, 12, 0);
                n.r[1] = 0x41F00000u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_mtc1(10, n.r[14] as u32);
                n.fpu_mtc1(4, n.r[6] as u32);
                n.fpu_w(33, 16, 10);
                n.fpu_w(33, 6, 4);
                n.fpu_d(2, 18, 8, 16);
                let b_taken = (n.r[6] as i64) >= 0;
                if b_taken {
                    n.fpu_d(3, 8, 18, 6);
                    cur_pc = 0x802E4314;
                } else {
                    cur_pc = 0x802E4300;
                }
            }
            0x802E4300 => {
                cyc += 6;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(0, 6, 6, 10);
                n.fpu_d(3, 8, 18, 6);
                cur_pc = 0x802E4314;
            }
            0x802E4314 => {
                cyc += 11;
                n.r[2] = 0x1u64;
                n.r[1] = 0x41E00000u64;
                n.r[15] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(36, 16, 8, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[2] = n.fpu_mfc1(16);
                    n.cycles = cyc; n.pc = 0x802E4394; return;
                } else {
                    cur_pc = 0x802E4340;
                }
            }
            0x802E4340 => {
                cyc += 13;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.fpu_d(1, 16, 8, 16);
                n.fpu_ctc1(31, n.r[2] as u32);
                n.fpu_d(36, 16, 16, 0);
                n.r[2] = n.fpu_cfc1(31);
                n.r[2] = n.r[2] & 0x78u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.fpu_ctc1(31, n.r[15] as u32);
                    n.cycles = cyc; n.pc = 0x802E4388; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4374; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4374 => {
                cyc += 4;
                n.r[2] = n.fpu_mfc1(16);
                n.fpu_ctc1(31, n.r[15] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[2] | n.r[1];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4384 => {
                cyc += 2;
                n.fpu_ctc1(31, n.r[15] as u32);
                cur_pc = 0x802E4388;
            }
            0x802E4388 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4390 => {
                cyc += 2;
                n.r[2] = n.fpu_mfc1(16);
                cur_pc = 0x802E4394;
            }
            0x802E4394 => {
                cyc += 3;
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    n.fpu_ctc1(31, n.r[15] as u32);
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E4388; return; }
                    cur_pc = 0x802E4388;
                } else {
                    cur_pc = 0x802E43A0;
                }
            }
            0x802E43A0 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[15] as u32);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E43AC => {
                cyc += 6;
                n.fpu_mtc1(4, n.r[5] as u32);
                n.fpu_mtc1(8, n.r[6] as u32);
                n.r[1] = 0x4F800000u64;
                n.fpu_w(32, 6, 4);
                let b_taken = (n.r[6] as i64) >= 0;
                n.fpu_w(32, 10, 8);
                if b_taken {
                    cur_pc = 0x802E43D0;
                } else {
                    cur_pc = 0x802E43C4;
                }
            }
            0x802E43C4 => {
                cyc += 4;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                cur_pc = 0x802E43D0;
            }
            0x802E43D0 => {
                cyc += 12;
                n.r[14] = n.r16((n.r[4] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.fpu_s(2, 18, 6, 10);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(8, n.r[14] as u32);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1CA8));
                n.fpu_w(32, 16, 8);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(2, 18, 6, 10);
                n.fpu_d(3, 8, 4, 18);
                let j_tgt = n.r[31] as u32;
                n.fpu_d(32, 0, 8, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4400(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4400 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r[4];
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[2] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[8] = n.r[5];
                if b_taken {
                    cur_pc = 0x802E4430;
                } else {
                    cur_pc = 0x802E4428;
                }
            }
            0x802E4428 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x802E4448;
                } else {
                    cur_pc = 0x802E4430;
                }
            }
            0x802E4430 => {
                cyc += 3;
                n.r[7] = n.r[2];
                n.r[31] = 0xFFFFFFFF802E443Cu64;
                n.r[4] = n.r[6];
                n.cycles = cyc; n.pc = 0x802E3FD8; return;
            }
            0x802E443C => {
                cyc += 4;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[7] as u32);
                n.r[2] = 0x1u64;
                cur_pc = 0x802E4448;
            }
            0x802E4448 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4458 => {
                cyc += 20;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[5] as u32) as u64;
                n.r[15] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[14] = ((n.r[3] as u32) << 24) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[3] = n.r[14] | n.r[25];
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[25] as u32) as u64;
                n.r[3] = n.r[3] | n.r[24];
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[15] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3] | n.r[14];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e44a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E44A8 => {
                cyc += 12;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[5] as u32) as u64;
                n.r[25] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[14] = n.r8(n.r[25] as u32) as u64;
                n.r[24] = ((n.r[3] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = n.r[24] | n.r[14];
                n.r[15] = ((n.r[3] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = ((n.r[15] as i32) >> 16) as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E44D8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[7] = n.r[4];
                n.w32(n.r[4] as u32, n.r[5] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.w16((n.r[4] as u32).wrapping_add(0x1A), 0u64 as u16);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                n.r[31] = 0xFFFFFFFF802E44FCu64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802E4458; return;
            }
            0x802E44FC => {
                cyc += 4;
                n.r[1] = 0x4D540000u64;
                n.r[1] = n.r[1] | 0x6864u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E45A4; return;
                } else {
                    cur_pc = 0x802E450C;
                }
            }
            0x802E450C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E4514u64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802E4458; return;
            }
            0x802E4514 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E451Cu64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802E44A8; return;
            }
            0x802E451C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E45A4; return;
                } else {
                    cur_pc = 0x802E4524;
                }
            }
            0x802E4524 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E452Cu64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802E44A8; return;
            }
            0x802E452C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E45A4; return;
                } else {
                    cur_pc = 0x802E4538;
                }
            }
            0x802E4538 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E4540u64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802E44A8; return;
            }
            0x802E4540 => {
                cyc += 5;
                n.w16((n.r[7] as u32).wrapping_add(0x18), n.r[2] as u16);
                n.r[3] = n.r16((n.r[7] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[14] = n.r[3] & 0x8000u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E45A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4554; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4554 => {
                cyc += 11;
                n.fpu_mtc1(6, n.r[3] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(4, 0u32);
                n.r[4] = n.r[7];
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(3, 6, 4, 10);
                n.fpu_d(32, 8, 6, 0);
                n.r[31] = 0xFFFFFFFF802E4580u64;
                n.fpu_swc1(8, (n.r[7] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x802E4458; return;
            }
            0x802E4580 => {
                cyc += 4;
                n.r[1] = 0x4D540000u64;
                n.r[1] = n.r[1] | 0x726Bu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802E45A4;
                } else {
                    cur_pc = 0x802E4590;
                }
            }
            0x802E4590 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E4598u64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802E4458; return;
            }
            0x802E4598 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E45A4;
            }
            0x802E45A4 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E45B0 => {
                cyc += 4;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[5] as u32).wrapping_add(0x16), n.r[6] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E45C0 => {
                cyc += 7;
                n.w32(n.r[4] as u32, 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w16((n.r[4] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0xE), 0u64 as u16);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x10), n.r[7] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e45e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E45E0 => {
                cyc += 18;
                n.fpu_mtc1(6, n.r[5] as u32);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x10));
                n.fpu_lwc1(16, (n.r[4] as u32).wrapping_add(0x14));
                n.fpu_w(32, 8, 6);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0x40100000u64;
                n.fpu_s(2, 10, 4, 8);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(0, 18, 16, 10);
                n.fpu_swc1(18, (n.r[4] as u32).wrapping_add(0x14));
                n.fpu_lwc1(6, (n.r[4] as u32).wrapping_add(0x14));
                n.fpu_s(33, 0, 6, 0);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 4, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(32, 18, 0, 0);
                    cur_pc = 0x802E4648;
                } else {
                    cur_pc = 0x802E4628;
                }
            }
            0x802E4628 => {
                cyc += 7;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(1, 16, 0, 8);
                n.fpu_d(32, 10, 16, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[4] as u32).wrapping_add(0x14));
                if b_taken {
                    cur_pc = 0x802E464C;
                } else {
                    cur_pc = 0x802E4644;
                }
            }
            0x802E4644 => {
                cyc += 2;
                n.fpu_d(32, 18, 0, 0);
                cur_pc = 0x802E4648;
            }
            0x802E4648 => {
                cyc += 2;
                n.fpu_swc1(18, (n.r[4] as u32).wrapping_add(0x14));
                cur_pc = 0x802E464C;
            }
            0x802E464C => {
                cyc += 7;
                n.fpu_lwc1(2, (n.r[4] as u32).wrapping_add(0x14));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(60, 0, 2, 6);
                n.fpu_mtc1(8, 0u32);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_s(33, 4, 2, 0);
                    n.cycles = cyc; n.pc = 0x802E4670; return;
                } else {
                    cur_pc = 0x802E4668;
                }
            }
            0x802E4668 => {
                cyc += 3;
                n.fpu_s(7, 2, 2, 0);
                n.fpu_s(33, 4, 2, 0);
                n.cycles = cyc; n.pc = 0x802E4670; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4670(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4670 => {
                cyc += 6;
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_add(0x1C));
                n.fpu_d(1, 16, 4, 8);
                n.fpu_d(32, 2, 16, 0);
                n.fpu_s(2, 0, 10, 2);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4688 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[2] = n.r[5] & 0xFFFFu64;
                n.r[24] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFFu64;
                n.r[15] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[10] = 0xB000000u64;
                n.r[14] = n.r[2] | n.r[1];
                n.r[9] = n.r[15] | n.r[25];
                n.r[10] = n.r[10] | 0x20u64;
                n.r[8] = n.r[4];
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w32(n.r[7] as u32, n.r[14] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.r[31] = 0xFFFFFFFF802E46D4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E46D4 => {
                cyc += 18;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xE000000u64;
                n.r[3] = ((n.r[7] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[14] | n.r[1];
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.r[9] = n.r[24] | n.r[25];
                n.w32(n.r[3] as u32, n.r[9] as u32);
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E471Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e471c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E471C => {
                cyc += 9;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x2C), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4740 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = if n.r[5] < n.r[2] { 1 } else { 0 };
                n.r[10] = n.r[4];
                n.r[13] = n.r[6];
                n.r[11] = n.r[7];
                let b_taken = n.r[1] == 0u64;
                n.r[9] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4778;
                } else {
                    cur_pc = 0x802E4774;
                }
            }
            0x802E4774 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802E4778;
            }
            0x802E4778 => {
                cyc += 5;
                n.r[6] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[7] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[16] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4878; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E478C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e478c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E478C => {
                cyc += 23;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as i32) >> 1) as i64 as u64;
                n.r[15] = 0x8000000u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[11] & 0xFFFFu64;
                n.r[15] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[24];
                n.r[16] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r[16];
                n.r[14] = 0x6000000u64;
                n.w32(n.r[12] as u32, n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[6] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E47E8u64;
                n.r[4] = n.r[5];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e47e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E47E8 => {
                cyc += 26;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[3] = n.r[16];
                n.r[15] = 0x8000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32(n.r[3] as u32, n.r[15] as u32);
                n.r[15] = ((n.r[7] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 1) as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = n.r[25] & 0xFFFFu64;
                n.r[24] = n.r[14] | n.r[15];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[5] = n.r[16];
                n.r[25] = 0x6000000u64;
                n.w32(n.r[5] as u32, n.r[25] as u32);
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802E4850u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E4850 => {
                cyc += 10;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r[16];
                n.r[14] = 0x8000000u64;
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[15] = n.r[6] & 0xFFFFu64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32(n.r[3] as u32, n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E48B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4878; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4878 => {
                cyc += 13;
                n.r[24] = 0x8000000u64;
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[6] & 0xFFFFu64;
                n.r[24] = n.r[14] | n.r[15];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[3] = n.r[16];
                n.r[25] = 0x6000000u64;
                n.w32(n.r[3] as u32, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E48ACu64;
                n.r[4] = n.r[5];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E48AC => {
                cyc += 3;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x802E48B4;
            }
            0x802E48B4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r[16];
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E48C8 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = if n.r[5] < n.r[2] { 1 } else { 0 };
                n.r[10] = n.r[4];
                n.r[13] = n.r[6];
                n.r[11] = n.r[7];
                let b_taken = n.r[1] == 0u64;
                n.r[9] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4900;
                } else {
                    cur_pc = 0x802E48FC;
                }
            }
            0x802E48FC => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802E4900;
            }
            0x802E4900 => {
                cyc += 5;
                n.r[6] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[7] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[16] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E49EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4914; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4914(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4914 => {
                cyc += 23;
                n.r[15] = n.r[13] & 0xFFFFu64;
                n.r[1] = 0x8000000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as i32) >> 1) as i64 as u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[14] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[16] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[12] = n.r[16];
                n.r[24] = 0x4000000u64;
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[6] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E4970u64;
                n.r[4] = n.r[5];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4970(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4970 => {
                cyc += 26;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[25] & 0xFFFFu64;
                n.r[1] = 0x8000000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[24] = ((n.r[7] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 1) as i64 as u64;
                n.r[3] = n.r[16];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32(n.r[3] as u32, n.r[15] as u32);
                n.r[14] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[5] = n.r[16];
                n.r[24] = 0x4000000u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802E49D8u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E49D8 => {
                cyc += 5;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[2] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[6] & 0xFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4A30; return;
                } else {
                    cur_pc = 0x802E49EC;
                }
            }
            0x802E49EC => {
                cyc += 14;
                n.r[25] = n.r[13] & 0xFFFFu64;
                n.r[1] = 0x8000000u64;
                n.r[14] = n.r[25] | n.r[1];
                n.r[7] = n.r[6] & 0xFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[7] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[3] = n.r[16];
                n.r[15] = 0x4000000u64;
                n.w32(n.r[3] as u32, n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E4A24u64;
                n.r[4] = n.r[5];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4a24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4A24 => {
                cyc += 4;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x802E4A30;
            }
            0x802E4A30 => {
                cyc += 9;
                n.r[3] = n.r[16];
                n.r[24] = 0x8000000u64;
                n.w32(n.r[3] as u32, n.r[24] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[7] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4A54 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[6] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r[5];
                n.r[17] = n.r[7];
                let b_taken = n.r[14] == 0u64;
                n.r[10] = n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4C30; return;
                } else {
                    cur_pc = 0x802E4A7C;
                }
            }
            0x802E4A7C => {
                cyc += 8;
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[4] = n.r[5];
                n.r[5] = n.r[7];
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF802E4A9Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802E45E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4a9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4A9C => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x47000000u64;
                n.fpu_mtc1(14, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(4, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[6] = 0x280u64;
                n.fpu_s(3, 10, 0, 8);
                n.fpu_s(2, 16, 10, 14);
                n.fpu_s(13, 18, 16, 0);
                n.r[14] = n.fpu_mfc1(18);
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_s(3, 10, 8, 14);
                n.fpu_mtc1(8, n.r[17] as u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_w(32, 10, 8);
                n.fpu_d(1, 18, 4, 16);
                n.fpu_d(32, 2, 18, 0);
                n.fpu_s(2, 4, 2, 10);
                n.fpu_swc1(2, (n.r[29] as u32).wrapping_add(0x44));
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[2] as u32).wrapping_add(0x20));
                n.fpu_s(0, 12, 6, 4);
                n.fpu_s(13, 16, 12, 0);
                n.r[9] = n.fpu_mfc1(16);
                n.cycles = cyc; n.pc = 0x802E4B1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4b1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4B1C => {
                cyc += 23;
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_w(32, 8, 18);
                n.fpu_s(1, 10, 12, 8);
                n.fpu_swc1(10, (n.r[2] as u32).wrapping_add(0x20));
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[12] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r[8] & 0x7u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[3] = n.r[24];
                n.r[7] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E4B78u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802E48C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4b78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4B78 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[14] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFFFu64;
                n.r[15] = n.r[13] | n.r[1];
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFFFu64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[25] | n.r[13];
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[1] = 0x47000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x44));
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[13] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 6, 4);
                n.r[1] = 0x5000000u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[3] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = n.r[15] & 0xFFu64;
                n.r[24] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[12] = n.fpu_mfc1(18);
                n.r[25] = n.r[12] & 0xFFFFu64;
                n.r[12] = n.r[24] | n.r[1];
                n.r[13] = n.r[12] | n.r[25];
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802E4BF8;
            }
            0x802E4BF8 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E4C04u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4C04 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x24), 0u32);
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_add(0x18), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802E4C60;
                } else {
                    cur_pc = 0x802E4C30;
                }
            }
            0x802E4C30 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[7] = n.r[17];
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E4C5Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802E48C8; return;
            }
            0x802E4C5C => {
                cyc += 2;
                n.r[3] = n.r[2];
                cur_pc = 0x802E4C60;
            }
            0x802E4C60 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4C78 => {
                cyc += 5;
                n.r[2] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[14] = n.r[2] & 0x7u64;
                n.r[1] = if n.r[14] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[3] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4E88; return;
                } else {
                    cur_pc = 0x802E4C8C;
                }
            }
            0x802E4C8C => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x1CA0)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4CA4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[24] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4CB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4CB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4cb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4CB0 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4CB8;
            }
            0x802E4CB8 => {
                cyc += 7;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4CD4 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[10] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4CE8;
                } else {
                    cur_pc = 0x802E4CE0;
                }
            }
            0x802E4CE0 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4CE8;
            }
            0x802E4CE8 => {
                cyc += 7;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[3] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4D04 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[14] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4D18;
                } else {
                    cur_pc = 0x802E4D10;
                }
            }
            0x802E4D10 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4D18;
            }
            0x802E4D18 => {
                cyc += 7;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x8), n.r[3] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4D34 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[8] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4D48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E4D40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4d40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4D40 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4D48;
            }
            0x802E4D48 => {
                cyc += 7;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[3] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4D64 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[12] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4D78;
                } else {
                    cur_pc = 0x802E4D70;
                }
            }
            0x802E4D70 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4D78;
            }
            0x802E4D78 => {
                cyc += 7;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0xC), n.r[3] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4D94 => {
                cyc += 8;
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x1C80));
                n.fpu_w(32, 6, 4);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(3, 10, 6, 8);
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[15] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4DBC;
                } else {
                    cur_pc = 0x802E4DB4;
                }
            }
            0x802E4DB4 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4DBC;
            }
            0x802E4DBC => {
                cyc += 7;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(10, (n.r[25] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4dd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4DD8 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[9] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4DEC;
                } else {
                    cur_pc = 0x802E4DE4;
                }
            }
            0x802E4DE4 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802E4DEC;
            }
            0x802E4DEC => {
                cyc += 13;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[3] as u32);
                n.r[1] = 0x41F00000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_w(32, 8, 6);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(33, 18, 16);
                if b_taken {
                    cur_pc = 0x802E4E30;
                } else {
                    cur_pc = 0x802E4E20;
                }
            }
            0x802E4E20 => {
                cyc += 5;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(0, 18, 18, 4);
                cur_pc = 0x802E4E30;
            }
            0x802E4E30 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1C78));
                n.fpu_s(33, 10, 8, 0);
                n.r[2] = 0u64;
                n.fpu_d(3, 4, 10, 16);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(8, (n.r[5] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4E54 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.r[24] = ((n.r[2] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4E68; return;
                } else {
                    cur_pc = 0x802E4E60;
                }
            }
            0x802E4E60 => {
                cyc += 3;
                n.r[1] = ((n.r[2] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E4E68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4e68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4E68 => {
                cyc += 7;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802E4E88;
                } else {
                    cur_pc = 0x802E4E84;
                }
            }
            0x802E4E84 => {
                cyc += 2;
                n.w16(n.r[5] as u32, n.r[3] as u16);
                cur_pc = 0x802E4E88;
            }
            0x802E4E88 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4E90 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E4EA0;
                } else {
                    cur_pc = 0x802E4E9C;
                }
            }
            0x802E4E9C => {
                cyc += 2;
                n.w32(n.r[4] as u32, n.r[6] as u32);
                cur_pc = 0x802E4EA0;
            }
            0x802E4EA0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E4EA8 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.r[19] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), 0u32);
                n.r[22] = n.r[6];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E4EF8u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4EF8 => {
                cyc += 28;
                n.r[17] = ((n.r[22] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = 0xC000000u64;
                n.r[10] = 0x6C00000u64;
                n.r[11] = 0xC000000u64;
                n.r[12] = 0x8000000u64;
                n.r[9] = n.r[17] & 0xFFFFu64;
                n.r[15] = 0x8000000u64;
                n.r[10] = n.r[10] | 0x6C0u64;
                n.r[24] = n.r[24] | 0xDA83u64;
                n.r[12] = n.r[12] | 0x6C0u64;
                n.r[11] = n.r[11] | 0x5A82u64;
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[5] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = ((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[21] = 0u64;
                n.r[18] = 0x140u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[17] as u32);
                n.r[4] = n.r[19];
                n.r[6] = 0x6C0u64;
                n.r[31] = 0xFFFFFFFF802E4F68u64;
                n.r[7] = n.r[22];
                n.cycles = cyc; n.pc = 0x802E4740; return;
            }
            0x802E4F68 => {
                cyc += 10;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[14] = n.r[14] | 0x800u64;
                n.w32(n.r[2] as u32, n.r[14] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.r[25] = n.r8((n.r[19] as u32).wrapping_add(0x24)) as u64;
                n.r[16] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[23] = 0u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.r[3] = n.r32((n.r[19] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E5168; return;
                } else {
                    cur_pc = 0x802E4F90;
                }
            }
            0x802E4F90 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E4F94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e4f94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E4F94 => {
                cyc += 15;
                n.r[15] = n.r32((n.r[19] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[23] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[17] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[19];
                n.r[11] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[20] != n.r[3];
                n.r[30] = ((n.r[2] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E4FF0;
                } else {
                    cur_pc = 0x802E4FD0;
                }
            }
            0x802E4FD0 => {
                cyc += 8;
                n.r[15] = n.r[18];
                n.r[18] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.r[21] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[21] as i32) >> 16) as i64 as u64;
                n.r[24] = ((n.r[18] as i32) >> 16) as i64 as u64;
                n.r[18] = n.r[24];
                let b_taken = 0u64 == 0u64;
                n.r[21] = n.r[10];
                if b_taken {
                    cur_pc = 0x802E5008;
                } else {
                    cur_pc = 0x802E4FF0;
                }
            }
            0x802E4FF0 => {
                cyc += 5;
                n.r[5] = n.r[20];
                n.r[6] = n.r[21];
                n.r[7] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E5004u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802E48C8; return;
            }
            0x802E5004 => {
                cyc += 2;
                n.r[16] = n.r[2];
                cur_pc = 0x802E5008;
            }
            0x802E5008 => {
                cyc += 6;
                n.r[4] = n.r[19];
                n.r[5] = n.r[17];
                n.r[6] = n.r[18];
                n.r[7] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E5020u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802E4A54; return;
            }
            0x802E5020 => {
                cyc += 5;
                n.r[4] = n.r16((n.r[17] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[1] = 0xC000000u64;
                let b_taken = n.r[4] == 0u64;
                n.r[12] = n.r[4] & 0xFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E5080; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E5034; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e5034(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E5034 => {
                cyc += 10;
                n.r[25] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[18] & 0xFFFFu64;
                n.r[24] = n.r[25] | n.r[15];
                n.r[13] = n.r[12] | n.r[1];
                n.w32(n.r[2] as u32, n.r[13] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[17] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.r[3] = n.r16((n.r[17] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                    cur_pc = 0x802E5084;
                } else {
                    cur_pc = 0x802E505C;
                }
            }
            0x802E505C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[4] = n.r[19];
                n.r[5] = n.r[30];
                let b_taken = n.r[11] != 0u64;
                n.r[6] = n.r[18];
                if b_taken {
                    cur_pc = 0x802E5080;
                } else {
                    cur_pc = 0x802E5070;
                }
            }
            0x802E5070 => {
                cyc += 3;
                n.r[7] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E507Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802E4740; return;
            }
            0x802E507C => {
                cyc += 2;
                n.r[16] = n.r[2];
                cur_pc = 0x802E5080;
            }
            0x802E5080 => {
                cyc += 2;
                n.r[3] = n.r16((n.r[17] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                cur_pc = 0x802E5084;
            }
            0x802E5084 => {
                cyc += 4;
                n.r[2] = n.r[16];
                n.r[1] = 0xC000000u64;
                let b_taken = n.r[3] == 0u64;
                n.r[13] = n.r[3] & 0xFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E50CC; return;
                } else {
                    cur_pc = 0x802E5094;
                }
            }
            0x802E5094 => {
                cyc += 13;
                n.r[15] = ((n.r[18] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[21] & 0xFFFFu64;
                n.r[10] = n.r[15] | n.r[24];
                n.r[14] = n.r[13] | n.r[1];
                n.w32(n.r[2] as u32, n.r[14] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.r[4] = n.r[19];
                n.r[5] = n.r[20];
                n.r[6] = n.r[21];
                n.r[31] = 0xFFFFFFFF802E50C8u64;
                n.r[7] = n.r[22];
                n.cycles = cyc; n.pc = 0x802E4740; return;
            }
            0x802E50C8 => {
                cyc += 2;
                n.r[16] = n.r[2];
                n.cycles = cyc; n.pc = 0x802E50CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e50cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E50CC => {
                cyc += 5;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r[18];
                n.r[6] = n.r[22];
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[11] = n.r32((n.r[17] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    cur_pc = 0x802E50F0;
                } else {
                    cur_pc = 0x802E50E0;
                }
            }
            0x802E50E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E50E8u64;
                n.r[7] = n.r[16];
                n.cycles = cyc; n.pc = 0x802E4688; return;
            }
            0x802E50E8 => {
                cyc += 3;
                n.r[16] = n.r[2];
                n.r[11] = n.r32((n.r[17] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802E50F0;
            }
            0x802E50F0 => {
                cyc += 4;
                n.r[4] = n.r[19];
                n.r[5] = n.r[30];
                let b_taken = n.r[11] != 0u64;
                n.r[6] = n.r[18];
                if b_taken {
                    cur_pc = 0x802E5110;
                } else {
                    cur_pc = 0x802E5100;
                }
            }
            0x802E5100 => {
                cyc += 3;
                n.r[7] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E510Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802E4740; return;
            }
            0x802E510C => {
                cyc += 2;
                n.r[16] = n.r[2];
                cur_pc = 0x802E5110;
            }
            0x802E5110 => {
                cyc += 5;
                n.r[3] = n.r16((n.r[17] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[23] as u32) << 16) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                n.r[23] = ((n.r[12] as i32) >> 16) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E5148;
                } else {
                    cur_pc = 0x802E5124;
                }
            }
            0x802E5124 => {
                cyc += 10;
                n.r[2] = n.r[16];
                n.r[13] = n.r[3] & 0xFFFFu64;
                n.r[1] = 0xC000000u64;
                n.r[15] = ((n.r[18] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[15] | 0x800u64;
                n.r[14] = n.r[13] | n.r[1];
                n.w32(n.r[2] as u32, n.r[14] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E5148;
            }
            0x802E5148 => {
                cyc += 7;
                n.r[14] = n.r8((n.r[19] as u32).wrapping_add(0x24)) as u64;
                n.r[10] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[23] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[3] = ((n.r[2] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E4F94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E5164; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e5164(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E5164 => {
                cyc += 2;
                n.r[3] = n.r32((n.r[19] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802E5168;
            }
            0x802E5168 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[19] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[19] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[19] as u32).wrapping_add(0x18), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802E5194;
                } else {
                    cur_pc = 0x802E518C;
                }
            }
            0x802E518C => {
                cyc += 3;
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[19] as u32).wrapping_add(0x18), n.r[13] as u32);
                cur_pc = 0x802E5194;
            }
            0x802E5194 => {
                cyc += 21;
                n.r[14] = 0xA000000u64;
                n.r[14] = n.r[14] | 0x800u64;
                n.r[3] = n.r[16];
                n.w32(n.r[3] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0x6C00000u64;
                n.r[2] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[25] | n.r[1];
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E51F0 => {
                cyc += 3;
                n.r[2] = n.cop0_r32(13, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E5200 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802E5210u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e5210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E5210 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802E5238;
                } else {
                    cur_pc = 0x802E5224;
                }
            }
            0x802E5224 => {
                cyc += 5;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802E523C;
                } else {
                    cur_pc = 0x802E5238;
                }
            }
            0x802E5238 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x802E523C;
            }
            0x802E523C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E5244u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802E5244 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E5260 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.r[4] = n.r[6];
                n.r[5] = n.r[7];
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E5288u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4C5C; return;
            }
            0x802E5288 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[3] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = n.r[2];
                n.r[31] = 0xFFFFFFFF802E52A4u64;
                n.r[7] = n.r[3];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e52a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E52A4 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < n.r[3] { 1 } else { 0 };
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                let b_taken = (n.r[8] as i64) > 0;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E5328;
                } else {
                    cur_pc = 0x802E52D0;
                }
            }
            0x802E52D0 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802E52E0;
                } else {
                    cur_pc = 0x802E52D8;
                }
            }
            0x802E52D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E532C; return;
                } else {
                    cur_pc = 0x802E52E0;
                }
            }
            0x802E52E0 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E532C; return;
                } else {
                    cur_pc = 0x802E52E8;
                }
            }
            0x802E52E8 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) > 0;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E52F8;
                } else {
                    cur_pc = 0x802E52F0;
                }
            }
            0x802E52F0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E532C; return;
                } else {
                    cur_pc = 0x802E52F8;
                }
            }
            0x802E52F8 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x1u64 { 1 } else { 0 };
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < n.r[13] { 1 } else { 0 };
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                cur_pc = 0x802E5328;
            }
            0x802E5328 => {
                cyc += 2;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E532C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e532c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E532C => {
                cyc += 13;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[1] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E5360 => {
                cyc += 3;
                n.div(n.r[5] as i32, n.r[6] as i32);
                n.r[2] = n.lo;
                cur_pc = 0x802E5368;
            }
            0x802E5368 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802E5378;
                } else {
                    cur_pc = 0x802E5374;
                }
            }
            0x802E5374 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E5374); return;
            }
            0x802E5378 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[6] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802E5390;
                } else {
                    cur_pc = 0x802E5384;
                }
            }
            0x802E5384 => {
                cyc += 2;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E5390;
                } else {
                    cur_pc = 0x802E538C;
                }
            }
            0x802E538C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E538C); return;
            }
            0x802E5390 => {
                cyc += 7;
                n.multu(n.r[6] as u32, n.r[2] as u32);
                n.w32(n.r[29] as u32, n.r[2] as u32);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.r[3] = ((n.r[5] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[3] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E53C8; return;
                } else {
                    cur_pc = 0x802E53AC;
                }
            }
            0x802E53AC => {
                cyc += 3;
                n.w32(n.r[29] as u32, n.r[2] as u32);
                let b_taken = (n.r[3] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[3] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E53C8; return;
                } else {
                    cur_pc = 0x802E53B8;
                }
            }
            0x802E53B8 => {
                cyc += 5;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32(n.r[29] as u32, n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802E53C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e53c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E53C8 => {
                cyc += 7;
                n.r[1] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E53F0 => {
                cyc += 2;
                n.r[29] = 0x110u64;
                n.cycles = cyc; n.pc = 0x840017A0; return;
            }
            0x802E54AC => {
                cyc += 3;
                n.r[11] = n.cop0_r32(5, cyc);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E54AC; return; }
                    cur_pc = 0x802E54AC;
                } else {
                    cur_pc = 0x802E54B8;
                }
            }
            0x802E54B8 => {
                cyc += 3;
                n.cop0_w32(0, n.r[20] as u32, cyc);
                let b_taken = (n.r[17] as i64) > 0;
                n.cop0_w32(1, n.r[19] as u32, cyc);
                if b_taken {
                    cur_pc = 0x802E54CC;
                } else {
                    cur_pc = 0x802E54C4;
                }
            }
            0x802E54C4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cop0_w32(2, n.r[18] as u32, cyc);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E54CC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cop0_w32(3, n.r[18] as u32, cyc);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E54D4 => {
                cyc += 3;
                n.r[11] = n.cop0_r32(6, cyc);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E54D4; return; }
                    cur_pc = 0x802E54D4;
                } else {
                    cur_pc = 0x802E54E0;
                }
            }
            0x802E54E0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

