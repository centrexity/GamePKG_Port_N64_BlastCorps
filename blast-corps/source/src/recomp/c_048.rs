// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80246FD4 {
            if v_pc < 0x802467B4 {
                if v_pc < 0x802463D0 {
                    if v_pc < 0x802461F0 {
                        if v_pc >= 0x80246008 && v_pc <= 0x8024609C { f_80246008(n); }
                        else                         if v_pc >= 0x802460A4 && v_pc <= 0x80246124 { f_802460a4(n); }
                        else                         if v_pc >= 0x80246144 && v_pc <= 0x802461C0 { f_80246144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802461F0 && v_pc <= 0x80246274 { f_802461f0(n); }
                        else                         if v_pc >= 0x80246278 && v_pc <= 0x80246314 { f_80246278(n); }
                        else                         if v_pc >= 0x80246328 && v_pc <= 0x802463C8 { f_80246328(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802465B0 {
                        if v_pc >= 0x802463D0 && v_pc <= 0x80246460 { f_802463d0(n); }
                        else                         if v_pc >= 0x80246468 && v_pc <= 0x80246500 { f_80246468(n); }
                        else                         if v_pc >= 0x80246510 && v_pc <= 0x80246598 { f_80246510(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802465B0 && v_pc <= 0x802465B0 { f_802465b0(n); }
                        else                         if v_pc >= 0x80246630 && v_pc <= 0x80246684 { f_80246630(n); }
                        else                         if v_pc >= 0x8024669C && v_pc <= 0x8024669C { f_8024669c(n); }
                        else                         if v_pc >= 0x8024671C && v_pc <= 0x8024679C { f_8024671c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80246BF8 {
                    if v_pc < 0x80246998 {
                        if v_pc >= 0x802467B4 && v_pc <= 0x80246840 { f_802467b4(n); }
                        else                         if v_pc >= 0x80246854 && v_pc <= 0x80246884 { f_80246854(n); }
                        else                         if v_pc >= 0x802468F4 && v_pc <= 0x80246984 { f_802468f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80246998 && v_pc <= 0x80246A18 { f_80246998(n); }
                        else                         if v_pc >= 0x80246A2C && v_pc <= 0x80246A2C { f_80246a2c(n); }
                        else                         if v_pc >= 0x80246AAC && v_pc <= 0x80246B2C { f_80246aac(n); }
                        else                         if v_pc >= 0x80246B4C && v_pc <= 0x80246BE8 { f_80246b4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80246D70 {
                        if v_pc >= 0x80246BF8 && v_pc <= 0x80246C54 { f_80246bf8(n); }
                        else                         if v_pc >= 0x80246C68 && v_pc <= 0x80246CE4 { f_80246c68(n); }
                        else                         if v_pc >= 0x80246CF8 && v_pc <= 0x80246D68 { f_80246cf8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80246D70 && v_pc <= 0x80246E18 { f_80246d70(n); }
                        else                         if v_pc >= 0x80246E24 && v_pc <= 0x80246E94 { f_80246e24(n); }
                        else                         if v_pc >= 0x80246EAC && v_pc <= 0x80246F3C { f_80246eac(n); }
                        else                         if v_pc >= 0x80246F54 && v_pc <= 0x80246FC4 { f_80246f54(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802477DC {
                if v_pc < 0x802473F8 {
                    if v_pc < 0x802471A8 {
                        if v_pc >= 0x80246FD4 && v_pc <= 0x80247080 { f_80246fd4(n); }
                        else                         if v_pc >= 0x80247088 && v_pc <= 0x80247110 { f_80247088(n); }
                        else                         if v_pc >= 0x80247118 && v_pc <= 0x802471A0 { f_80247118(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802471A8 && v_pc <= 0x80247230 { f_802471a8(n); }
                        else                         if v_pc >= 0x80247238 && v_pc <= 0x802472D0 { f_80247238(n); }
                        else                         if v_pc >= 0x802472EC && v_pc <= 0x80247360 { f_802472ec(n); }
                        else                         if v_pc >= 0x80247368 && v_pc <= 0x802473F0 { f_80247368(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024758C {
                        if v_pc >= 0x802473F8 && v_pc <= 0x80247494 { f_802473f8(n); }
                        else                         if v_pc >= 0x802474A4 && v_pc <= 0x80247518 { f_802474a4(n); }
                        else                         if v_pc >= 0x8024751C && v_pc <= 0x80247574 { f_8024751c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024758C && v_pc <= 0x80247604 { f_8024758c(n); }
                        else                         if v_pc >= 0x80247618 && v_pc <= 0x802476BC { f_80247618(n); }
                        else                         if v_pc >= 0x802476C0 && v_pc <= 0x8024773C { f_802476c0(n); }
                        else                         if v_pc >= 0x80247744 && v_pc <= 0x802477C4 { f_80247744(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80247BA0 {
                    if v_pc < 0x80247980 {
                        if v_pc >= 0x802477DC && v_pc <= 0x80247850 { f_802477dc(n); }
                        else                         if v_pc >= 0x80247884 && v_pc <= 0x802478F8 { f_80247884(n); }
                        else                         if v_pc >= 0x80247904 && v_pc <= 0x80247978 { f_80247904(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80247980 && v_pc <= 0x802479D8 { f_80247980(n); }
                        else                         if v_pc >= 0x802479E8 && v_pc <= 0x80247A68 { f_802479e8(n); }
                        else                         if v_pc >= 0x80247A70 && v_pc <= 0x80247AF8 { f_80247a70(n); }
                        else                         if v_pc >= 0x80247B08 && v_pc <= 0x80247B90 { f_80247b08(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80247DA0 {
                        if v_pc >= 0x80247BA0 && v_pc <= 0x80247C40 { f_80247ba0(n); }
                        else                         if v_pc >= 0x80247C50 && v_pc <= 0x80247CF0 { f_80247c50(n); }
                        else                         if v_pc >= 0x80247CF8 && v_pc <= 0x80247D84 { f_80247cf8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80247DA0 && v_pc <= 0x80247E24 { f_80247da0(n); }
                        else                         if v_pc >= 0x80247E34 && v_pc <= 0x80247EB4 { f_80247e34(n); }
                        else                         if v_pc >= 0x80247ED0 && v_pc <= 0x80247F68 { f_80247ed0(n); }
                        else                         if v_pc >= 0x80247F7C && v_pc <= 0x80247FF4 { f_80247f7c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80246008 || nxt > 0x80247FF4 { return; }
    }
}

pub fn f_80246008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246008 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246760; return;
                } else {
                    cur_pc = 0x80246010;
                }
            }
            0x80246010 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246024u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80246024 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246760; return;
                } else {
                    cur_pc = 0x80246030;
                }
            }
            0x80246030 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE9)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[9] == n.r[25];
                if b_taken {
                    cur_pc = 0x80246070;
                } else {
                    cur_pc = 0x80246048;
                }
            }
            0x80246048 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF80246054u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7D6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80246054 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE9), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80246070u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D5), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80285814; return;
            }
            0x80246070 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246078u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80246078 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246080u64;
                n.cycles = cyc; n.pc = 0x801EF1E0; return;
            }
            0x80246080 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A71), n.r[2] as u8);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802460A4; return;
                } else {
                    cur_pc = 0x8024609C;
                }
            }
            0x8024609C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802460A4u64;
                n.cycles = cyc; n.pc = 0x801F55D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802460a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802460A4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802460B0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x802460B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A60)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802460C4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EE800; return;
            }
            0x802460C4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5438), n.r[2] as u8);
                n.r[31] = 0xFFFFFFFF802460D4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x802460D4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802460E0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC30C; return;
            }
            0x802460E0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802460ECu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC288; return;
            }
            0x802460EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246760; return;
                } else {
                    cur_pc = 0x802460F4;
                }
            }
            0x802460F4 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246144; return;
                } else {
                    cur_pc = 0x80246110;
                }
            }
            0x80246110 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246144; return;
                } else {
                    cur_pc = 0x80246124;
                }
            }
            0x80246124 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7DFC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7DC0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7D94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246144u64;
                n.r[7] = 0x1E8u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246144 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D7)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC4), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x802461C0;
                } else {
                    cur_pc = 0x80246170;
                }
            }
            0x80246170 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = n.r[16] ^ 0x20u64;
                n.r[24] = if n.r[24] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[24];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x802461B8;
                } else {
                    cur_pc = 0x802461A8;
                }
            }
            0x802461A8 => {
                cyc += 5;
                n.r[16] = n.r8(n.r[15] as u32) as u64;
                n.r[10] = n.r[16] ^ 0x80u64;
                n.r[10] = if n.r[10] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[10];
                cur_pc = 0x802461B8;
            }
            0x802461B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802461C0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x802461C0 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246210; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802461F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802461f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802461F0 => {
                cyc += 6;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80246210;
                } else {
                    cur_pc = 0x80246208;
                }
            }
            0x80246208 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80246214;
                } else {
                    cur_pc = 0x80246210;
                }
            }
            0x80246210 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80246214;
            }
            0x80246214 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[16] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[11] != n.r[25];
                n.w8((n.r[1] as u32).wrapping_add(0x43D5), n.r[16] as u8);
                if b_taken {
                    cur_pc = 0x80246250;
                } else {
                    cur_pc = 0x80246234;
                }
            }
            0x80246234 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D5)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A87)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r[13] | n.r[12];
                n.w8((n.r[1] as u32).wrapping_add(0x4A87), n.r[8] as u8);
                cur_pc = 0x80246250;
            }
            0x80246250 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802462A8; return;
                } else {
                    cur_pc = 0x80246264;
                }
            }
            0x80246264 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802462A8; return;
                } else {
                    cur_pc = 0x80246274;
                }
            }
            0x80246274 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                n.cycles = cyc; n.pc = 0x80246278; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246278 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3B48)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3B08), n.r[15] as u8);
                n.r[1] = if (n.r[11] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80246278; return; }
                    cur_pc = 0x80246278;
                } else {
                    cur_pc = 0x802462A8;
                }
            }
            0x802462A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802462B0u64;
                n.cycles = cyc; n.pc = 0x802CF5B0; return;
            }
            0x802462B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802462B8u64;
                n.cycles = cyc; n.pc = 0x80297960; return;
            }
            0x802462B8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802463B8; return;
                } else {
                    cur_pc = 0x802462CC;
                }
            }
            0x802462CC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF802462D8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4A40; return;
            }
            0x802462D8 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (61i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80246304;
                } else {
                    cur_pc = 0x802462E4;
                }
            }
            0x802462E4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7E68)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7E3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7E10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246304u64;
                n.r[7] = 0x201u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80246304 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3AC0)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246348; return;
                } else {
                    cur_pc = 0x80246314;
                }
            }
            0x80246314 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[13] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246348; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80246328; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246328(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246328 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7ECC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7EA8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7E7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246348u64;
                n.r[7] = 0x203u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80246348 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC0), n.r[24] as u8);
                n.r[31] = 0xFFFFFFFF80246368u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x80246368 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = 0xEA60u64;
                n.r[14] = ((n.r[2] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80246394;
                } else {
                    cur_pc = 0x80246384;
                }
            }
            0x80246384 => {
                cyc += 4;
                n.r[10] = 0xEA5Fu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246414; return;
                } else {
                    cur_pc = 0x80246394;
                }
            }
            0x80246394 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802463A0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x802463A0 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246414; return;
                } else {
                    cur_pc = 0x802463B8;
                }
            }
            0x802463B8 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246408; return;
                } else {
                    cur_pc = 0x802463C8;
                }
            }
            0x802463C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802463D0u64;
                n.cycles = cyc; n.pc = 0x80264AEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802463d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802463D0 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x7036)) as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7BF6)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80246414;
                } else {
                    cur_pc = 0x80246408;
                }
            }
            0x80246408 => {
                cyc += 4;
                n.r[14] = 0xFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[14] as u32);
                cur_pc = 0x80246414;
            }
            0x80246414 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80246444;
                } else {
                    cur_pc = 0x80246424;
                }
            }
            0x80246424 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7F14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7F0C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7EE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246444u64;
                n.r[7] = 0x212u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80246444 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80246460;
                } else {
                    cur_pc = 0x80246454;
                }
            }
            0x80246454 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[25] as u32);
                cur_pc = 0x80246460;
            }
            0x80246460 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246468u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246468(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246468 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x5066)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80246490;
                } else {
                    cur_pc = 0x80246478;
                }
            }
            0x80246478 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x146E)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1588), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5066), 0u64 as u8);
                cur_pc = 0x80246490;
            }
            0x80246490 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802464BC;
                } else {
                    cur_pc = 0x802464A0;
                }
            }
            0x802464A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802464B4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x802464B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802464D0;
                } else {
                    cur_pc = 0x802464BC;
                }
            }
            0x802464BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802464D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x802464D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A60)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802464E4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EE800; return;
            }
            0x802464E4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246500u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5438), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80246500 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A60)) as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246538; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80246510; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246510 => {
                cyc += 10;
                n.r[24] = 0x0u64;
                n.r[25] = 0x40000000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xDCu64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A64), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80246584;
                } else {
                    cur_pc = 0x80246538;
                }
            }
            0x80246538 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80246544u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC30C; return;
            }
            0x80246544 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024654Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x8024654C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246554u64;
                n.cycles = cyc; n.pc = 0x801EF1E0; return;
            }
            0x80246554 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A71), n.r[2] as u8);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x80246578;
                } else {
                    cur_pc = 0x80246570;
                }
            }
            0x80246570 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246578u64;
                n.cycles = cyc; n.pc = 0x801F55D8; return;
            }
            0x80246578 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80246584u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80246584 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80246598u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80246598 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802465B0u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802465b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802465B0 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[13] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[17] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[14] as u32) as u64;
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0xE)) as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_sub(0x38)) as u64;
                n.r[15] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[15] as u32) as u64;
                n.r[13] = n.r[11] | 0x1u64;
                n.r[11] = ((n.r[17] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[11] as u32) as u64;
                n.cycles = cyc; n.pc = 0x80246630; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246630(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246630 => {
                cyc += 21;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0x0u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_sub(0x38), n.r[13] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246684u64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80246684 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024669Cu64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024669c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024669C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[10] = ((n.r[16] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[17] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = n.r8(n.r[10] as u32) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[8] as u32).wrapping_sub(0x38)) as u64;
                n.r[13] = ((n.r[16] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = 0xFFFFFFFFFFFFF7FFu64;
                n.r[10] = n.r[24] & n.r[1];
                n.r[24] = ((n.r[17] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024671C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024671c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024671C => {
                cyc += 18;
                n.r[13] = n.r8(n.r[24] as u32) as u64;
                n.r[12] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_sub(0x38), n.r[10] as u16);
                cur_pc = 0x80246760;
            }
            0x80246760 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246840; return;
                } else {
                    cur_pc = 0x80246770;
                }
            }
            0x80246770 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246840; return;
                } else {
                    cur_pc = 0x80246788;
                }
            }
            0x80246788 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024679Cu64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8024679C => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[18] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802467B4u64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802467b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802467B4 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802467CCu64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x802467CC => {
                cyc += 29;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[14] = n.r8(n.r[8] as u32) as u64;
                n.r[15] = ((n.r[16] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[15] as u32) as u64;
                n.r[9] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[18] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[8] as u32) as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[15] as u32).wrapping_add(0x18), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802468F4; return;
                } else {
                    cur_pc = 0x80246840;
                }
            }
            0x80246840 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80246854u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246854(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246854 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[18] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024686Cu64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8024686C => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80246884u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80246884 => {
                cyc += 29;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[10] = n.r8(n.r[12] as u32) as u64;
                n.r[8] = ((n.r[16] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[8] as u32) as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[18] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[12] as u32) as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x18), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x802468F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802468f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802468F4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80246908u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80246908 => {
                cyc += 21;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[9] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[9] as u32) as u64;
                n.r[8] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[8] as u32) as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[25] | 0x8u64;
                n.r[31] = 0xFFFFFFFF8024695Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8026B8F8; return;
            }
            0x8024695C => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80246984;
                } else {
                    cur_pc = 0x8024696C;
                }
            }
            0x8024696C => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0x32C)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[14] = n.r[25] & n.r[1];
                n.w16((n.r[13] as u32).wrapping_add(0x32C), n.r[14] as u16);
                cur_pc = 0x80246984;
            }
            0x80246984 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80246998u64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246998 => {
                cyc += 7;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4868)) as u64;
                n.r[15] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF802469B4u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802469B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802469BC;
                }
            }
            0x802469BC => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x200u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[11] & n.r[1];
                if b_taken {
                    cur_pc = 0x802469E8;
                } else {
                    cur_pc = 0x802469E0;
                }
            }
            0x802469E0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246A2C; return;
                } else {
                    cur_pc = 0x802469E8;
                }
            }
            0x802469E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802469F0u64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x802469F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802469FCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x802469FC => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246A18u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80246A18 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A60)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80246A2Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EE800; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246a2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246A2C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x2A0)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = n.r[12] | 0x1u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2A0), n.r[14] as u16);
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x2A0)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFF7FFu64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r[8] & n.r[1];
                n.w16((n.r[13] as u32).wrapping_add(0x2A0), n.r[15] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x284)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = n.r[11] | 0x1u64;
                n.w16((n.r[10] as u32).wrapping_add(0x284), n.r[24] as u16);
                n.r[12] = n.r16((n.r[25] as u32).wrapping_add(0x284)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = n.r[12] & n.r[1];
                n.w16((n.r[25] as u32).wrapping_add(0x284), n.r[14] as u16);
                n.r[8] = n.r16((n.r[9] as u32).wrapping_add(0x1DC)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r[8] & n.r[1];
                n.w16((n.r[9] as u32).wrapping_add(0x1DC), n.r[15] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[13] as u32).wrapping_add(0x1DC)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.cycles = cyc; n.pc = 0x80246AAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246aac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246AAC => {
                cyc += 12;
                n.r[24] = n.r[11] | 0x800u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1DC), n.r[24] as u16);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80246AFC;
                } else {
                    cur_pc = 0x80246ADC;
                }
            }
            0x80246ADC => {
                cyc += 6;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80246AFC;
                } else {
                    cur_pc = 0x80246AF4;
                }
            }
            0x80246AF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80246B00;
                } else {
                    cur_pc = 0x80246AFC;
                }
            }
            0x80246AFC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80246B00;
            }
            0x80246B00 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80246B2C;
                } else {
                    cur_pc = 0x80246B08;
                }
            }
            0x80246B08 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = 0x18u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0xC0), n.r[10] as u16);
                n.r[15] = 0x22u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[9] as u32).wrapping_add(0xDC), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246B4C; return;
                } else {
                    cur_pc = 0x80246B2C;
                }
            }
            0x80246B2C => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = 0x17u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0xC0), n.r[12] as u16);
                n.r[11] = 0x21u64;
                n.w16((n.r[8] as u32).wrapping_add(0xDC), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x80246B4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246b4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246B4C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A50), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80246B68u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A54), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80246B68 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C0C; return;
                } else {
                    cur_pc = 0x80246B94;
                }
            }
            0x80246B94 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80246BDC;
                } else {
                    cur_pc = 0x80246BBC;
                }
            }
            0x80246BBC => {
                cyc += 6;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80246BDC;
                } else {
                    cur_pc = 0x80246BD4;
                }
            }
            0x80246BD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80246BE0;
                } else {
                    cur_pc = 0x80246BDC;
                }
            }
            0x80246BDC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80246BE0;
            }
            0x80246BE0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C0C; return;
                } else {
                    cur_pc = 0x80246BE8;
                }
            }
            0x80246BE8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x43D5)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80246BF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246bf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246BF8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80246C04u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4F8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80246C04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80246C14;
                } else {
                    cur_pc = 0x80246C0C;
                }
            }
            0x80246C0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C14u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80246C14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C1Cu64;
                n.cycles = cyc; n.pc = 0x8026B8F8; return;
            }
            0x80246C1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C24u64;
                n.cycles = cyc; n.pc = 0x8025BB50; return;
            }
            0x80246C24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246C2C;
                }
            }
            0x80246C2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C34u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80246C34 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C68; return;
                } else {
                    cur_pc = 0x80246C4C;
                }
            }
            0x80246C4C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C68; return;
                } else {
                    cur_pc = 0x80246C54;
                }
            }
            0x80246C54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80246C68u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246c68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246C68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C70u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80246C70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C78u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x80246C78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C80u64;
                n.cycles = cyc; n.pc = 0x801E7000; return;
            }
            0x80246C80 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x80246C98;
                } else {
                    cur_pc = 0x80246C88;
                }
            }
            0x80246C88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246C90u64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80246C90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246C98;
                }
            }
            0x80246C98 => {
                cyc += 6;
                n.r[8] = 0x0u64;
                n.r[9] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246CB0;
                }
            }
            0x80246CB0 => {
                cyc += 13;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[24] = n.r[5] | 0x14u64;
                n.r[5] = n.r[24];
                n.r[14] = n.r[5] | n.r[1];
                n.r[5] = n.r[14];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246CE4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80246CE4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80246CF8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246cf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246CF8 => {
                cyc += 14;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x47A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[6] = 0x7u64;
                n.r[31] = 0xFFFFFFFF80246D30u64;
                n.r[7] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x801EA93C; return;
            }
            0x80246D30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246D38u64;
                n.r[4] = 0x800Bu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246D38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246D40u64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80246D40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246D54u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80246D54 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246D60;
                }
            }
            0x80246D60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246D68u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80246D68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246D70u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246d70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246D70 => {
                cyc += 20;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7F34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x47CC)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x10C), n.r[9] as u32);
                n.r[24] = 0x16u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x104), n.r[24] as u16);
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x104)) as u64;
                n.r[4] = 0x800Cu64;
                n.r[31] = 0xFFFFFFFF80246DC0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x102), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246DC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246DC8;
                }
            }
            0x80246DC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246DD0u64;
                n.r[4] = 0x18u64;
                n.cycles = cyc; n.pc = 0x80260EE0; return;
            }
            0x80246DD0 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80246DDCu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80246DDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246DE4u64;
                n.cycles = cyc; n.pc = 0x80297ECC; return;
            }
            0x80246DE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246DECu64;
                n.r[4] = 0x8015u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246DEC => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246DFC;
                }
            }
            0x80246DFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246E04u64;
                n.cycles = cyc; n.pc = 0x80299C0C; return;
            }
            0x80246E04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246E18u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80246E18 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80246E24u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246E24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246E2Cu64;
                n.cycles = cyc; n.pc = 0x80299C20; return;
            }
            0x80246E2C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x80246E4C;
                } else {
                    cur_pc = 0x80246E44;
                }
            }
            0x80246E44 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x80246E60;
                } else {
                    cur_pc = 0x80246E4C;
                }
            }
            0x80246E4C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80246E74;
                } else {
                    cur_pc = 0x80246E60;
                }
            }
            0x80246E60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80246E74u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80246E74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246E7Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80246E7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246E84u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80246E84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246E8C;
                }
            }
            0x80246E8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246E94u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80246E94 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0x10u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246EACu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246eac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246EAC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC4B4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80246EC4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80246EC4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3B4C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80246F3C;
                } else {
                    cur_pc = 0x80246ED4;
                }
            }
            0x80246ED4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246EDCu64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80246EDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246EE4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80246EE4 => {
                cyc += 20;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7F40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x47B4)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x108), n.r[11] as u32);
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x10C), n.r[14] as u32);
                n.r[10] = 0x14u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x104), n.r[10] as u16);
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x104)) as u64;
                n.r[4] = 0x800Cu64;
                n.r[31] = 0xFFFFFFFF80246F34u64;
                n.w16((n.r[12] as u32).wrapping_add(0x102), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246F34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246F3C;
                }
            }
            0x80246F3C => {
                cyc += 6;
                n.r[8] = 0x0u64;
                n.r[9] = 0x10u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80246F54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246f54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246F54 => {
                cyc += 20;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7F54)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x47DC)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x108), n.r[11] as u32);
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x10C), n.r[14] as u32);
                n.r[10] = 0x14u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x104), n.r[10] as u16);
                n.r[12] = n.r16((n.r[13] as u32).wrapping_add(0x104)) as u64;
                n.r[4] = 0x800Cu64;
                n.r[31] = 0xFFFFFFFF80246FA4u64;
                n.w16((n.r[13] as u32).wrapping_add(0x102), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246FA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246FAC;
                }
            }
            0x80246FAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246FB4u64;
                n.cycles = cyc; n.pc = 0x801EA6E8; return;
            }
            0x80246FB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80246FBCu64;
                n.r[4] = 0x800Au64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80246FBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80246FC4;
                }
            }
            0x80246FC4 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80246FD4u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x80260E80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80246fd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80246FD4 => {
                cyc += 27;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A8C), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A88), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A94), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A90), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244954; return;
                } else {
                    cur_pc = 0x80247040;
                }
            }
            0x80247040 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244954; return;
                } else {
                    cur_pc = 0x80247048;
                }
            }
            0x80247048 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A70)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80247060;
                } else {
                    cur_pc = 0x80247058;
                }
            }
            0x80247058 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247060u64;
                n.r[4] = n.r[9];
                n.cycles = cyc; n.pc = 0x80261FB0; return;
            }
            0x80247060 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247460; return;
                } else {
                    cur_pc = 0x80247078;
                }
            }
            0x80247078 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247460; return;
                } else {
                    cur_pc = 0x80247080;
                }
            }
            0x80247080 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247088u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247088(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247088 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AD0), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80247098u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AD4), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x8025B2B8; return;
            }
            0x80247098 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x4000u64;
                if b_taken {
                    cur_pc = 0x802470BC;
                } else {
                    cur_pc = 0x802470B4;
                }
            }
            0x802470B4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802471A8; return;
                } else {
                    cur_pc = 0x802470BC;
                }
            }
            0x802470BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802470C4u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x802470C4 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x40C4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x40C8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[11] < n.r[13] { 1 } else { 0 };
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80247100u64;
                n.r[5] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80247100 => {
                cyc += 4;
                n.r[8] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80247110u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4ACC), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801F8980; return;
            }
            0x80247110 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247118u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247118 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AD4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AD0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[25] < n.r[15] { 1 } else { 0 };
                n.r[4] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80247154u64;
                n.r[5] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80247154 => {
                cyc += 8;
                n.r[9] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AC8), n.r[9] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE68C)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8024717C;
                } else {
                    cur_pc = 0x80247174;
                }
            }
            0x80247174 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024717Cu64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x8024717C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFE68C)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80247198;
                } else {
                    cur_pc = 0x80247190;
                }
            }
            0x80247190 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247198u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x80247198 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802471A0u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x802471A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802473F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802471A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802471a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802471A8 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0x8FE7u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[8] & n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFDBFF0000u64;
                n.r[1] = n.r[1] | 0x8080u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[9] & n.r[1];
                if b_taken {
                    cur_pc = 0x802471DC;
                } else {
                    cur_pc = 0x802471D4;
                }
            }
            0x802471D4 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247290; return;
                } else {
                    cur_pc = 0x802471DC;
                }
            }
            0x802471DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802471E4u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x802471E4 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x40C4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x40C8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[15] < n.r[11] { 1 } else { 0 };
                n.r[4] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80247220u64;
                n.r[5] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80247220 => {
                cyc += 4;
                n.r[12] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80247230u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4ACC), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801FE990; return;
            }
            0x80247230 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247238u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247238(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247238 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AD4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AD0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[9] < n.r[25] { 1 } else { 0 };
                n.r[4] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80247274u64;
                n.r[5] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80247274 => {
                cyc += 5;
                n.r[13] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AC8), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80247288u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x80247288 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802473F0; return;
                } else {
                    cur_pc = 0x80247290;
                }
            }
            0x80247290 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[1] = 0x20000000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x802472B8;
                } else {
                    cur_pc = 0x802472B0;
                }
            }
            0x802472B0 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802472D0;
                } else {
                    cur_pc = 0x802472B8;
                }
            }
            0x802472B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802472C0u64;
                n.cycles = cyc; n.pc = 0x801E7598; return;
            }
            0x802472C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802472C8u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x802472C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802473F0; return;
                } else {
                    cur_pc = 0x802472D0;
                }
            }
            0x802472D0 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[13] & 0x30u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802472F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802472EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802472ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802472EC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8024730C;
                } else {
                    cur_pc = 0x802472F4;
                }
            }
            0x802472F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802472FCu64;
                n.cycles = cyc; n.pc = 0x801EF4AC; return;
            }
            0x802472FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247304u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x80247304 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802473F0; return;
                } else {
                    cur_pc = 0x8024730C;
                }
            }
            0x8024730C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247314u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80247314 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x40C4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x40C8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[25] < n.r[15] { 1 } else { 0 };
                n.r[4] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF80247350u64;
                n.r[5] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80247350 => {
                cyc += 4;
                n.r[10] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80247360u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4ACC), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802475D8; return;
            }
            0x80247360 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247368u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247368(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247368 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AD4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4AD0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[1] = if n.r[13] < n.r[9] { 1 } else { 0 };
                n.r[4] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x1E91u64;
                n.r[31] = 0xFFFFFFFF802473A4u64;
                n.r[5] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802473A4 => {
                cyc += 8;
                n.r[11] = n.r[3];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AC8), n.r[11] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE68C)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802473CC;
                } else {
                    cur_pc = 0x802473C4;
                }
            }
            0x802473C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802473CCu64;
                n.r[4] = 0x61Fu64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x802473CC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFE68C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802473E8;
                } else {
                    cur_pc = 0x802473E0;
                }
            }
            0x802473E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802473E8u64;
                n.r[4] = 0x54Du64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x802473E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802473F0u64;
                n.r[4] = 0x4D2u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x802473F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802473F8u64;
                n.cycles = cyc; n.pc = 0x80255D34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802473f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802473F8 => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7430)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F9C), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80247440;
                } else {
                    cur_pc = 0x8024742C;
                }
            }
            0x8024742C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F98), n.r[24] as u32);
                cur_pc = 0x80247440;
            }
            0x80247440 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80247460;
                } else {
                    cur_pc = 0x80247458;
                }
            }
            0x80247458 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247080; return;
                } else {
                    cur_pc = 0x80247460;
                }
            }
            0x80247460 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80247484;
                } else {
                    cur_pc = 0x8024747C;
                }
            }
            0x8024747C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802474B4; return;
                } else {
                    cur_pc = 0x80247484;
                }
            }
            0x80247484 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802474A4; return;
                } else {
                    cur_pc = 0x80247494;
                }
            }
            0x80247494 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802474B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802474A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802474a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802474A4 => {
                cyc += 4;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802474B4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            0x802474B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802474BCu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x802474BC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802474E4;
                } else {
                    cur_pc = 0x802474C4;
                }
            }
            0x802474C4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7FA8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7F98)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F6C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802474E4u64;
                n.r[7] = 0x273u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802474E4 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = 0x2000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                let b_taken = n.r[24] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80247508;
                } else {
                    cur_pc = 0x80247504;
                }
            }
            0x80247504 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247544; return;
                } else {
                    cur_pc = 0x8024750C;
                }
            }
            0x80247508 => {
                cyc += 2;
                n.r[1] = 0x4000u64;
                cur_pc = 0x8024750C;
            }
            0x8024750C => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80247518;
                } else {
                    cur_pc = 0x80247514;
                }
            }
            0x80247514 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x20000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247534; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024751C; return;
                }
            }
            0x80247518 => {
                cyc += 2;
                n.r[1] = 0x20000u64;
                n.cycles = cyc; n.pc = 0x8024751C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024751c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024751C => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024752C;
                } else {
                    cur_pc = 0x80247524;
                }
            }
            0x80247524 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80247554;
                } else {
                    cur_pc = 0x8024752C;
                }
            }
            0x8024752C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024755C;
                } else {
                    cur_pc = 0x80247534;
                }
            }
            0x80247534 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024753Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80299E10; return;
            }
            0x8024753C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024755C;
                } else {
                    cur_pc = 0x80247544;
                }
            }
            0x80247544 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024754Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80299E10; return;
            }
            0x8024754C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024755C;
                } else {
                    cur_pc = 0x80247554;
                }
            }
            0x80247554 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024755Cu64;
                n.cycles = cyc; n.pc = 0x80286330; return;
            }
            0x8024755C => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[9] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024494C; return;
                } else {
                    cur_pc = 0x80247574;
                }
            }
            0x80247574 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024494C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024758C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024758c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024758C => {
                cyc += 3;
                n.r[1] = 0x4000u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024494C; return;
                } else {
                    cur_pc = 0x80247598;
                }
            }
            0x80247598 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802475A0u64;
                n.cycles = cyc; n.pc = 0x8028653C; return;
            }
            0x802475A0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024494C; return;
                } else {
                    cur_pc = 0x802475A8;
                }
            }
            0x802475A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802475B0u64;
                n.cycles = cyc; n.pc = 0x802860F0; return;
            }
            0x802475B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024494C; return;
                } else {
                    cur_pc = 0x802475B8;
                }
            }
            0x802475B8 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802475D8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5D98)) as i32 as i64 as u64;
                cur_pc = 0x802475E0;
            }
            0x802475E0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x802475F0;
                }
            }
            0x802475F0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x80247604;
                }
            }
            0x80247604 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[8] = n.r[25] & 0x1u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247618; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247618 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024763C;
                } else {
                    cur_pc = 0x80247634;
                }
            }
            0x80247634 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x8024763C;
                }
            }
            0x8024763C => {
                cyc += 7;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r[15] & 0x8u64;
                let b_taken = n.r[14] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802476D8; return;
                } else {
                    cur_pc = 0x80247658;
                }
            }
            0x80247658 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802476C4; return;
                } else {
                    cur_pc = 0x8024766C;
                }
            }
            0x8024766C => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802476BC;
                } else {
                    cur_pc = 0x8024769C;
                }
            }
            0x8024769C => {
                cyc += 6;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802476BC;
                } else {
                    cur_pc = 0x802476B4;
                }
            }
            0x802476B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802476C0; return;
                } else {
                    cur_pc = 0x802476BC;
                }
            }
            0x802476BC => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x802476C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802476c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802476C0 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802476D8;
                } else {
                    cur_pc = 0x802476C8;
                }
            }
            0x802476C4 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802476C8;
            }
            0x802476C8 => {
                cyc += 5;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[25] as u8);
                cur_pc = 0x802476D8;
            }
            0x802476D8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC28)) as u64;
                n.r[13] = n.r[11] & 0x2000u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247744; return;
                } else {
                    cur_pc = 0x802476EC;
                }
            }
            0x802476EC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247744; return;
                } else {
                    cur_pc = 0x802476FC;
                }
            }
            0x802476FC => {
                cyc += 16;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x1470)) as u64;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7688), n.r[8] as u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x146D)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1584), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1587), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5066), n.r[12] as u8);
                n.r[31] = 0xFFFFFFFF8024773Cu64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80285AB0; return;
            }
            0x8024773C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247744u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80285AB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247744(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247744 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80247794;
                } else {
                    cur_pc = 0x80247774;
                }
            }
            0x80247774 => {
                cyc += 6;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80247794;
                } else {
                    cur_pc = 0x8024778C;
                }
            }
            0x8024778C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80247798;
                } else {
                    cur_pc = 0x80247794;
                }
            }
            0x80247794 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80247798;
            }
            0x80247798 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x802477A0;
                }
            }
            0x802477A0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x802477B4;
                }
            }
            0x802477B4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802477DC; return;
                } else {
                    cur_pc = 0x802477C4;
                }
            }
            0x802477C4 => {
                cyc += 6;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[9] as u8);
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802477DCu64;
                n.r[5] = 0x8000000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802477dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802477DC => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F80), 0u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F7C), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = n.r[8] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7426), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247978; return;
                } else {
                    cur_pc = 0x80247800;
                }
            }
            0x80247800 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = if n.r[8] < 0x6u64 { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80247848;
                } else {
                    cur_pc = 0x80247810;
                }
            }
            0x80247810 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x20000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247978; return;
                } else {
                    cur_pc = 0x80247818;
                }
            }
            0x80247818 => {
                cyc += 10;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247840u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024B8F4; return;
            }
            0x80247840 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247978; return;
                } else {
                    cur_pc = 0x80247848;
                }
            }
            0x80247848 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x63), 0u64 as u8);
                cur_pc = 0x80247850;
            }
            0x80247850 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[11] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247890; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247884 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8024789C;
                } else {
                    cur_pc = 0x80247890;
                }
            }
            0x80247890 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                cur_pc = 0x8024789C;
            }
            0x8024789C => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247850; return;
                } else {
                    cur_pc = 0x802478A8;
                }
            }
            0x802478A8 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x63), 0u64 as u8);
                cur_pc = 0x802478B0;
            }
            0x802478B0 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x1022)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[11] != n.r[9];
                if b_taken {
                    cur_pc = 0x802478EC;
                } else {
                    cur_pc = 0x802478E0;
                }
            }
            0x802478E0 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x802478F8;
                } else {
                    cur_pc = 0x802478EC;
                }
            }
            0x802478EC => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                cur_pc = 0x802478F8;
            }
            0x802478F8 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802478B0; return; }
                    cur_pc = 0x802478B0;
                } else {
                    n.cycles = cyc; n.pc = 0x80247904; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247904(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247904 => {
                cyc += 29;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[14] as u32).wrapping_add(0x1000));
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x1004)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[14] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[14] as u32).wrapping_add(0x100C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r[14];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247978u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80258544; return;
            }
            0x80247978 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x63), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80247980; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247980(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247980 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[14] != n.r[11];
                if b_taken {
                    cur_pc = 0x802479C0;
                } else {
                    cur_pc = 0x802479B4;
                }
            }
            0x802479B4 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x63), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802479CC;
                } else {
                    cur_pc = 0x802479C0;
                }
            }
            0x802479C0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                cur_pc = 0x802479CC;
            }
            0x802479CC => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80247980; return; }
                    cur_pc = 0x80247980;
                } else {
                    cur_pc = 0x802479D8;
                }
            }
            0x802479D8 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247A70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802479E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802479e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802479E8 => {
                cyc += 32;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[8] = n.r32((n.r[9] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247A68u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80279778; return;
            }
            0x80247A68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247AF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247A70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247a70(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247A70 => {
                cyc += 32;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[25] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247AF0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80279778; return;
            }
            0x80247AF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247AF8u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80247AF8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49D8), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80247B08u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49DC), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x8028A3E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247b08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247B08 => {
                cyc += 19;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x4D2u64;
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x3u64;
                n.r[13] = n.lo;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247B54u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x80247B54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247B5Cu64;
                n.cycles = cyc; n.pc = 0x802A5720; return;
            }
            0x80247B5C => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x7430)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r[25] ^ 0x1u64;
                let b_taken = n.r[16] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80247B90;
                } else {
                    cur_pc = 0x80247B7C;
                }
            }
            0x80247B7C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247C98; return;
                } else {
                    cur_pc = 0x80247B88;
                }
            }
            0x80247B88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247B90;
                }
            }
            0x80247B90 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7428)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247BA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247ba0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247BA0 => {
                cyc += 19;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7430), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r[15] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x56F4), n.r[13] as u8);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[13] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80247BF4;
                } else {
                    cur_pc = 0x80247BEC;
                }
            }
            0x80247BEC => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247BF4;
                }
            }
            0x80247BF4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x1467)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80247C10;
                } else {
                    cur_pc = 0x80247C04;
                }
            }
            0x80247C04 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80247C10u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80247C10 => {
                cyc += 4;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF80247C20u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80247C20 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247C38;
                }
            }
            0x80247C38 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247C40;
                }
            }
            0x80247C40 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247C60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247C50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247c50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247C50 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247C60;
                }
            }
            0x80247C60 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247C70;
                }
            }
            0x80247C70 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[25] = 0x100u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80247C8Cu64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x80247C8C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247C98;
                }
            }
            0x80247C98 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x742C)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247CA8;
                }
            }
            0x80247CA8 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x56F4)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[13] == n.r[14];
                n.r[1] = 0xFFFFFFFF802F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    cur_pc = 0x80247CC0;
                }
            }
            0x80247CC0 => {
                cyc += 12;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7430), 0u64 as u8);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[11] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247CF8; return;
                } else {
                    cur_pc = 0x80247CF0;
                }
            }
            0x80247CF0 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247CF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247cf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247CF8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80247D20;
                } else {
                    cur_pc = 0x80247D08;
                }
            }
            0x80247D08 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF80247D14u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7FB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80247D14 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC38), n.r[24] as u32);
                cur_pc = 0x80247D20;
            }
            0x80247D20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80247D34u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261E9C; return;
            }
            0x80247D34 => {
                cyc += 4;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF80247D44u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80247D44 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DA0; return;
                } else {
                    cur_pc = 0x80247D5C;
                }
            }
            0x80247D5C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DA0; return;
                } else {
                    cur_pc = 0x80247D64;
                }
            }
            0x80247D64 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80247D84;
                } else {
                    cur_pc = 0x80247D74;
                }
            }
            0x80247D74 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247DA0; return;
                } else {
                    cur_pc = 0x80247D84;
                }
            }
            0x80247D84 => {
                cyc += 7;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF80247DA0u64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247da0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247DA0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80247DB4;
                } else {
                    cur_pc = 0x80247DB0;
                }
            }
            0x80247DB0 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F9C), 0u32);
                cur_pc = 0x80247DB4;
            }
            0x80247DB4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80247DD8;
                } else {
                    cur_pc = 0x80247DC4;
                }
            }
            0x80247DC4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x56F4)) as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x56F5), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80247DE8;
                } else {
                    cur_pc = 0x80247DD8;
                }
            }
            0x80247DD8 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x56F5), n.r[24] as u8);
                cur_pc = 0x80247DE8;
            }
            0x80247DE8 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80247E24;
                } else {
                    cur_pc = 0x80247DF8;
                }
            }
            0x80247DF8 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80247E1C;
                } else {
                    cur_pc = 0x80247E14;
                }
            }
            0x80247E14 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80247E24;
                } else {
                    cur_pc = 0x80247E1C;
                }
            }
            0x80247E1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247E24u64;
                n.cycles = cyc; n.pc = 0x802BA148; return;
            }
            0x80247E24 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43DC)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247E60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247E34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247e34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247E34 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[9] & 0x1905u64;
                if b_taken {
                    cur_pc = 0x80247E58;
                } else {
                    cur_pc = 0x80247E50;
                }
            }
            0x80247E50 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80247E60;
                } else {
                    cur_pc = 0x80247E58;
                }
            }
            0x80247E58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247E60u64;
                n.cycles = cyc; n.pc = 0x802B8794; return;
            }
            0x80247E60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247E68u64;
                n.cycles = cyc; n.pc = 0x802683E0; return;
            }
            0x80247E68 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49EE), 0u64 as u8);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80247EAC;
                } else {
                    cur_pc = 0x80247E80;
                }
            }
            0x80247E80 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80247EAC;
                } else {
                    cur_pc = 0x80247E9C;
                }
            }
            0x80247E9C => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80247EAC;
                } else {
                    cur_pc = 0x80247EA4;
                }
            }
            0x80247EA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247EACu64;
                n.cycles = cyc; n.pc = 0x8024AE2C; return;
            }
            0x80247EAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80247EB4u64;
                n.cycles = cyc; n.pc = 0x8028A470; return;
            }
            0x80247EB4 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[9] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247ED8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247ED0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247ed0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247ED0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x80247ED8;
                }
            }
            0x80247ED8 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), 0u64 as u8);
                n.r[12] = n.r[13] & 0x4u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247FA4; return;
                } else {
                    cur_pc = 0x80247EF0;
                }
            }
            0x80247EF0 => {
                cyc += 3;
                n.r[14] = n.r[13] & 0x8u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247FA4; return;
                } else {
                    cur_pc = 0x80247EFC;
                }
            }
            0x80247EFC => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0x3FF80000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80247F68;
                } else {
                    cur_pc = 0x80247F20;
                }
            }
            0x80247F20 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80247F68;
                } else {
                    cur_pc = 0x80247F28;
                }
            }
            0x80247F28 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80247F68;
                } else {
                    cur_pc = 0x80247F30;
                }
            }
            0x80247F30 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC2A)) as u64;
                n.r[15] = 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[15] as u8);
                n.r[11] = n.r[10] & 0x4u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247FA4; return;
                } else {
                    cur_pc = 0x80247F4C;
                }
            }
            0x80247F4C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDCu64;
                n.r[31] = 0xFFFFFFFF80247F60u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80247F60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247FA4; return;
                } else {
                    cur_pc = 0x80247F68;
                }
            }
            0x80247F68 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC2A)) as u64;
                n.r[25] = n.r[24] & 0x4u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80247FA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80247F7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80247f7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80247F7C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80247F9C;
                } else {
                    cur_pc = 0x80247F94;
                }
            }
            0x80247F94 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x80247FA4;
                } else {
                    cur_pc = 0x80247F9C;
                }
            }
            0x80247F9C => {
                cyc += 3;
                n.r[14] = 0x3u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[14] as u8);
                cur_pc = 0x80247FA4;
            }
            0x80247FA4 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x80247FB0;
                }
            }
            0x80247FB0 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0xC28)) as u64;
                n.r[15] = n.r[9] & 0x8u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024809C; return;
                } else {
                    cur_pc = 0x80247FC4;
                }
            }
            0x80247FC4 => {
                cyc += 3;
                n.r[10] = n.r[9] & 0x4u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024809C; return;
                } else {
                    cur_pc = 0x80247FD0;
                }
            }
            0x80247FD0 => {
                cyc += 9;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024805C; return;
                } else {
                    cur_pc = 0x80247FF4;
                }
            }
            0x80247FF4 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024805C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024800C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

