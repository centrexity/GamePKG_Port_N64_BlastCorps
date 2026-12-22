// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80276F70 {
            if v_pc < 0x802766D8 {
                if v_pc < 0x80276340 {
                    if v_pc < 0x80276164 {
                        if v_pc >= 0x8027601C && v_pc <= 0x80276034 { f_8027601c(n); }
                        else                         if v_pc >= 0x80276080 && v_pc <= 0x80276100 { f_80276080(n); }
                        else                         if v_pc >= 0x80276120 && v_pc <= 0x8027615C { f_80276120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80276164 && v_pc <= 0x80276164 { f_80276164(n); }
                        else                         if v_pc >= 0x802761D8 && v_pc <= 0x802761D8 { f_802761d8(n); }
                        else                         if v_pc >= 0x8027624C && v_pc <= 0x8027624C { f_8027624c(n); }
                        else                         if v_pc >= 0x802762C0 && v_pc <= 0x80276330 { f_802762c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802764C0 {
                        if v_pc >= 0x80276340 && v_pc <= 0x802763B0 { f_80276340(n); }
                        else                         if v_pc >= 0x802763C0 && v_pc <= 0x80276430 { f_802763c0(n); }
                        else                         if v_pc >= 0x80276440 && v_pc <= 0x802764B0 { f_80276440(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802764C0 && v_pc <= 0x80276530 { f_802764c0(n); }
                        else                         if v_pc >= 0x80276540 && v_pc <= 0x802765A0 { f_80276540(n); }
                        else                         if v_pc >= 0x802765CC && v_pc <= 0x80276658 { f_802765cc(n); }
                        else                         if v_pc >= 0x8027666C && v_pc <= 0x802766D0 { f_8027666c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80276AEC {
                    if v_pc < 0x80276884 {
                        if v_pc >= 0x802766D8 && v_pc <= 0x80276764 { f_802766d8(n); }
                        else                         if v_pc >= 0x8027676C && v_pc <= 0x802767DC { f_8027676c(n); }
                        else                         if v_pc >= 0x802767F8 && v_pc <= 0x80276874 { f_802767f8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80276884 && v_pc <= 0x80276904 { f_80276884(n); }
                        else                         if v_pc >= 0x8027690C && v_pc <= 0x80276984 { f_8027690c(n); }
                        else                         if v_pc >= 0x802769C0 && v_pc <= 0x80276A48 { f_802769c0(n); }
                        else                         if v_pc >= 0x80276A68 && v_pc <= 0x80276AD8 { f_80276a68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80276D1C {
                        if v_pc >= 0x80276AEC && v_pc <= 0x80276B58 { f_80276aec(n); }
                        else                         if v_pc >= 0x80276B6C && v_pc <= 0x80276BF4 { f_80276b6c(n); }
                        else                         if v_pc >= 0x80276BFC && v_pc <= 0x80276C78 { f_80276bfc(n); }
                        else                         if v_pc >= 0x80276C80 && v_pc <= 0x80276D08 { f_80276c80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80276D1C && v_pc <= 0x80276D40 { f_80276d1c(n); }
                        else                         if v_pc >= 0x80276DC0 && v_pc <= 0x80276E40 { f_80276dc0(n); }
                        else                         if v_pc >= 0x80276E50 && v_pc <= 0x80276EF0 { f_80276e50(n); }
                        else                         if v_pc >= 0x80276EF8 && v_pc <= 0x80276F68 { f_80276ef8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80277740 {
                if v_pc < 0x802772FC {
                    if v_pc < 0x802770F0 {
                        if v_pc >= 0x80276F70 && v_pc <= 0x80276FE8 { f_80276f70(n); }
                        else                         if v_pc >= 0x80276FF0 && v_pc <= 0x80277068 { f_80276ff0(n); }
                        else                         if v_pc >= 0x80277070 && v_pc <= 0x802770E8 { f_80277070(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802770F0 && v_pc <= 0x802770F0 { f_802770f0(n); }
                        else                         if v_pc >= 0x8027716C && v_pc <= 0x802771E0 { f_8027716c(n); }
                        else                         if v_pc >= 0x802771FC && v_pc <= 0x802771FC { f_802771fc(n); }
                        else                         if v_pc >= 0x8027727C && v_pc <= 0x8027727C { f_8027727c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802774FC {
                        if v_pc >= 0x802772FC && v_pc <= 0x802772FC { f_802772fc(n); }
                        else                         if v_pc >= 0x8027737C && v_pc <= 0x8027737C { f_8027737c(n); }
                        else                         if v_pc >= 0x802773FC && v_pc <= 0x802773FC { f_802773fc(n); }
                        else                         if v_pc >= 0x8027747C && v_pc <= 0x8027747C { f_8027747c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802774FC && v_pc <= 0x802774FC { f_802774fc(n); }
                        else                         if v_pc >= 0x8027757C && v_pc <= 0x802775C0 { f_8027757c(n); }
                        else                         if v_pc >= 0x80277620 && v_pc <= 0x802776B4 { f_80277620(n); }
                        else                         if v_pc >= 0x802776C0 && v_pc <= 0x8027771C { f_802776c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80277BC8 {
                    if v_pc < 0x80277924 {
                        if v_pc >= 0x80277740 && v_pc <= 0x802777D4 { f_80277740(n); }
                        else                         if v_pc >= 0x802777E4 && v_pc <= 0x80277854 { f_802777e4(n); }
                        else                         if v_pc >= 0x8027787C && v_pc <= 0x8027791C { f_8027787c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80277924 && v_pc <= 0x802779B0 { f_80277924(n); }
                        else                         if v_pc >= 0x802779C4 && v_pc <= 0x80277A60 { f_802779c4(n); }
                        else                         if v_pc >= 0x80277A68 && v_pc <= 0x80277B10 { f_80277a68(n); }
                        else                         if v_pc >= 0x80277B18 && v_pc <= 0x80277BB4 { f_80277b18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80277DEC {
                        if v_pc >= 0x80277BC8 && v_pc <= 0x80277C48 { f_80277bc8(n); }
                        else                         if v_pc >= 0x80277C5C && v_pc <= 0x80277CE8 { f_80277c5c(n); }
                        else                         if v_pc >= 0x80277CFC && v_pc <= 0x80277D64 { f_80277cfc(n); }
                        else                         if v_pc >= 0x80277D6C && v_pc <= 0x80277DD8 { f_80277d6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80277DEC && v_pc <= 0x80277E38 { f_80277dec(n); }
                        else                         if v_pc >= 0x80277E40 && v_pc <= 0x80277EAC { f_80277e40(n); }
                        else                         if v_pc >= 0x80277EC0 && v_pc <= 0x80277F44 { f_80277ec0(n); }
                        else                         if v_pc >= 0x80277F58 && v_pc <= 0x80277FD4 { f_80277f58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8027601C || nxt > 0x80277FD4 { return; }
    }
}

pub fn f_8027601c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027601C => {
                cyc += 7;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                cur_pc = 0x80276034;
            }
            0x80276034 => {
                cyc += 19;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = 0x70000u64;
                n.r[25] = n.r[25] | 0xC07Cu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276080 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x8B)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x8F)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[7] as u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                cur_pc = 0x80276100;
            }
            0x80276100 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF80276120u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276120 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80276130 => {
                cyc += 4;
                n.r[5] = n.r[5] & 0xFFu64;
                n.r[8] = n.r[5];
                let b_taken = n.r[8] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276164; return;
                } else {
                    cur_pc = 0x80276140;
                }
            }
            0x8027613C => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x80276140;
            }
            0x80276140 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802761D8; return;
                } else {
                    cur_pc = 0x8027614C;
                }
            }
            0x8027614C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027624C; return;
                } else {
                    cur_pc = 0x80276154;
                }
            }
            0x80276154 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802762C0; return;
                } else {
                    cur_pc = 0x8027615C;
                }
            }
            0x8027615C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276330; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80276164; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276164(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276164 => {
                cyc += 29;
                n.r[14] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1E08), 0u64 as u16);
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1E0A), 0u64 as u16);
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x3E0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E18), n.r[9] as u16);
                n.r[12] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E1A), 0u64 as u16);
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x3E0u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1E28), n.r[14] as u16);
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x3E0u64;
                n.r[11] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x1E2A), n.r[25] as u16);
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E38), 0u64 as u16);
                n.r[13] = 0x3E0u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x1E3A), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276330; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802761D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802761d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802761D8 => {
                cyc += 29;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E08), 0u64 as u16);
                n.r[9] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x3E0u64;
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E0A), n.r[25] as u16);
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = 0x3E0u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E18), n.r[12] as u16);
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x3E0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E1A), n.r[14] as u16);
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = 0x3E0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E28), n.r[9] as u16);
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E2A), 0u64 as u16);
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1E38), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E3A), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276330; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027624C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027624c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027624C => {
                cyc += 29;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x1E08), 0u64 as u16);
                n.r[11] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1E0A), 0u64 as u16);
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E18), 0u64 as u16);
                n.r[24] = 0x3E0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E1A), n.r[24] as u16);
                n.r[9] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x3E0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E28), n.r[25] as u16);
                n.r[12] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x3E0u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E2A), n.r[15] as u16);
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = 0x3E0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E38), n.r[14] as u16);
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1E3A), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276330; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802762C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802762c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802762C0 => {
                cyc += 29;
                n.r[11] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E08), 0u64 as u16);
                n.r[15] = 0x3E0u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1E0A), n.r[15] as u16);
                n.r[14] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E18), 0u64 as u16);
                n.r[12] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1E1A), 0u64 as u16);
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x3E0u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E28), n.r[11] as u16);
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1E2A), 0u64 as u16);
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = 0x3E0u64;
                n.w16((n.r[9] as u32).wrapping_add(0x1E38), n.r[14] as u16);
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x3E0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E3A), n.r[25] as u16);
                cur_pc = 0x80276330;
            }
            0x80276330 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[7] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80276340; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276340(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276340 => {
                cyc += 29;
                n.w16((n.r[10] as u32).wrapping_add(0x1E00), n.r[15] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E02), n.r[12] as u16);
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1E04), n.r[13] as u16);
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x1E06), 0u64 as u16);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1E0C), n.r[9] as u8);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x1E0D), n.r[11] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1E0E), n.r[15] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[9] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x802763B0;
            }
            0x802763B0 => {
                cyc += 5;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1E0F), n.r[25] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802763C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802763c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802763C0 => {
                cyc += 29;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[7] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E00), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E02), n.r[9] as u16);
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E04), n.r[24] as u16);
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1E06), 0u64 as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1E0C), n.r[14] as u8);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1E0D), n.r[12] as u8);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80276430;
            }
            0x80276430 => {
                cyc += 5;
                n.w8((n.r[15] as u32).wrapping_add(0x1E0E), n.r[11] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[14] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80276440; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276440(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276440 => {
                cyc += 29;
                n.w8((n.r[9] as u32).wrapping_add(0x1E0F), n.r[25] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[7] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E00), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x1E02), n.r[14] as u16);
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E04), n.r[13] as u16);
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x1E06), 0u64 as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1E0C), n.r[15] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[24] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x1E0D), n.r[9] as u8);
                cur_pc = 0x802764B0;
            }
            0x802764B0 => {
                cyc += 5;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x1E0E), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x802764C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802764c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802764C0 => {
                cyc += 29;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[15] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1E0F), n.r[25] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[7] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E00), n.r[9] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x1E02), n.r[15] as u16);
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x1E04), n.r[24] as u16);
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1E06), 0u64 as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                n.r[25] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x1E0C), n.r[11] as u8);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                cur_pc = 0x80276530;
            }
            0x80276530 => {
                cyc += 5;
                n.r[13] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1E0D), n.r[14] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as u64;
                n.cycles = cyc; n.pc = 0x80276540; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276540(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276540 => {
                cyc += 11;
                n.r[10] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1E0E), n.r[9] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = n.r[6];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[15] as u32).wrapping_add(0x1E0F), n.r[25] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027656C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                cur_pc = 0x80276580;
            }
            0x80276580 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC7A0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276824; return;
                } else {
                    cur_pc = 0x802765A0;
                }
            }
            0x802765A0 => {
                cyc += 12;
                n.r[9] = 0x7FFFu64;
                n.r[10] = 0xFFFFFFFFFFFF8000u64;
                n.r[11] = 0x7FFFu64;
                n.r[12] = 0xFFFFFFFFFFFF8000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[9] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[11] as u16);
                n.r[13] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802765CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802765cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802765CC => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[15] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_mtc1(8, n.r[8] as u32);
                n.fpu_w(32, 4, 4);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.fpu_w(32, 8, 8);
                n.r[6] = n.fpu_mfc1(6);
                cur_pc = 0x80276620;
            }
            0x80276620 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80276634u64;
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x80276634 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x52)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80276658;
                } else {
                    cur_pc = 0x80276654;
                }
            }
            0x80276654 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[25] as u16);
                cur_pc = 0x80276658;
            }
            0x80276658 => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x52)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027666C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027666c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027666C => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u16);
                cur_pc = 0x80276670;
            }
            0x80276670 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x50)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80276688;
                } else {
                    cur_pc = 0x80276684;
                }
            }
            0x80276684 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[14] as u16);
                cur_pc = 0x80276688;
            }
            0x80276688 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x50)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802766A0;
                } else {
                    cur_pc = 0x8027669C;
                }
            }
            0x8027669C => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u16);
                cur_pc = 0x802766A0;
            }
            0x802766A0 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802765CC; return;
                } else {
                    cur_pc = 0x802766B4;
                }
            }
            0x802766B4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x43), 0u64 as u8);
                cur_pc = 0x802766BC;
            }
            0x802766BC => {
                cyc += 3;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802766E8; return;
                } else {
                    cur_pc = 0x802766C8;
                }
            }
            0x802766C8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276718; return;
                } else {
                    cur_pc = 0x802766D0;
                }
            }
            0x802766D0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276748; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802766D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802766d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802766D8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276778; return;
                } else {
                    cur_pc = 0x802766E0;
                }
            }
            0x802766E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802767A4; return;
                } else {
                    cur_pc = 0x802766E8;
                }
            }
            0x802766E8 => {
                cyc += 6;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[15] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80276708;
                } else {
                    cur_pc = 0x80276700;
                }
            }
            0x80276700 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80276708;
            }
            0x80276708 => {
                cyc += 4;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4E), n.r[8] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802767A4; return;
                } else {
                    cur_pc = 0x80276718;
                }
            }
            0x80276718 => {
                cyc += 6;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[12] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80276738;
                } else {
                    cur_pc = 0x80276730;
                }
            }
            0x80276730 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80276738;
            }
            0x80276738 => {
                cyc += 4;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4E), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802767A4; return;
                } else {
                    cur_pc = 0x80276748;
                }
            }
            0x80276748 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4E), n.r[15] as u16);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[10] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027676C; return;
                } else {
                    cur_pc = 0x80276764;
                }
            }
            0x80276764 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027676C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027676c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027676C => {
                cyc += 3;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x802767A4;
                } else {
                    cur_pc = 0x80276778;
                }
            }
            0x80276778 => {
                cyc += 7;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4E), n.r[12] as u16);
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[15] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8027679C;
                } else {
                    cur_pc = 0x80276794;
                }
            }
            0x80276794 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8027679C;
            }
            0x8027679C => {
                cyc += 3;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u16);
                cur_pc = 0x802767A4;
            }
            0x802767A4 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (310i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[14] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802767DC;
                } else {
                    cur_pc = 0x802767B4;
                }
            }
            0x802767B4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802767DC;
                } else {
                    cur_pc = 0x802767BC;
                }
            }
            0x802767BC => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x4C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (230i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[10] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802767DC;
                } else {
                    cur_pc = 0x802767CC;
                }
            }
            0x802767CC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802767DC;
                } else {
                    cur_pc = 0x802767D4;
                }
            }
            0x802767D4 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[8] as u8);
                cur_pc = 0x802767DC;
            }
            0x802767DC => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276804; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802767F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802767f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802767F8 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802766BC; return;
                } else {
                    cur_pc = 0x80276804;
                }
            }
            0x80276804 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80276824;
                } else {
                    cur_pc = 0x80276810;
                }
            }
            0x80276810 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3860), 0u32);
                cur_pc = 0x80276824;
            }
            0x80276824 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276580; return;
                } else {
                    cur_pc = 0x80276838;
                }
            }
            0x80276838 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027684C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80276854;
            }
            0x80276854 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC7A0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276884; return;
                } else {
                    cur_pc = 0x80276874;
                }
            }
            0x80276874 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802768A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80276884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276884 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276854; return;
                } else {
                    cur_pc = 0x802768A0;
                }
            }
            0x802768A0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802768A8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802768B0;
            }
            0x802768B0 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3860)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802768E4;
                } else {
                    cur_pc = 0x802768CC;
                }
            }
            0x802768CC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3870)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x802768E4;
                } else {
                    cur_pc = 0x802768DC;
                }
            }
            0x802768DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80276904;
                } else {
                    cur_pc = 0x802768E4;
                }
            }
            0x802768E4 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802768B0; return; }
                    cur_pc = 0x802768B0;
                } else {
                    cur_pc = 0x80276900;
                }
            }
            0x80276900 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80276904;
            }
            0x80276904 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027690c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027690C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x30));
                let b_taken = n.r[14] == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4C));
                if b_taken {
                    cur_pc = 0x80276978;
                } else {
                    cur_pc = 0x80276940;
                }
            }
            0x80276940 => {
                cyc += 14;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[4] = n.r[14];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80276978u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x80276D1C; return;
            }
            0x80276978 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802769C0; return;
                } else {
                    cur_pc = 0x80276984;
                }
            }
            0x80276984 => {
                cyc += 15;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[4] = n.r[9];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802769C0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x80276D1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802769c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802769C0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80276A08;
                } else {
                    cur_pc = 0x802769CC;
                }
            }
            0x802769CC => {
                cyc += 15;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[4] = n.r[14];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80276A08u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x80276D1C; return;
            }
            0x80276A08 => {
                cyc += 16;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80276A48u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x80276D1C; return;
            }
            0x80276A48 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_mtc1(5, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(62, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276A84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80276A68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276a68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276A68 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = 0x4000u64;
                n.r[15] = 0x4000u64;
                n.w16(n.r[14] as u32, n.r[13] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276D08; return;
                } else {
                    cur_pc = 0x80276A84;
                }
            }
            0x80276A84 => {
                cyc += 16;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80276AC4u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x80276D1C; return;
            }
            0x80276AC4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x7F84)) as u64;
                n.fpu_mtc1(8, n.r[11] as u32);
                let b_taken = (n.r[11] as i64) >= 0;
                n.fpu_w(33, 10, 8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276AEC; return;
                } else {
                    cur_pc = 0x80276AD8;
                }
            }
            0x80276AD8 => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(0, 10, 10, 16);
                n.cycles = cyc; n.pc = 0x80276AEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276aec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276AEC => {
                cyc += 28;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3AB8));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.r[1] = 0x43A00000u64;
                n.fpu_d(3, 4, 10, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_d(2, 16, 8, 4);
                n.fpu_d(2, 8, 6, 4);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(32, 10, 16, 0);
                n.fpu_d(32, 16, 8, 0);
                n.fpu_d(2, 8, 6, 4);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_d(32, 18, 8, 0);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_s(3, 6, 10, 18);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_s(3, 4, 16, 18);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x43700000u64;
                cur_pc = 0x80276B58;
            }
            0x80276B58 => {
                cyc += 6;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 16, 8, 10);
                n.fpu_s(3, 8, 16, 18);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.cycles = cyc; n.pc = 0x80276B6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276b6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276B6C => {
                cyc += 28;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(2, 16, 8, 6);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x43A00000u64;
                n.fpu_s(2, 8, 18, 10);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(3, 18, 8, 6);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_s(2, 8, 18, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x43700000u64;
                n.fpu_s(2, 18, 6, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(3, 6, 18, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_s(0, 18, 6, 16);
                n.fpu_s(2, 6, 4, 10);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0x43700000u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(3, 4, 6, 16);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 6, 4, 8);
                n.fpu_s(2, 4, 16, 10);
                n.fpu_mtc1(16, 0u32);
                cur_pc = 0x80276BD8;
            }
            0x80276BD8 => {
                cyc += 5;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(60, 0, 16, 18);
                n.fpu_s(1, 8, 4, 6);
                let b_taken = !n.fpu_cond();
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x58));
                if b_taken {
                    cur_pc = 0x80276BF4;
                } else {
                    cur_pc = 0x80276BEC;
                }
            }
            0x80276BEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 18, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276BFC; return;
                } else {
                    cur_pc = 0x80276BF4;
                }
            }
            0x80276BF4 => {
                cyc += 3;
                n.fpu_lwc1(20, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(7, 20, 20, 0);
                n.cycles = cyc; n.pc = 0x80276BFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276BFC => {
                cyc += 7;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(62, 0, 10, 20);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80276C54;
                } else {
                    cur_pc = 0x80276C18;
                }
            }
            0x80276C18 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(62, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80276C3C;
                } else {
                    cur_pc = 0x80276C34;
                }
            }
            0x80276C34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80276C40;
                } else {
                    cur_pc = 0x80276C3C;
                }
            }
            0x80276C3C => {
                cyc += 2;
                n.r[16] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x80276C40;
            }
            0x80276C40 => {
                cyc += 6;
                n.r[12] = ((n.r[16] as u32) << 14) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_w(32, 16, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x54));
                cur_pc = 0x80276C54;
            }
            0x80276C54 => {
                cyc += 7;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(60, 0, 10, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80276C78;
                } else {
                    cur_pc = 0x80276C70;
                }
            }
            0x80276C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 18, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276C80; return;
                } else {
                    cur_pc = 0x80276C78;
                }
            }
            0x80276C78 => {
                cyc += 3;
                n.fpu_lwc1(20, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(7, 20, 20, 0);
                n.cycles = cyc; n.pc = 0x80276C80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276c80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276C80 => {
                cyc += 7;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(62, 0, 4, 20);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80276CD8;
                } else {
                    cur_pc = 0x80276C9C;
                }
            }
            0x80276C9C => {
                cyc += 7;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(62, 0, 8, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80276CC0;
                } else {
                    cur_pc = 0x80276CB8;
                }
            }
            0x80276CB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80276CC4;
                } else {
                    cur_pc = 0x80276CC0;
                }
            }
            0x80276CC0 => {
                cyc += 2;
                n.r[16] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x80276CC4;
            }
            0x80276CC4 => {
                cyc += 6;
                n.r[13] = ((n.r[16] as u32) << 14) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_w(32, 10, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x58));
                cur_pc = 0x80276CD8;
            }
            0x80276CD8 => {
                cyc += 13;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 18, 0);
                n.r[15] = n.fpu_mfc1(4);
                n.w16(n.r[24] as u32, n.r[15] as u16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[8] = n.fpu_mfc1(8);
                n.w16(n.r[9] as u32, n.r[8] as u16);
                cur_pc = 0x80276D08;
            }
            0x80276D08 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276d1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276D1C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[7] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80276D40u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D59C8; return;
            }
            0x80276D40 => {
                cyc += 33;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[14] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x10));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_s(2, 8, 4, 6);
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x20));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 10, 16);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x64));
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 6, 10);
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(0, 4, 8, 18);
                n.fpu_lwc1(18, (n.r[14] as u32).wrapping_add(0x30));
                n.fpu_s(0, 8, 4, 16);
                n.fpu_s(0, 6, 18, 8);
                n.fpu_swc1(6, n.r[15] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[24] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(18, (n.r[24] as u32).wrapping_add(0x14));
                n.fpu_s(2, 16, 10, 4);
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0x24));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 18, 8);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_s(2, 8, 4, 18);
                n.fpu_s(0, 10, 16, 6);
                n.fpu_lwc1(6, (n.r[24] as u32).wrapping_add(0x34));
                n.fpu_s(0, 16, 10, 8);
                n.cycles = cyc; n.pc = 0x80276DC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276dc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276DC0 => {
                cyc += 33;
                n.fpu_s(0, 4, 6, 16);
                n.fpu_swc1(4, n.r[25] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(18, (n.r[8] as u32).wrapping_add(0x8));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(6, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_s(2, 8, 18, 10);
                n.fpu_lwc1(10, (n.r[8] as u32).wrapping_add(0x28));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 6, 16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_s(2, 16, 10, 6);
                n.fpu_s(0, 18, 8, 4);
                n.fpu_lwc1(4, (n.r[8] as u32).wrapping_add(0x38));
                n.fpu_s(0, 8, 18, 16);
                n.fpu_s(0, 10, 4, 8);
                n.fpu_swc1(10, n.r[9] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(6, (n.r[10] as u32).wrapping_add(0xC));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(4, (n.r[10] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 16, 6, 18);
                n.fpu_lwc1(18, (n.r[10] as u32).wrapping_add(0x2C));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 4, 8);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_s(2, 8, 18, 4);
                n.fpu_s(0, 6, 16, 10);
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x3C));
                n.fpu_s(0, 16, 6, 8);
                n.fpu_s(0, 18, 10, 16);
                n.fpu_swc1(18, n.r[11] as u32);
                cur_pc = 0x80276E40;
            }
            0x80276E40 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276E50 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[7] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_mtc1(4, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 8);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[6] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.fpu_w(32, 6, 6);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[7] = n.fpu_mfc1(8);
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x10E)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 4);
                n.r[6] = n.fpu_mfc1(6);
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x80276ED0;
            }
            0x80276ED0 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF80276EE0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x80276EE0 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x10E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[14] as i64) < (291i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276F10; return;
                } else {
                    cur_pc = 0x80276EF0;
                }
            }
            0x80276EF0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276F10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80276EF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276EF8 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x10C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (25i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[15] as i64) < (216i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80276F10;
                } else {
                    cur_pc = 0x80276F08;
                }
            }
            0x80276F08 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802775A4; return;
                } else {
                    cur_pc = 0x80276F10;
                }
            }
            0x80276F10 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x10E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (30i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80276F28;
                } else {
                    cur_pc = 0x80276F20;
                }
            }
            0x80276F20 => {
                cyc += 3;
                n.r[25] = 0x1Eu64;
                n.w16((n.r[29] as u32).wrapping_add(0x10E), n.r[25] as u16);
                cur_pc = 0x80276F28;
            }
            0x80276F28 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x10C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (25i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80276F40;
                } else {
                    cur_pc = 0x80276F38;
                }
            }
            0x80276F38 => {
                cyc += 3;
                n.r[9] = 0x19u64;
                n.w16((n.r[29] as u32).wrapping_add(0x10C), n.r[9] as u16);
                cur_pc = 0x80276F40;
            }
            0x80276F40 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x10E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (291i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80276F58;
                } else {
                    cur_pc = 0x80276F50;
                }
            }
            0x80276F50 => {
                cyc += 3;
                n.r[11] = 0x122u64;
                n.w16((n.r[29] as u32).wrapping_add(0x10E), n.r[11] as u16);
                cur_pc = 0x80276F58;
            }
            0x80276F58 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x10C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (216i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80276F70; return;
                } else {
                    cur_pc = 0x80276F68;
                }
            }
            0x80276F68 => {
                cyc += 3;
                n.r[13] = 0xD7u64;
                n.w16((n.r[29] as u32).wrapping_add(0x10C), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80276F70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276f70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276F70 => {
                cyc += 31;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFF1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3830), n.r[14] as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFF1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x382E), n.r[25] as u16);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x382C), n.r[10] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3828), 0u64 as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3826), 0u64 as u16);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                cur_pc = 0x80276FE8;
            }
            0x80276FE8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80276FF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80276ff0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80276FF0 => {
                cyc += 31;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3820), n.r[8] as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFF1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x381E), n.r[11] as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x381C), n.r[13] as u16);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x3E0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3818), n.r[24] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3816), 0u64 as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80277068;
            }
            0x80277068 => {
                cyc += 3;
                n.r[11] = 0xFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3810), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x80277070; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277070(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277070 => {
                cyc += 31;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x380E), n.r[13] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x380C), n.r[24] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x3E0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3808), n.r[10] as u16);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x3E0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3806), n.r[15] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFF1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3800), n.r[25] as u16);
                cur_pc = 0x802770E8;
            }
            0x802770E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802770F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802770f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802770F0 => {
                cyc += 31;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37FE), n.r[9] as u16);
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x10E)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x10C)) as i16 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.fpu_mtc1(16, n.r[9] as u32);
                n.fpu_mtc1(18, n.r[10] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.fpu_w(32, 16, 16);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37FC), n.r[11] as u16);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.fpu_w(32, 18, 18);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37F8), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x3E0u64;
                n.r[6] = n.fpu_mfc1(18);
                n.r[5] = n.fpu_mfc1(16);
                n.w16((n.r[1] as u32).wrapping_sub(0x37F6), n.r[25] as u16);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027716Cu64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027716c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027716C => {
                cyc += 24;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x3AB0));
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3AA8));
                n.fpu_w(33, 6, 4);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3AA0));
                n.r[1] = 0x3F800000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.fpu_d(3, 10, 6, 8);
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_d(2, 18, 10, 16);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(1, 6, 4, 18);
                n.fpu_d(32, 8, 6, 0);
                n.r[5] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF802771CCu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802771CC => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF802771E0u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802771E0 => {
                cyc += 7;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC850)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802771FCu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802771fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802771FC => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[12] = 0x1030000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[8] = 0x1020000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC850)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8027727C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027727c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027727C => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x1402u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.r[24] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x4240u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.cycles = cyc; n.pc = 0x802772FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802772fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802772FC => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[9] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0x204u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBB000000u64;
                n.r[11] = n.r[11] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFC110000u64;
                n.r[12] = n.r[12] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF2F0000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027737C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027737c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027737C => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFF0000u64;
                n.r[24] = n.r[24] | 0xFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA940)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[9] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = 0x7080000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.cycles = cyc; n.pc = 0x802773FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802773fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802773FC => {
                cyc += 33;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[10] = 0x71F0000u64;
                n.r[10] = n.r[10] | 0xF200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5680000u64;
                n.r[9] = n.r[9] | 0x800u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8027747C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027747c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027747C => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[14] = 0x80000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = 0x70000u64;
                n.r[25] = n.r[25] | 0xC07Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC7D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802774FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802774fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802774FC => {
                cyc += 33;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.r[13] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = 0xA14u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8027757C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027757c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027757C => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802775A4;
            }
            0x802775A4 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802775C0 => {
                cyc += 24;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CC), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCB48)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xC80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCB48)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xC80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277620(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277620 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D8)) as u64;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x1904)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                let b_taken = n.r[15] == n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802776D8; return;
                } else {
                    cur_pc = 0x80277654;
                }
            }
            0x80277654 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34D8)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3728)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (1001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802776AC;
                } else {
                    cur_pc = 0x80277688;
                }
            }
            0x80277688 => {
                cyc += 7;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), n.r[12] as u8);
                n.r[1] = 0x32u64;
                n.r[13] = n.r[12] & 0xFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x802776B4;
                } else {
                    cur_pc = 0x802776A4;
                }
            }
            0x802776A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802776B4;
                } else {
                    cur_pc = 0x802776AC;
                }
            }
            0x802776AC => {
                cyc += 3;
                n.r[14] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[14] as u8);
                cur_pc = 0x802776B4;
            }
            0x802776B4 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802776D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802776C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802776c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802776C0 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34D8)) as u64;
                let b_taken = n.r[24] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277654; return;
                } else {
                    cur_pc = 0x802776D8;
                }
            }
            0x802776D8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x34D1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802777D4; return;
                } else {
                    cur_pc = 0x802776E8;
                }
            }
            0x802776E8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34D8)) as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[8];
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802777D4; return;
                } else {
                    cur_pc = 0x80277704;
                }
            }
            0x80277704 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80277714;
                } else {
                    cur_pc = 0x8027770C;
                }
            }
            0x8027770C => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802777D4; return;
                } else {
                    cur_pc = 0x80277714;
                }
            }
            0x80277714 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027771Cu64;
                n.cycles = cyc; n.pc = 0x80277D34; return;
            }
            0x8027771C => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80277740u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3730), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x80277E08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277740(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277740 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34D2)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x372E), n.r[2] as u16);
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x372C), n.r[24] as u8);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3728), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), n.r[13] as u8);
                cur_pc = 0x802777C0;
            }
            0x802777C0 => {
                cyc += 4;
                n.r[1] = 0x32u64;
                n.r[14] = n.r[13] & 0xFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x802777D4;
                } else {
                    cur_pc = 0x802777D0;
                }
            }
            0x802777D0 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                cur_pc = 0x802777D4;
            }
            0x802777D4 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D1)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277804; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802777E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802777e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802777E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802777ECu64;
                n.cycles = cyc; n.pc = 0x80277C20; return;
            }
            0x802777EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802777F4u64;
                n.cycles = cyc; n.pc = 0x802778FC; return;
            }
            0x802777F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802777FCu64;
                n.cycles = cyc; n.pc = 0x80277AE0; return;
            }
            0x802777FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80277804u64;
                n.cycles = cyc; n.pc = 0x80277B84; return;
            }
            0x80277804 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80277844;
                } else {
                    cur_pc = 0x80277814;
                }
            }
            0x80277814 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80277844;
                } else {
                    cur_pc = 0x80277824;
                }
            }
            0x80277824 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027782Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x8027782C => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[7] = n.r[16];
                n.r[4] = 0x2u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80277844u64;
                n.r[6] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277844 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802778E4; return;
                } else {
                    cur_pc = 0x80277854;
                }
            }
            0x80277854 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x1900)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[11] as u16);
                n.r[1] = if n.r[8] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802778E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027787C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027787c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027787C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802778C0;
                } else {
                    cur_pc = 0x8027788C;
                }
            }
            0x8027788C => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[9] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802778C0;
                } else {
                    cur_pc = 0x802778A0;
                }
            }
            0x802778A0 => {
                cyc += 5;
                n.r[4] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[5] = n.r8((n.r[13] as u32).wrapping_add(0x3)) as u64;
                n.r[6] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.r[31] = 0xFFFFFFFF802778B4u64;
                n.r[7] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x802778B4 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[25] as u32).wrapping_add(0x6), n.r[24] as u8);
                cur_pc = 0x802778C0;
            }
            0x802778C0 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803C0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x1900)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027787C; return; }
                    cur_pc = 0x8027787C;
                } else {
                    cur_pc = 0x802778E4;
                }
            }
            0x802778E4 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D1), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802778FC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277A08; return;
                } else {
                    cur_pc = 0x8027791C;
                }
            }
            0x8027791C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027799C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277924; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277924(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277924 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    cur_pc = 0x8027793C;
                } else {
                    cur_pc = 0x8027792C;
                }
            }
            0x8027792C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277A68; return;
                } else {
                    cur_pc = 0x80277934;
                }
            }
            0x80277934 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x8027793C;
                }
            }
            0x8027793C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = if (n.r[14] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x80277950;
                }
            }
            0x80277950 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[15] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x80277964;
                }
            }
            0x80277964 => {
                cyc += 5;
                n.r[4] = 0x3u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80277978u64;
                n.r[7] = 0x63u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277978 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277994u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC570)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277994 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x8027799C;
                }
            }
            0x8027799C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = if (n.r[24] as i64) < (41i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x802779B0;
                }
            }
            0x802779B0 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[25] as i64) < (41i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802779C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802779c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802779C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802779CCu64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x802779CC => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[7] = n.r[16];
                n.r[4] = 0x4u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802779E4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x802779E4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277A00u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC584)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277A00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x80277A08;
                }
            }
            0x80277A08 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = if (n.r[8] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x80277A1C;
                }
            }
            0x80277A1C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[9] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    cur_pc = 0x80277A30;
                }
            }
            0x80277A30 => {
                cyc += 5;
                n.r[4] = 0u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x3u64;
                n.r[31] = 0xFFFFFFFF80277A44u64;
                n.r[7] = 0xB2u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277A44 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277A60u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC598)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277A60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ACC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277A68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277a68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277A68 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = if (n.r[10] as i64) < (26i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277ACC;
                } else {
                    cur_pc = 0x80277A7C;
                }
            }
            0x80277A7C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[11] as i64) < (26i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277ACC;
                } else {
                    cur_pc = 0x80277A90;
                }
            }
            0x80277A90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80277A98u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x80277A98 => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[7] = n.r[16];
                n.r[4] = 0x4u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80277AB0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277AB0 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277ACCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277ACC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277AE0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277B18; return;
                } else {
                    cur_pc = 0x80277B00;
                }
            }
            0x80277B00 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277B18; return;
                } else {
                    cur_pc = 0x80277B08;
                }
            }
            0x80277B08 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277B18; return;
                } else {
                    cur_pc = 0x80277B10;
                }
            }
            0x80277B10 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277B70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277B18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277b18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277B18 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277B70;
                } else {
                    cur_pc = 0x80277B2C;
                }
            }
            0x80277B2C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80277B70;
                } else {
                    cur_pc = 0x80277B40;
                }
            }
            0x80277B40 => {
                cyc += 5;
                n.r[4] = 0x1u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x3u64;
                n.r[31] = 0xFFFFFFFF80277B54u64;
                n.r[7] = 0xB3u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277B54 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277B70u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277B70 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277B84 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80277BB4;
                } else {
                    cur_pc = 0x80277BA4;
                }
            }
            0x80277BA4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x80277BB4;
                } else {
                    cur_pc = 0x80277BAC;
                }
            }
            0x80277BAC => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277C0C; return;
                } else {
                    cur_pc = 0x80277BB4;
                }
            }
            0x80277BB4 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34CD)) as u64;
                n.r[1] = if (n.r[14] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277C0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277BC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277bc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277BC8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80277C0C;
                } else {
                    cur_pc = 0x80277BDC;
                }
            }
            0x80277BDC => {
                cyc += 5;
                n.r[4] = 0x2u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x2u64;
                n.r[31] = 0xFFFFFFFF80277BF0u64;
                n.r[7] = 0x58u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80277BF0 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D7), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80277C0Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80277C0C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277C20 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D0), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CF), 0u64 as u8);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34D8)) as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CE), 0u64 as u8);
                cur_pc = 0x80277C48;
            }
            0x80277C48 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CD), 0u64 as u8);
                let b_taken = n.r[14] == n.r[15];
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277D2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277C5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277c5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277C5C => {
                cyc += 9;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x372E)) as i16 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80277C98;
                } else {
                    cur_pc = 0x80277C80;
                }
            }
            0x80277C80 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34D0)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D0), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80277CAC;
                } else {
                    cur_pc = 0x80277C98;
                }
            }
            0x80277C98 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x34CE)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CE), n.r[12] as u8);
                cur_pc = 0x80277CAC;
            }
            0x80277CAC => {
                cyc += 9;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x3730)) as i16 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80277CE8;
                } else {
                    cur_pc = 0x80277CD0;
                }
            }
            0x80277CD0 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34CF)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CF), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277CFC; return;
                } else {
                    cur_pc = 0x80277CE8;
                }
            }
            0x80277CE8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34CD)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CD), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x80277CFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277cfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277CFC => {
                cyc += 6;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = 0x32u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x80277D18;
                } else {
                    cur_pc = 0x80277D14;
                }
            }
            0x80277D14 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                cur_pc = 0x80277D18;
            }
            0x80277D18 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34D7)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277C5C; return;
                } else {
                    cur_pc = 0x80277D2C;
                }
            }
            0x80277D2C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277D34 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x34D2)) as u64;
                n.r[1] = 0x3u64;
                cur_pc = 0x80277D40;
            }
            0x80277D40 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277DD8; return;
                } else {
                    cur_pc = 0x80277D4C;
                }
            }
            0x80277D4C => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277D90; return;
                } else {
                    cur_pc = 0x80277D54;
                }
            }
            0x80277D54 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277D6C; return;
                } else {
                    cur_pc = 0x80277D5C;
                }
            }
            0x80277D5C => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277DB4; return;
                } else {
                    cur_pc = 0x80277D64;
                }
            }
            0x80277D64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277DFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277D6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277d6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277D6C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x34D6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (401i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277D88;
                } else {
                    cur_pc = 0x80277D80;
                }
            }
            0x80277D80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277D88;
                }
            }
            0x80277D88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277D90;
                }
            }
            0x80277D90 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x34D6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (401i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277DAC;
                } else {
                    cur_pc = 0x80277DA4;
                }
            }
            0x80277DA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277DAC;
                }
            }
            0x80277DAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277DB4;
                }
            }
            0x80277DB4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x34D6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277DD0;
                } else {
                    cur_pc = 0x80277DC8;
                }
            }
            0x80277DC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277DD0;
                }
            }
            0x80277DD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E00; return;
                } else {
                    cur_pc = 0x80277DD8;
                }
            }
            0x80277DD8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x34D6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277DF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277DEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277dec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277DEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x80277E00;
                } else {
                    cur_pc = 0x80277DF4;
                }
            }
            0x80277DF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80277E00;
                } else {
                    cur_pc = 0x80277DFC;
                }
            }
            0x80277DFC => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x80277E00;
            }
            0x80277E00 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277E08 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x34D2)) as u64;
                n.r[1] = 0x3u64;
                cur_pc = 0x80277E14;
            }
            0x80277E14 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277EAC; return;
                } else {
                    cur_pc = 0x80277E20;
                }
            }
            0x80277E20 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E64; return;
                } else {
                    cur_pc = 0x80277E28;
                }
            }
            0x80277E28 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E40; return;
                } else {
                    cur_pc = 0x80277E30;
                }
            }
            0x80277E30 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277E88; return;
                } else {
                    cur_pc = 0x80277E38;
                }
            }
            0x80277E38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277E40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277e40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277E40 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x34D4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (81i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277E5C;
                } else {
                    cur_pc = 0x80277E54;
                }
            }
            0x80277E54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277E5C;
                }
            }
            0x80277E5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277E64;
                }
            }
            0x80277E64 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x34D4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (81i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277E80;
                } else {
                    cur_pc = 0x80277E78;
                }
            }
            0x80277E78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277E80;
                }
            }
            0x80277E80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277E88;
                }
            }
            0x80277E88 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x34D4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80277EA4;
                } else {
                    cur_pc = 0x80277E9C;
                }
            }
            0x80277E9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277EA4;
                }
            }
            0x80277EA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277ED4; return;
                } else {
                    cur_pc = 0x80277EAC;
                }
            }
            0x80277EAC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x34D4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277EC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80277EC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277ec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277EC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x80277ED4;
                } else {
                    cur_pc = 0x80277EC8;
                }
            }
            0x80277EC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80277ED4;
                } else {
                    cur_pc = 0x80277ED0;
                }
            }
            0x80277ED0 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x80277ED4;
            }
            0x80277ED4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277EDC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                cur_pc = 0x80277EE4;
            }
            0x80277EE4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x220Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x80277F28;
                } else {
                    cur_pc = 0x80277F20;
                }
            }
            0x80277F20 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278304; return;
                } else {
                    cur_pc = 0x80277F28;
                }
            }
            0x80277F28 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34CC)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278304; return;
                } else {
                    cur_pc = 0x80277F38;
                }
            }
            0x80277F38 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80277F58; return;
                } else {
                    cur_pc = 0x80277F44;
                }
            }
            0x80277F44 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF80277F58u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80277f58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80277F58 => {
                cyc += 25;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CC), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CB), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C7), 0u64 as u8);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), 0u64 as u8);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C8), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34BC), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34B0), 0u64 as u8);
                n.r[1] = if n.r[13] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802780C8; return;
                } else {
                    cur_pc = 0x80277FBC;
                }
            }
            0x80277FBC => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[1] as u32).wrapping_sub(0x3A10)) as i32 as i64 as u64;
                let j_tgt = n.r[13] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80277FD4 => {
                cyc += 12;
                n.r[14] = 0xDu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C4), n.r[14] as u8);
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBDD0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x34C0), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C5), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802780C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

