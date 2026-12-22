// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8021F628 {
            if v_pc < 0x8021F174 {
                if v_pc < 0x8021EF84 {
                    if v_pc >= 0x8021ED00 && v_pc <= 0x8021ED90 { f_8021ed00(n); }
                    else                     if v_pc >= 0x8021ED98 && v_pc <= 0x8021EE34 { f_8021ed98(n); }
                    else                     if v_pc >= 0x8021EE48 && v_pc <= 0x8021EEB0 { f_8021ee48(n); }
                    else                     if v_pc >= 0x8021EEE0 && v_pc <= 0x8021EF70 { f_8021eee0(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x8021EF84 && v_pc <= 0x8021F00C { f_8021ef84(n); }
                    else                     if v_pc >= 0x8021F02C && v_pc <= 0x8021F08C { f_8021f02c(n); }
                    else                     if v_pc >= 0x8021F0B8 && v_pc <= 0x8021F0E4 { f_8021f0b8(n); }
                    else                     if v_pc >= 0x8021F108 && v_pc <= 0x8021F108 { f_8021f108(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x8021F3C4 {
                    if v_pc >= 0x8021F174 && v_pc <= 0x8021F208 { f_8021f174(n); }
                    else                     if v_pc >= 0x8021F21C && v_pc <= 0x8021F28C { f_8021f21c(n); }
                    else                     if v_pc >= 0x8021F2AC && v_pc <= 0x8021F310 { f_8021f2ac(n); }
                    else                     if v_pc >= 0x8021F33C && v_pc <= 0x8021F3B4 { f_8021f33c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x8021F3C4 && v_pc <= 0x8021F434 { f_8021f3c4(n); }
                    else                     if v_pc >= 0x8021F440 && v_pc <= 0x8021F4BC { f_8021f440(n); }
                    else                     if v_pc >= 0x8021F4F4 && v_pc <= 0x8021F57C { f_8021f4f4(n); }
                    else                     if v_pc >= 0x8021F584 && v_pc <= 0x8021F5F0 { f_8021f584(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        } else {
            if v_pc < 0x8021FB08 {
                if v_pc < 0x8021F884 {
                    if v_pc >= 0x8021F628 && v_pc <= 0x8021F6A4 { f_8021f628(n); }
                    else                     if v_pc >= 0x8021F6DC && v_pc <= 0x8021F764 { f_8021f6dc(n); }
                    else                     if v_pc >= 0x8021F778 && v_pc <= 0x8021F7F4 { f_8021f778(n); }
                    else                     if v_pc >= 0x8021F7FC && v_pc <= 0x8021F868 { f_8021f7fc(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x8021F884 && v_pc <= 0x8021F8E8 { f_8021f884(n); }
                    else                     if v_pc >= 0x8021F920 && v_pc <= 0x8021F9BC { f_8021f920(n); }
                    else                     if v_pc >= 0x8021F9CC && v_pc <= 0x8021FA3C { f_8021f9cc(n); }
                    else                     if v_pc >= 0x8021FA64 && v_pc <= 0x8021FACC { f_8021fa64(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x8021FDA0 {
                    if v_pc >= 0x8021FB08 && v_pc <= 0x8021FB94 { f_8021fb08(n); }
                    else                     if v_pc >= 0x8021FBB4 && v_pc <= 0x8021FC44 { f_8021fbb4(n); }
                    else                     if v_pc >= 0x8021FC64 && v_pc <= 0x8021FCEC { f_8021fc64(n); }
                    else                     if v_pc >= 0x8021FCFC && v_pc <= 0x8021FD90 { f_8021fcfc(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x8021FDA0 && v_pc <= 0x8021FE48 { f_8021fda0(n); }
                    else                     if v_pc >= 0x8021FE50 && v_pc <= 0x8021FEFC { f_8021fe50(n); }
                    else                     if v_pc >= 0x8021FF04 && v_pc <= 0x8021FF9C { f_8021ff04(n); }
                    else                     if v_pc >= 0x8021FFA8 && v_pc <= 0x8021FFF8 { f_8021ffa8(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8021ED00 || nxt > 0x8021FFF8 { return; }
    }
}

pub fn f_8021ed00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021ED00 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x29E0)) as i32 as i64 as u64;
                n.r[9] = 0x23A0u64;
                cur_pc = 0x8021ED0C;
            }
            0x8021ED0C => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                let b_taken = n.r[9] != 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021ED0C; return; }
                    cur_pc = 0x8021ED0C;
                } else {
                    cur_pc = 0x8021ED20;
                }
            }
            0x8021ED20 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[29] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x730)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x4A30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8021ED50 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFA38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5CC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5D0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5D4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[5] = 0x44u64;
                n.r[31] = 0xFFFFFFFF8021ED90u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80220BA0; return;
            }
            0x8021ED90 => {
                cyc += 3;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8021ED98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021ed98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021ED98 => {
                cyc += 13;
                n.r[14] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[9] as u32);
                let b_taken = n.r[16] != 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021ED98; return; }
                    cur_pc = 0x8021ED98;
                } else {
                    cur_pc = 0x8021EDCC;
                }
            }
            0x8021EDCC => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x8021EDF8;
                } else {
                    cur_pc = 0x8021EDE0;
                }
            }
            0x8021EDE0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5DC)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.w32(n.r[25] as u32, 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F3C4; return;
                } else {
                    cur_pc = 0x8021EDF8;
                }
            }
            0x8021EDF8 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                n.r[17] = 0x1u64;
                n.r[1] = if n.r[17] < 0x11u64 { 1 } else { 0 };
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8021EE34;
                } else {
                    cur_pc = 0x8021EE10;
                }
            }
            0x8021EE10 => {
                cyc += 5;
                n.r[24] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8021EE34;
                } else {
                    cur_pc = 0x8021EE24;
                }
            }
            0x8021EE24 => {
                cyc += 4;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021EE10; return; }
                    cur_pc = 0x8021EE10;
                } else {
                    cur_pc = 0x8021EE34;
                }
            }
            0x8021EE34 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[17];
                n.r[1] = if n.r[12] < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021EE4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021EE48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021ee48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021EE48 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[17] as u32);
                cur_pc = 0x8021EE4C;
            }
            0x8021EE4C => {
                cyc += 3;
                n.r[16] = 0x10u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8021EE78;
                } else {
                    cur_pc = 0x8021EE58;
                }
            }
            0x8021EE58 => {
                cyc += 5;
                n.r[13] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8021EE78;
                } else {
                    cur_pc = 0x8021EE6C;
                }
            }
            0x8021EE6C => {
                cyc += 3;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021EE58; return; }
                    cur_pc = 0x8021EE58;
                } else {
                    cur_pc = 0x8021EE78;
                }
            }
            0x8021EE78 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x578), n.r[16] as u32);
                n.r[1] = if n.r[16] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8021EE90;
                } else {
                    cur_pc = 0x8021EE8C;
                }
            }
            0x8021EE8C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[16] as u32);
                cur_pc = 0x8021EE90;
            }
            0x8021EE90 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[16] { 1 } else { 0 };
                n.w32(n.r[8] as u32, n.r[25] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021EEE0; return;
                } else {
                    cur_pc = 0x8021EEB0;
                }
            }
            0x8021EEB0 => {
                cyc += 12;
                n.r[9] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[16] { 1 } else { 0 };
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021EEB0; return; }
                    cur_pc = 0x8021EEB0;
                } else {
                    n.cycles = cyc; n.pc = 0x8021EEE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021eee0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021EEE0 => {
                cyc += 24;
                n.r[8] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[17] = 0u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8021EF68;
                } else {
                    cur_pc = 0x8021EF40;
                }
            }
            0x8021EF40 => {
                cyc += 10;
                n.r[13] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[17] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021EF40; return; }
                    cur_pc = 0x8021EF40;
                } else {
                    cur_pc = 0x8021EF68;
                }
            }
            0x8021EF68 => {
                cyc += 3;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.r[16] = 0u64;
                cur_pc = 0x8021EF70;
            }
            0x8021EF70 => {
                cyc += 5;
                n.r[17] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[22] = if 0u64 < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021EFBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021EF84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021ef84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021EF84 => {
                cyc += 15;
                n.r[10] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x94), n.r[16] as u32);
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[24] as u32);
                cur_pc = 0x8021EFBC;
            }
            0x8021EFBC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021EF70; return;
                } else {
                    cur_pc = 0x8021EFD0;
                }
            }
            0x8021EFD0 => {
                cyc += 15;
                n.r[16] = 0u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[16] as u32);
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[25] as u32);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x514)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[20] = 0u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                let b_taken = n.r[1] != 0u64;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F3A0; return;
                } else {
                    cur_pc = 0x8021F00C;
                }
            }
            0x8021F00C => {
                cyc += 8;
                n.r[14] = ((n.r[18] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[8] as u32);
                n.r[22] = n.r[8];
                n.r[12] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[22] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F38C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F02C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f02c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F02C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[21] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F1DC; return;
                } else {
                    cur_pc = 0x8021F040;
                }
            }
            0x8021F040 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < n.r[13] { 1 } else { 0 };
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[11] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8021F06C;
                } else {
                    cur_pc = 0x8021F068;
                }
            }
            0x8021F068 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                cur_pc = 0x8021F06C;
            }
            0x8021F06C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C4)) as i32 as i64 as u64;
                n.r[17] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[8] = ((n.r[14] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F108; return;
                } else {
                    cur_pc = 0x8021F08C;
                }
            }
            0x8021F08C => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[18] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[25] { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[15] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F108; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F0B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f0b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F0B8 => {
                cyc += 11;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[22] as u32) << 1) as i32 as i64 as u64;
                n.r[22] = n.r[14];
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[22] as u32);
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < n.r[22] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F108; return;
                } else {
                    cur_pc = 0x8021F0E4;
                }
            }
            0x8021F0E4 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[13] { 1 } else { 0 };
                n.r[9] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F0B8; return; }
                    cur_pc = 0x8021F0B8;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F108; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f108(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F108 => {
                cyc += 27;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x29EC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x29E0)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[14] = ((n.r[25] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5DC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[20] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x29EC), n.r[10] as u32);
                n.r[11] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[22] = ((n.r[20] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5DC), n.r[22] as u32);
                n.w32(n.r[22] as u32, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x514), n.r[20] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F1C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F174; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f174(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F174 => {
                cyc += 22;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[10] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x558), n.r[20] as u32);
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x555), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x510)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[11] = ((n.r[21] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[16] as u32) >> (n.r[11] as u32 & 31)) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[1] as u32);
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                cur_pc = 0x8021F1C8;
            }
            0x8021F1C8 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[9] = ((n.r[21] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F040; return;
                } else {
                    cur_pc = 0x8021F1DC;
                }
            }
            0x8021F1DC => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[19] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x555), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8021F208;
                } else {
                    cur_pc = 0x8021F1FC;
                }
            }
            0x8021F1FC => {
                cyc += 3;
                n.r[12] = 0x63u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F28C; return;
                } else {
                    cur_pc = 0x8021F208;
                }
            }
            0x8021F208 => {
                cyc += 5;
                n.r[24] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5D0)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F250; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F21C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f21c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F21C => {
                cyc += 4;
                n.r[11] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x100u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8021F238;
                } else {
                    cur_pc = 0x8021F22C;
                }
            }
            0x8021F22C => {
                cyc += 3;
                n.r[9] = 0x10u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x8021F240;
                } else {
                    cur_pc = 0x8021F238;
                }
            }
            0x8021F238 => {
                cyc += 3;
                n.r[13] = 0xFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[13] as u8);
                cur_pc = 0x8021F240;
            }
            0x8021F240 => {
                cyc += 4;
                n.r[25] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x558), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8021F28C;
                } else {
                    cur_pc = 0x8021F250;
                }
            }
            0x8021F250 => {
                cyc += 16;
                n.r[8] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5D0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5D8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5D4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[24] as u32) as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[15] as u8);
                n.r[11] = n.r32((n.r[19] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[8] as u32) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x558), n.r[14] as u16);
                cur_pc = 0x8021F28C;
            }
            0x8021F28C => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[17] = ((n.r[16] as u32) >> (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F2E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F2AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f2ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F2AC => {
                cyc += 13;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[20] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[1] as u32);
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F2AC; return; }
                    cur_pc = 0x8021F2AC;
                } else {
                    cur_pc = 0x8021F2E0;
                }
            }
            0x8021F2E0 => {
                cyc += 6;
                n.r[12] = ((n.r[18] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[17] = ((n.r[15] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[16] & n.r[17];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8021F310;
                } else {
                    cur_pc = 0x8021F2F8;
                }
            }
            0x8021F2F8 => {
                cyc += 6;
                n.r[10] = ((n.r[17] as u32) >> 1) as i32 as i64 as u64;
                n.r[16] = n.r[16] ^ n.r[17];
                n.r[17] = n.r[10];
                n.r[13] = n.r[16] & n.r[17];
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F2F8; return; }
                    cur_pc = 0x8021F2F8;
                } else {
                    cur_pc = 0x8021F310;
                }
            }
            0x8021F310 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[24] = ((n.r[14] as u32) << (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[16] = n.r[16] ^ n.r[17];
                n.r[15] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = n.r[16] & n.r[15];
                let b_taken = n.r[8] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F378; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F33C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f33c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F33C => {
                cyc += 15;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = n.r[16] & n.r[8];
                let b_taken = n.r[14] != n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F33C; return; }
                    cur_pc = 0x8021F33C;
                } else {
                    cur_pc = 0x8021F378;
                }
            }
            0x8021F378 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C4)) as i32 as i64 as u64;
                n.r[22] = n.r[11];
                n.r[10] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[22] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F02C; return;
                } else {
                    cur_pc = 0x8021F38C;
                }
            }
            0x8021F38C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F00C; return;
                } else {
                    cur_pc = 0x8021F3A0;
                }
            }
            0x8021F3A0 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = if 0u64 < n.r[2] { 1 } else { 0 };
                n.r[2] = n.r[9];
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F3C4; return;
                } else {
                    cur_pc = 0x8021F3B4;
                }
            }
            0x8021F3B4 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[25] = n.r[2] ^ 0x1u64;
                n.r[25] = if 0u64 < n.r[25] { 1 } else { 0 };
                n.r[2] = n.r[25];
                n.cycles = cyc; n.pc = 0x8021F3C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F3C4 => {
                cyc += 10;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8021F3EC => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A20)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                cur_pc = 0x8021F3F8;
            }
            0x8021F3F8 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x2810)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[12] = n.r16(n.r[25] as u32) as u64;
                n.r[13] = ((n.r[7] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x29E4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                cur_pc = 0x8021F434;
            }
            0x8021F434 => {
                cyc += 3;
                n.r[1] = if n.r[9] < n.r[6] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F478; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F440; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f440(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F440 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[13] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[14] = ((n.r[24] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[6] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[14];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F440; return; }
                    cur_pc = 0x8021F440;
                } else {
                    cur_pc = 0x8021F478;
                }
            }
            0x8021F478 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = n.r[10] & n.r[25];
                n.r[24] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[8] = n.r8(n.r[14] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F52C; return;
                } else {
                    cur_pc = 0x8021F49C;
                }
            }
            0x8021F49C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F4F4; return;
                } else {
                    cur_pc = 0x8021F4BC;
                }
            }
            0x8021F4BC => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[25] as u32);
                n.r[12] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F4BC; return; }
                    cur_pc = 0x8021F4BC;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F4F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f4f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F4F4 => {
                cyc += 14;
                n.r[13] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x2810)) as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & n.r[10];
                n.r[12] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F49C; return;
                } else {
                    cur_pc = 0x8021F52C;
                }
            }
            0x8021F52C => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8021F570;
                } else {
                    cur_pc = 0x8021F548;
                }
            }
            0x8021F548 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[12] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F434; return;
                } else {
                    cur_pc = 0x8021F570;
                }
            }
            0x8021F570 => {
                cyc += 3;
                n.r[1] = 0xFu64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F7CC; return;
                } else {
                    cur_pc = 0x8021F57C;
                }
            }
            0x8021F57C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F5BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F584; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F584 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[12] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[14] as u32);
                n.r[24] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[24];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F584; return; }
                    cur_pc = 0x8021F584;
                } else {
                    cur_pc = 0x8021F5BC;
                }
            }
            0x8021F5BC => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x2810)) as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & n.r[10];
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F628; return;
                } else {
                    cur_pc = 0x8021F5F0;
                }
            }
            0x8021F5F0 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[14] as u32);
                n.r[13] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F5F0; return; }
                    cur_pc = 0x8021F5F0;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F628; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F628 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = n.r[10] & n.r[25];
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F6DC; return;
                } else {
                    cur_pc = 0x8021F64C;
                }
            }
            0x8021F64C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8021F6A4;
                } else {
                    cur_pc = 0x8021F66C;
                }
            }
            0x8021F66C => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[25] as u32);
                n.r[12] = ((n.r[14] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F66C; return; }
                    cur_pc = 0x8021F66C;
                } else {
                    cur_pc = 0x8021F6A4;
                }
            }
            0x8021F6A4 => {
                cyc += 14;
                n.r[24] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x2810)) as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & n.r[10];
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[8] = n.r8(n.r[24] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F64C; return; }
                    cur_pc = 0x8021F64C;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F6DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f6dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F6DC => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8021F730;
                } else {
                    cur_pc = 0x8021F6F8;
                }
            }
            0x8021F6F8 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[15] as u32);
                n.r[13] = ((n.r[14] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F6F8; return; }
                    cur_pc = 0x8021F6F8;
                } else {
                    cur_pc = 0x8021F730;
                }
            }
            0x8021F730 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x2810)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as u64;
                n.r[24] = n.r[15] & n.r[10];
                n.r[10] = ((n.r[10] as u32) >> (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8021F764;
            }
            0x8021F764 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r[14];
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[8] = n.r[11];
                n.cycles = cyc; n.pc = 0x8021F778; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f778(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F778 => {
                cyc += 15;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x29F4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[24] as u32) as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[12] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                cur_pc = 0x8021F7B0;
            }
            0x8021F7B0 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F778; return; }
                    cur_pc = 0x8021F778;
                } else {
                    cur_pc = 0x8021F7B8;
                }
            }
            0x8021F7B8 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F764; return;
                } else {
                    cur_pc = 0x8021F7C4;
                }
            }
            0x8021F7C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F434; return;
                } else {
                    cur_pc = 0x8021F7CC;
                }
            }
            0x8021F7CC => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A20), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E4), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), n.r[9] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8021F7F4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8021F7FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f7fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F7FC => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r[4] & 0x7u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x29E4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x2A20)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                n.r[5] = ((n.r[5] as u32) >> (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8021F868;
                } else {
                    cur_pc = 0x8021F830;
                }
            }
            0x8021F830 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[12] as u32);
                n.r[11] = ((n.r[10] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[11];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F830; return; }
                    cur_pc = 0x8021F830;
                } else {
                    cur_pc = 0x8021F868;
                }
            }
            0x8021F868 => {
                cyc += 7;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[13] = n.r[5] & 0xFFFFu64;
                n.r[14] = ((n.r[5] as u32) >> 16) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[5] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F8BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F884 => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[11] as u32);
                n.r[10] = ((n.r[9] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F884; return; }
                    cur_pc = 0x8021F884;
                } else {
                    cur_pc = 0x8021F8BC;
                }
            }
            0x8021F8BC => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) >> 16) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[6] = n.r[12];
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F960; return;
                } else {
                    cur_pc = 0x8021F8DC;
                }
            }
            0x8021F8DC => {
                cyc += 3;
                n.r[1] = if n.r[4] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F920; return;
                } else {
                    cur_pc = 0x8021F8E8;
                }
            }
            0x8021F8E8 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[24] as u32);
                n.r[10] = ((n.r[9] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F8E8; return; }
                    cur_pc = 0x8021F8E8;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F920; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F920 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x29F4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) >> 8) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[5] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[6] = n.r[9];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                let b_taken = n.r[6] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F8DC; return;
                } else {
                    cur_pc = 0x8021F960;
                }
            }
            0x8021F960 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A20), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E4), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x29E8), n.r[4] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8021F988 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFB40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), 0u32);
                cur_pc = 0x8021F994;
            }
            0x8021F994 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[14] = 0x8u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (144i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F994; return; }
                    cur_pc = 0x8021F994;
                } else {
                    cur_pc = 0x8021F9BC;
                }
            }
            0x8021F9BC => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021F9F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021F9CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021f9cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021F9CC => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[11] = 0x9u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021F9CC; return; }
                    cur_pc = 0x8021F9CC;
                } else {
                    cur_pc = 0x8021F9F4;
                }
            }
            0x8021F9F4 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (280i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8021FA2C;
                } else {
                    cur_pc = 0x8021FA04;
                }
            }
            0x8021FA04 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[8] = 0x7u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (280i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FA04; return; }
                    cur_pc = 0x8021FA04;
                } else {
                    cur_pc = 0x8021FA2C;
                }
            }
            0x8021FA2C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (288i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FA64; return;
                } else {
                    cur_pc = 0x8021FA3C;
                }
            }
            0x8021FA38 => {
                cyc += 2;
                cur_pc = 0x8021FA3C;
            }
            0x8021FA3C => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[14] = 0x8u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (288i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FA3C; return; }
                    cur_pc = 0x8021FA3C;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FA64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fa64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FA64 => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0x7u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2794)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x4B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4B0), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2754)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x120u64;
                n.r[31] = 0xFFFFFFFF8021FAA0u64;
                n.r[6] = 0x101u64;
                n.cycles = cyc; n.pc = 0x8021ED50; return;
            }
            0x8021FAA0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), 0u32);
                cur_pc = 0x8021FAA4;
            }
            0x8021FAA4 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[24] = 0x5u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FAA4; return; }
                    cur_pc = 0x8021FAA4;
                } else {
                    cur_pc = 0x8021FACC;
                }
            }
            0x8021FACC => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0x5u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x27F0)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4B4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x4AC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4AC), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x27B4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF8021FB08u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8021ED50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fb08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FB08 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x4B4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8021FB1Cu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x4AC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8021F3EC; return;
            }
            0x8021FB1C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x4C0)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8021FB30 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFA98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x29E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[17] as u32);
                n.r[17] = 0xFFFFFFFF80220000u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[18] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x29E4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8021FB94;
                } else {
                    cur_pc = 0x8021FB5C;
                }
            }
            0x8021FB5C => {
                cyc += 14;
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
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FB5C; return; }
                    cur_pc = 0x8021FB5C;
                } else {
                    cur_pc = 0x8021FB94;
                }
            }
            0x8021FB94 => {
                cyc += 8;
                n.r[10] = n.r[17] & 0x1Fu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x101)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32) >> 5) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x53C), n.r[11] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FBEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FBB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fbb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FBB4 => {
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
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FBB4; return; }
                    cur_pc = 0x8021FBB4;
                } else {
                    cur_pc = 0x8021FBEC;
                }
            }
            0x8021FBEC => {
                cyc += 8;
                n.r[9] = n.r[17] & 0x1Fu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[17] as u32) >> 5) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x4u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x538), n.r[10] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    cur_pc = 0x8021FC44;
                } else {
                    cur_pc = 0x8021FC0C;
                }
            }
            0x8021FC0C => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[14] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FC0C; return; }
                    cur_pc = 0x8021FC0C;
                } else {
                    cur_pc = 0x8021FC44;
                }
            }
            0x8021FC44 => {
                cyc += 8;
                n.r[15] = n.r[17] & 0xFu64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32) >> 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x540), n.r[9] as u32);
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FCEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FC64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fc64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FC64 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8021FCA8;
                } else {
                    cur_pc = 0x8021FC70;
                }
            }
            0x8021FC70 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[13] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FC70; return; }
                    cur_pc = 0x8021FC70;
                } else {
                    cur_pc = 0x8021FCA8;
                }
            }
            0x8021FCA8 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r[17] & 0x7u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x2740)) as u64;
                n.r[24] = ((n.r[17] as u32) >> 3) as i32 as i64 as u64;
                n.r[17] = n.r[24];
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x540)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FC64; return; }
                    cur_pc = 0x8021FC64;
                } else {
                    cur_pc = 0x8021FCEC;
                }
            }
            0x8021FCEC => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FD2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FCFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fcfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FCFC => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x2740)) as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FCFC; return; }
                    cur_pc = 0x8021FCFC;
                } else {
                    cur_pc = 0x8021FD2C;
                }
            }
            0x8021FD2C => {
                cyc += 12;
                n.r[25] = 0x7u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x548), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = 0x13u64;
                n.r[6] = 0x13u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF8021FD5Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8021ED50; return;
            }
            0x8021FD5C => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x538)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x2810)) as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x554), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x564), 0u32);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x558), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220050; return;
                } else {
                    cur_pc = 0x8021FD90;
                }
            }
            0x8021FD90 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FDDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FDA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FDA0 => {
                cyc += 15;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FDA0; return; }
                    cur_pc = 0x8021FDA0;
                } else {
                    cur_pc = 0x8021FDDC;
                }
            }
            0x8021FDDC => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x558)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[10] = n.r[17] & n.r[11];
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54C), n.r[12] as u32);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[13] as u32);
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[17] = ((n.r[17] as u32) >> (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8021FE38;
                } else {
                    cur_pc = 0x8021FE14;
                }
            }
            0x8021FE14 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), n.r[15] as u32);
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022003C; return;
                } else {
                    cur_pc = 0x8021FE38;
                }
            }
            0x8021FE38 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FEEC; return;
                } else {
                    cur_pc = 0x8021FE48;
                }
            }
            0x8021FE48 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FE88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FE50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021fe50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FE50 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[12] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[14] as u32);
                n.r[15] = ((n.r[8] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FE50; return; }
                    cur_pc = 0x8021FE50;
                } else {
                    cur_pc = 0x8021FE88;
                }
            }
            0x8021FE88 => {
                cyc += 10;
                n.r[9] = n.r[17] & 0x3u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[11] as u32);
                n.r[10] = ((n.r[17] as u32) >> 2) as i32 as i64 as u64;
                n.r[18] = n.r[11];
                n.r[24] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022003C; return;
                } else {
                    cur_pc = 0x8021FEB0;
                }
            }
            0x8021FEB0 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x55C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[9];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[14] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FEB0; return; }
                    cur_pc = 0x8021FEB0;
                } else {
                    cur_pc = 0x8021FEE4;
                }
            }
            0x8021FEE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022003C; return;
                } else {
                    cur_pc = 0x8021FEEC;
                }
            }
            0x8021FEEC => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = 0x11u64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FF9C; return;
                } else {
                    cur_pc = 0x8021FEFC;
                }
            }
            0x8021FEFC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FF3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FF04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021ff04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FF04 => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[13] as u32);
                n.r[15] = ((n.r[8] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FF04; return; }
                    cur_pc = 0x8021FF04;
                } else {
                    cur_pc = 0x8021FF3C;
                }
            }
            0x8021FF3C => {
                cyc += 10;
                n.r[14] = n.r[17] & 0x7u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[9] as u32);
                n.r[10] = ((n.r[17] as u32) >> 3) as i32 as i64 as u64;
                n.r[18] = n.r[9];
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8021FF94;
                } else {
                    cur_pc = 0x8021FF64;
                }
            }
            0x8021FF64 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x40), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[13];
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[12] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FF64; return; }
                    cur_pc = 0x8021FF64;
                } else {
                    cur_pc = 0x8021FF94;
                }
            }
            0x8021FF94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022003C; return;
                } else {
                    cur_pc = 0x8021FF9C;
                }
            }
            0x8021FF9C => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8021FFE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8021FFA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8021ffa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8021FFA8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x2A1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x29F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8021FFC0;
            }
            0x8021FFC0 => {
                cyc += 8;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[11] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2A1C), n.r[8] as u32);
                n.r[25] = ((n.r[24] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[25];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8021FFA8; return; }
                    cur_pc = 0x8021FFA8;
                } else {
                    cur_pc = 0x8021FFE0;
                }
            }
            0x8021FFE0 => {
                cyc += 7;
                n.r[15] = n.r[17] & 0x7Fu64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xB)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[12] as u32);
                n.r[13] = ((n.r[17] as u32) >> 7) as i32 as i64 as u64;
                n.r[18] = n.r[12];
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x8021FFF8;
            }
            0x8021FFF8 => {
                cyc += 4;
                n.r[17] = n.r[13];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80220038; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80220008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

