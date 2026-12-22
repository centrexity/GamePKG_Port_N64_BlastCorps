// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8028D090 {
            if v_pc < 0x8028C81C {
                if v_pc < 0x8028C41C {
                    if v_pc < 0x8028C234 {
                        if v_pc >= 0x8028C01C && v_pc <= 0x8028C098 { f_8028c01c(n); }
                        else                         if v_pc >= 0x8028C0A4 && v_pc <= 0x8028C138 { f_8028c0a4(n); }
                        else                         if v_pc >= 0x8028C144 && v_pc <= 0x8028C190 { f_8028c144(n); }
                        else                         if v_pc >= 0x8028C1B4 && v_pc <= 0x8028C1B4 { f_8028c1b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028C234 && v_pc <= 0x8028C2B4 { f_8028c234(n); }
                        else                         if v_pc >= 0x8028C2E0 && v_pc <= 0x8028C2E0 { f_8028c2e0(n); }
                        else                         if v_pc >= 0x8028C348 && v_pc <= 0x8028C3C8 { f_8028c348(n); }
                        else                         if v_pc >= 0x8028C3E0 && v_pc <= 0x8028C40C { f_8028c3e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028C61C {
                        if v_pc >= 0x8028C41C && v_pc <= 0x8028C41C { f_8028c41c(n); }
                        else                         if v_pc >= 0x8028C49C && v_pc <= 0x8028C49C { f_8028c49c(n); }
                        else                         if v_pc >= 0x8028C51C && v_pc <= 0x8028C51C { f_8028c51c(n); }
                        else                         if v_pc >= 0x8028C59C && v_pc <= 0x8028C59C { f_8028c59c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028C61C && v_pc <= 0x8028C61C { f_8028c61c(n); }
                        else                         if v_pc >= 0x8028C69C && v_pc <= 0x8028C69C { f_8028c69c(n); }
                        else                         if v_pc >= 0x8028C71C && v_pc <= 0x8028C71C { f_8028c71c(n); }
                        else                         if v_pc >= 0x8028C79C && v_pc <= 0x8028C79C { f_8028c79c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028CCE4 {
                    if v_pc < 0x8028CAA8 {
                        if v_pc >= 0x8028C81C && v_pc <= 0x8028C894 { f_8028c81c(n); }
                        else                         if v_pc >= 0x8028C8BC && v_pc <= 0x8028C8F4 { f_8028c8bc(n); }
                        else                         if v_pc >= 0x8028C958 && v_pc <= 0x8028C9F4 { f_8028c958(n); }
                        else                         if v_pc >= 0x8028C9FC && v_pc <= 0x8028CAA0 { f_8028c9fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028CAA8 && v_pc <= 0x8028CB1C { f_8028caa8(n); }
                        else                         if v_pc >= 0x8028CB30 && v_pc <= 0x8028CB30 { f_8028cb30(n); }
                        else                         if v_pc >= 0x8028CBB0 && v_pc <= 0x8028CC30 { f_8028cbb0(n); }
                        else                         if v_pc >= 0x8028CC54 && v_pc <= 0x8028CCDC { f_8028cc54(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028CE90 {
                        if v_pc >= 0x8028CCE4 && v_pc <= 0x8028CD4C { f_8028cce4(n); }
                        else                         if v_pc >= 0x8028CD54 && v_pc <= 0x8028CD8C { f_8028cd54(n); }
                        else                         if v_pc >= 0x8028CDD4 && v_pc <= 0x8028CDD4 { f_8028cdd4(n); }
                        else                         if v_pc >= 0x8028CE10 && v_pc <= 0x8028CE10 { f_8028ce10(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028CE90 && v_pc <= 0x8028CE90 { f_8028ce90(n); }
                        else                         if v_pc >= 0x8028CF10 && v_pc <= 0x8028CF10 { f_8028cf10(n); }
                        else                         if v_pc >= 0x8028CF90 && v_pc <= 0x8028CF90 { f_8028cf90(n); }
                        else                         if v_pc >= 0x8028D010 && v_pc <= 0x8028D010 { f_8028d010(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8028D7E4 {
                if v_pc < 0x8028D4C0 {
                    if v_pc < 0x8028D290 {
                        if v_pc >= 0x8028D090 && v_pc <= 0x8028D090 { f_8028d090(n); }
                        else                         if v_pc >= 0x8028D110 && v_pc <= 0x8028D110 { f_8028d110(n); }
                        else                         if v_pc >= 0x8028D190 && v_pc <= 0x8028D190 { f_8028d190(n); }
                        else                         if v_pc >= 0x8028D210 && v_pc <= 0x8028D210 { f_8028d210(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028D290 && v_pc <= 0x8028D290 { f_8028d290(n); }
                        else                         if v_pc >= 0x8028D310 && v_pc <= 0x8028D310 { f_8028d310(n); }
                        else                         if v_pc >= 0x8028D390 && v_pc <= 0x8028D390 { f_8028d390(n); }
                        else                         if v_pc >= 0x8028D410 && v_pc <= 0x8028D47C { f_8028d410(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028D638 {
                        if v_pc >= 0x8028D4C0 && v_pc <= 0x8028D4C8 { f_8028d4c0(n); }
                        else                         if v_pc >= 0x8028D504 && v_pc <= 0x8028D504 { f_8028d504(n); }
                        else                         if v_pc >= 0x8028D584 && v_pc <= 0x8028D584 { f_8028d584(n); }
                        else                         if v_pc >= 0x8028D5B8 && v_pc <= 0x8028D5B8 { f_8028d5b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028D638 && v_pc <= 0x8028D6B8 { f_8028d638(n); }
                        else                         if v_pc >= 0x8028D6C4 && v_pc <= 0x8028D6C4 { f_8028d6c4(n); }
                        else                         if v_pc >= 0x8028D724 && v_pc <= 0x8028D724 { f_8028d724(n); }
                        else                         if v_pc >= 0x8028D784 && v_pc <= 0x8028D784 { f_8028d784(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028DBDC {
                    if v_pc < 0x8028D9E4 {
                        if v_pc >= 0x8028D7E4 && v_pc <= 0x8028D7E4 { f_8028d7e4(n); }
                        else                         if v_pc >= 0x8028D864 && v_pc <= 0x8028D864 { f_8028d864(n); }
                        else                         if v_pc >= 0x8028D8E4 && v_pc <= 0x8028D8E4 { f_8028d8e4(n); }
                        else                         if v_pc >= 0x8028D964 && v_pc <= 0x8028D964 { f_8028d964(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028D9E4 && v_pc <= 0x8028DA4C { f_8028d9e4(n); }
                        else                         if v_pc >= 0x8028DA5C && v_pc <= 0x8028DA5C { f_8028da5c(n); }
                        else                         if v_pc >= 0x8028DADC && v_pc <= 0x8028DADC { f_8028dadc(n); }
                        else                         if v_pc >= 0x8028DB5C && v_pc <= 0x8028DB5C { f_8028db5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028DE18 {
                        if v_pc >= 0x8028DBDC && v_pc <= 0x8028DBDC { f_8028dbdc(n); }
                        else                         if v_pc >= 0x8028DC5C && v_pc <= 0x8028DC5C { f_8028dc5c(n); }
                        else                         if v_pc >= 0x8028DCDC && v_pc <= 0x8028DD5C { f_8028dcdc(n); }
                        else                         if v_pc >= 0x8028DD64 && v_pc <= 0x8028DE10 { f_8028dd64(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028DE18 && v_pc <= 0x8028DE9C { f_8028de18(n); }
                        else                         if v_pc >= 0x8028DEAC && v_pc <= 0x8028DF1C { f_8028deac(n); }
                        else                         if v_pc >= 0x8028DF34 && v_pc <= 0x8028DFBC { f_8028df34(n); }
                        else                         if v_pc >= 0x8028DFC8 && v_pc <= 0x8028DFFC { f_8028dfc8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8028C01C || nxt > 0x8028DFFC { return; }
    }
}

pub fn f_8028c01c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C01C => {
                cyc += 5;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[11] = 0x1u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u16);
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8028C040;
                } else {
                    cur_pc = 0x8028C030;
                }
            }
            0x8028C030 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    cur_pc = 0x8028C040;
                } else {
                    cur_pc = 0x8028C038;
                }
            }
            0x8028C038 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028C04C;
                } else {
                    cur_pc = 0x8028C040;
                }
            }
            0x8028C040 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[14] = n.r[13] | 0x2u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u16);
                cur_pc = 0x8028C04C;
            }
            0x8028C04C => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (46i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028C068;
                } else {
                    cur_pc = 0x8028C05C;
                }
            }
            0x8028C05C => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[8] = n.r[24] | 0x2u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u16);
                cur_pc = 0x8028C068;
            }
            0x8028C068 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (76i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C0A4; return;
                } else {
                    cur_pc = 0x8028C078;
                }
            }
            0x8028C078 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC74)) as i8 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8028C098;
                } else {
                    cur_pc = 0x8028C088;
                }
            }
            0x8028C088 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C0A4; return;
                } else {
                    cur_pc = 0x8028C098;
                }
            }
            0x8028C098 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[12] = n.r[11] | 0x4u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x8028C0A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C0A4 => {
                cyc += 3;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[13] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8028C0B4;
                } else {
                    cur_pc = 0x8028C0B0;
                }
            }
            0x8028C0B0 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_add(0xC74), 0u64 as u8);
                cur_pc = 0x8028C0B4;
            }
            0x8028C0B4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[24] = n.r[15] & 0x300u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8028C104;
                } else {
                    cur_pc = 0x8028C0C8;
                }
            }
            0x8028C0C8 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[25] = n.r[8] & 0x1u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028C104;
                } else {
                    cur_pc = 0x8028C0D8;
                }
            }
            0x8028C0D8 => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xC74)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028C0F0u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.cycles = cyc; n.pc = 0x8028BA1C; return;
            }
            0x8028C0F0 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = n.r[2] & 0xFFFFu64;
                n.r[10] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = n.r[10] | n.r[16];
                n.w16(n.r[9] as u32, n.r[11] as u16);
                cur_pc = 0x8028C104;
            }
            0x8028C104 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                n.r[14] = n.r[13] & 0xC000u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C154; return;
                } else {
                    cur_pc = 0x8028C118;
                }
            }
            0x8028C118 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[24] = n.r[15] & 0x2u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C154; return;
                } else {
                    cur_pc = 0x8028C128;
                }
            }
            0x8028C128 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC74)) as i8 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C144; return;
                } else {
                    cur_pc = 0x8028C138;
                }
            }
            0x8028C138 => {
                cyc += 3;
                n.r[25] = n.r[13] | 0x8000u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[12] as u32, n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C154; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028C144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C144 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[9] = n.r[11] | 0x4000u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                cur_pc = 0x8028C154;
            }
            0x8028C154 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[24] = n.r[15] & 0x2000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8028C170;
                } else {
                    cur_pc = 0x8028C168;
                }
            }
            0x8028C168 => {
                cyc += 3;
                n.r[8] = n.r[15] | 0x30u64;
                n.w16(n.r[14] as u32, n.r[8] as u16);
                cur_pc = 0x8028C170;
            }
            0x8028C170 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028C190 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] == n.r[15];
                n.w32((n.r[1] as u32).wrapping_sub(0x4F98), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C40C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028C1B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c1b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C1B4 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x5100), n.r[25] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x50FE), n.r[11] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C234; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c234(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C234 => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x50FC), n.r[15] as u16);
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x50FA), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x50F9), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFu64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x50F8), n.r[14] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8028C2B4;
            }
            0x8028C2B4 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x50FA)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028C2E0u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x24B4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c2e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C2E0 => {
                cyc += 26;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x50F4), n.r[2] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x50FA)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028C348u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x24B2)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C348 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x50F0), n.r[2] as u32);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x50EC), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[13] as u32);
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                cur_pc = 0x8028C3C8;
            }
            0x8028C3C8 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[6] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028C3E0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8028C41C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c3e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C3E0 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[24];
                n.w32((n.r[1] as u32).wrapping_sub(0x4F98), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C1B4; return;
                } else {
                    cur_pc = 0x8028C40C;
                }
            }
            0x8028C40C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c41c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C41C => {
                cyc += 33;
                n.r[5] = n.r[5] & 0xFFu64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x24BE)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16(n.r[4] as u32, n.r[24] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x24BC)) as i16 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C49C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c49c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C49C => {
                cyc += 33;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x24B8)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x4), n.r[13] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0xA), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x24BE)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x10), n.r[24] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x24BA)) as i16 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x8028C51C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c51c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C51C => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x24B8)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x1E0u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x14), n.r[13] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x1A), n.r[14] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x24BE)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x24BA)) as i16 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x22), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x8028C59C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c59c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C59C => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x24B6)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1E0u64;
                n.r[15] = 0x1E0u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x24), n.r[14] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x28), n.r[15] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x2A), n.r[24] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x24BE)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x30), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x24BC)) as i16 as i64 as u64;
                n.r[13] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C61C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c61c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C61C => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x32), n.r[12] as u16);
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x24B6)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x1E0u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x34), n.r[24] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x38), n.r[25] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x24C0)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x40), n.r[10] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x24BC)) as i16 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C69C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c69c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C69C => {
                cyc += 33;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x42), n.r[13] as u16);
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x24B8)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1E0u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x44), n.r[25] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x48), n.r[8] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x4A), 0u64 as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x24C0)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x50), n.r[11] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C71C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c71c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C71C => {
                cyc += 33;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x24BA)) as i16 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x52), n.r[14] as u16);
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x24B8)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x1E0u64;
                n.r[9] = 0x1E0u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x54), n.r[8] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x5A), n.r[10] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x24C0)) as i16 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x8028C79C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c79c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C79C => {
                cyc += 33;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x60), n.r[13] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x24BA)) as i16 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x62), n.r[24] as u16);
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x24B6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1E0u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x64), n.r[10] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x68), 0u64 as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x24C0)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C81C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c81c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C81C => {
                cyc += 22;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x70), n.r[14] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x24BC)) as i16 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x72), n.r[25] as u16);
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x24B6)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x7A), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x78), 0u64 as u16);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[4] as u32).wrapping_add(0x74), n.r[11] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028C874 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                cur_pc = 0x8028C87C;
            }
            0x8028C87C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CB1C; return;
                } else {
                    cur_pc = 0x8028C894;
                }
            }
            0x8028C894 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028C8BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c8bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C8BC => {
                cyc += 12;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x24AC)) as u64;
                let b_taken = n.r[12] != n.r[13];
                n.r[1] = 0x10000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CA2C; return;
                } else {
                    cur_pc = 0x8028C8EC;
                }
            }
            0x8028C8EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028C8F4u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE90C; return;
            }
            0x8028C8F4 => {
                cyc += 25;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[7] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[24] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[14] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[14];
                n.r[5] = n.r[24];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF8028C958u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C958 => {
                cyc += 21;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x24AE)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAFC; return;
                } else {
                    cur_pc = 0x8028C9AC;
                }
            }
            0x8028C9AC => {
                cyc += 7;
                n.r[11] = 0x1u64;
                n.w8((n.r[9] as u32).wrapping_add(0x7), n.r[11] as u8);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x70u64;
                n.r[31] = 0xFFFFFFFF8028C9C8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8028C9C8 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x50FA)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C9FC; return;
                } else {
                    cur_pc = 0x8028C9EC;
                }
            }
            0x8028C9EC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CA14; return;
                } else {
                    cur_pc = 0x8028C9F4;
                }
            }
            0x8028C9F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028C9FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028c9fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028C9FC => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x748E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x748E), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAFC; return;
                } else {
                    cur_pc = 0x8028CA14;
                }
            }
            0x8028CA14 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2400)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2400), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAFC; return;
                } else {
                    cur_pc = 0x8028CA2C;
                }
            }
            0x8028CA2C => {
                cyc += 29;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[5] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x24B0)) as i16 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[13] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[7] as u32) << 5) as i32 as i64 as u64;
                n.r[7] = n.r[24];
                n.r[6] = n.r[14];
                n.r[5] = n.r[13];
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028CAA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802CE880; return;
            }
            0x8028CAA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CAFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028CAA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028caa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CAA8 => {
                cyc += 20;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x8), n.r[24] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8028CAFC;
                } else {
                    cur_pc = 0x8028CAF8;
                }
            }
            0x8028CAF8 => {
                cyc += 2;
                n.w16((n.r[10] as u32).wrapping_add(0x8), 0u64 as u16);
                cur_pc = 0x8028CAFC;
            }
            0x8028CAFC => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[1] = if (n.r[11] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C894; return;
                } else {
                    cur_pc = 0x8028CB1C;
                }
            }
            0x8028CB1C => {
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

pub fn f_8028cb30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CB30 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xDF), 0u64 as u8);
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFCFF0000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFC0000u64;
                n.r[8] = n.r[8] | 0xF67Bu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8028CBB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cbb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CBB0 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[10] = 0x2205u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                cur_pc = 0x8028CC30;
            }
            0x8028CC30 => {
                cyc += 9;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), 0u32);
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028D47C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028CC54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cc54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CC54 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFAF00)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8028CC88;
                } else {
                    cur_pc = 0x8028CC7C;
                }
            }
            0x8028CC7C => {
                cyc += 3;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028D45C; return;
                } else {
                    cur_pc = 0x8028CC88;
                }
            }
            0x8028CC88 => {
                cyc += 18;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x50F9)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CD1C; return;
                } else {
                    cur_pc = 0x8028CCD0;
                }
            }
            0x8028CCD0 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CCE4; return;
                } else {
                    cur_pc = 0x8028CCDC;
                }
            }
            0x8028CCDC => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CD1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028CCE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cce4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CCE4 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB9000000u64;
                n.r[25] = n.r[25] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = 0x550000u64;
                n.r[8] = n.r[8] | 0x2078u64;
                n.r[10] = 0x1u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xDF), n.r[10] as u8);
                cur_pc = 0x8028CD1C;
            }
            0x8028CD1C => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x50F9)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CD8C; return;
                } else {
                    cur_pc = 0x8028CD40;
                }
            }
            0x8028CD40 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CD54; return;
                } else {
                    cur_pc = 0x8028CD4C;
                }
            }
            0x8028CD4C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CD8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028CD54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cd54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CD54 => {
                cyc += 15;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = 0x500000u64;
                n.r[9] = n.r[9] | 0x49D8u64;
                n.r[11] = 0x2u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xDF), n.r[11] as u8);
                cur_pc = 0x8028CD8C;
            }
            0x8028CD8C => {
                cyc += 19;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFA000000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = 0x4700000u64;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x50F8)) as i16 as i64 as u64;
                n.r[12] = n.r[12] | 0x80u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x8028CDD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cdd4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CDD4 => {
                cyc += 15;
                n.r[9] = n.r[8] & 0xFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028CE10u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x50EC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ce10(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CE10 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD100000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5100000u64;
                n.r[12] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x50F4)) as i32 as i64 as u64;
                n.r[11] = 0x7080000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.cycles = cyc; n.pc = 0x8028CE90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ce90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CE90 => {
                cyc += 33;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = 0x70F0000u64;
                n.r[13] = n.r[13] | 0xF200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF5100000u64;
                n.r[11] = n.r[11] | 0x800u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.cycles = cyc; n.pc = 0x8028CF10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cf10(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CF10 => {
                cyc += 33;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = 0x30000u64;
                n.r[9] = n.r[9] | 0xC03Cu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = 0x3C0000u64;
                n.r[24] = n.r[24] | 0x1E14u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = 0x3C0000u64;
                n.r[11] = n.r[11] | 0x461Eu64;
                n.cycles = cyc; n.pc = 0x8028CF90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028cf90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028CF90 => {
                cyc += 33;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = 0x280000u64;
                n.r[15] = n.r[15] | 0xA00u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = 0xA0000u64;
                n.r[12] = n.r[12] | 0x2832u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x140Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D010; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d010(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D010 => {
                cyc += 33;
                n.r[9] = 0x1E00000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBC000000u64;
                n.r[12] = n.r[12] | 0x3C0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = 0x1E00000u64;
                n.r[24] = n.r[24] | 0x1E0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x640Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = 0x1E0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x8C0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8028D090; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d090(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D090 => {
                cyc += 33;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC010000u64;
                n.r[13] = n.r[13] | 0x2C0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D110; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d110(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D110 => {
                cyc += 33;
                n.r[14] = 0x1E00000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBC010000u64;
                n.r[8] = n.r[8] | 0x40Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0x1E00000u64;
                n.r[10] = n.r[10] | 0x1E0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0xDC0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0x1E0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0xB40Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8028D190; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d190(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D190 => {
                cyc += 33;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0x460000u64;
                n.r[15] = n.r[15] | 0x3228u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = 0x460000u64;
                n.r[12] = n.r[12] | 0x3C32u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028D210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d210(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D210 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5100000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x50F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0x7080000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                n.cycles = cyc; n.pc = 0x8028D290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d290(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D290 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0x70F0000u64;
                n.r[9] = n.r[9] | 0xF200u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[8] = n.r[8] | 0x800u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = 0x80000u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D310; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d310(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D310 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0x30000u64;
                n.r[25] = n.r[25] | 0xC03Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x640Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x3C0Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0x1E00000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0xDC0Cu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8028D390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d390(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D390 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0x1E00000u64;
                n.r[12] = n.r[12] | 0x1E0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC010000u64;
                n.r[15] = n.r[15] | 0x40Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0x1E0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0x320000u64;
                n.r[24] = n.r[24] | 0x140Au64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8028D410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d410(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D410 => {
                cyc += 20;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0x140000u64;
                n.r[11] = n.r[11] | 0x323Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x8028D45C;
            }
            0x8028D45C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[14] as u32);
                n.r[1] = if (n.r[14] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028CC54; return;
                } else {
                    cur_pc = 0x8028D47C;
                }
            }
            0x8028D47C => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d4c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D4C0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49F0), 0u32);
                cur_pc = 0x8028D4C8;
            }
            0x8028D4C8 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49EC), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x49E8), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49E4), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == n.r[15];
                n.w8((n.r[1] as u32).wrapping_sub(0x49E0), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DA4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028D504; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d504(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D504 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F90), n.r[8] as u32);
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F8C), n.r[13] as u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d584(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D584 => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F88), n.r[9] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028D5B8u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d5b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D5B8 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x6CD4)) as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F8C), n.r[2] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6D), n.r[25] as u8);
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x6)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F82), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x8028D638; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D638 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x7)) as u64;
                n.r[25] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F80), n.r[24] as u16);
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x12), n.r[14] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                cur_pc = 0x8028D6B8;
            }
            0x8028D6B8 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028D6C4u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x245C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d6c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D6C4 => {
                cyc += 24;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F64), n.r[2] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028D724u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x245A)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d724(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D724 => {
                cyc += 24;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F60), n.r[2] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028D784u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2458)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d784(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D784 => {
                cyc += 24;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F5C), n.r[2] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028D7E4u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2456)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d7e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D7E4 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F58), n.r[2] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F84), 0u64 as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F7C), 0u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x8028D864; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d864(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D864 => {
                cyc += 33;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), 0u64 as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F77), 0u64 as u8);
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F76), n.r[24] as u16);
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D8E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d8e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D8E4 => {
                cyc += 33;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F74), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F70), 0u64 as u16);
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6E), 0u64 as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6C), 0u64 as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D964; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d964(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D964 => {
                cyc += 33;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F6A), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F68), 0u64 as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F66), 0u64 as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F78), n.r[8] as u8);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D9E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028d9e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028D9E4 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F54), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028DA20u64;
                n.r[5] = n.r8((n.r[8] as u32).wrapping_add(0xE)) as u64;
                n.cycles = cyc; n.pc = 0x8028DA5C; return;
            }
            0x8028DA20 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[11];
                n.w32((n.r[1] as u32).wrapping_sub(0x49F0), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028D504; return;
                } else {
                    cur_pc = 0x8028DA4C;
                }
            }
            0x8028DA4C => {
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

pub fn f_8028da5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DA5C => {
                cyc += 33;
                n.r[5] = n.r[5] & 0xFFu64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2466)) as i16 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16(n.r[4] as u32, n.r[15] as u16);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2464)) as i16 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x2), n.r[25] as u16);
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x2460)) as i16 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0xA), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x4), n.r[9] as u16);
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x2466)) as i16 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DADC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dadc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DADC => {
                cyc += 33;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x10), n.r[11] as u16);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x2462)) as i16 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x12), n.r[13] as u16);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2460)) as i16 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x3E0u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x1A), n.r[24] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x14), n.r[15] as u16);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2466)) as i16 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x20), n.r[8] as u16);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2462)) as i16 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DB5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028db5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DB5C => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x22), n.r[10] as u16);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x245E)) as i16 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x3E0u64;
                n.r[14] = 0x3E0u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x2A), n.r[14] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x28), n.r[13] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x24), n.r[12] as u16);
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x2466)) as i16 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2464)) as i16 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x32), n.r[8] as u16);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x245E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x3E0u64;
                n.cycles = cyc; n.pc = 0x8028DBDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dbdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DBDC => {
                cyc += 33;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x38), n.r[11] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x34), n.r[10] as u16);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x2468)) as i16 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x40), n.r[13] as u16);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2464)) as i16 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x42), n.r[15] as u16);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2460)) as i16 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x3E0u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x48), n.r[8] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x4A), 0u64 as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x44), n.r[25] as u16);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2468)) as i16 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DC5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dc5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DC5C => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x50), n.r[10] as u16);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2462)) as i16 as i64 as u64;
                n.r[13] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x52), n.r[12] as u16);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x2460)) as i16 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x3E0u64;
                n.r[24] = 0x3E0u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x5A), n.r[24] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x58), n.r[15] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x54), n.r[14] as u16);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2468)) as i16 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x60), n.r[8] as u16);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2462)) as i16 as i64 as u64;
                n.r[11] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DCDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dcdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DCDC => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x62), n.r[10] as u16);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x245E)) as i16 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x3E0u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[4] as u32).wrapping_add(0x6A), n.r[13] as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x68), 0u64 as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x64), n.r[12] as u16);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2468)) as i16 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x70), n.r[15] as u16);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2464)) as i16 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x72), n.r[25] as u16);
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x245E)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x7A), 0u64 as u16);
                n.w16((n.r[4] as u32).wrapping_add(0x78), 0u64 as u16);
                cur_pc = 0x8028DD5C;
            }
            0x8028DD5C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[4] as u32).wrapping_add(0x74), n.r[9] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dd64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DD64 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028DD9Cu64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDA10; return;
            }
            0x8028DD9C => {
                cyc += 29;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x5u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F77), n.r[8] as u8);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F78), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x4F50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xAu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0x190u64;
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DE44; return;
                } else {
                    cur_pc = 0x8028DE10;
                }
            }
            0x8028DE10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028DE18u64;
                n.r[4] = n.r[25];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028de18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DE18 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028DE20u64;
                n.cycles = cyc; n.pc = 0x8028DE94; return;
            }
            0x8028DE20 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8028DE44;
                } else {
                    cur_pc = 0x8028DE30;
                }
            }
            0x8028DE30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x73u64;
                n.r[31] = 0xFFFFFFFF8028DE44u64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8028DE44 => {
                cyc += 9;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4F4C)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028DE70;
                } else {
                    cur_pc = 0x8028DE68;
                }
            }
            0x8028DE68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028DE70u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x8028DE70 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x10u64;
                n.r[31] = 0xFFFFFFFF8028DE84u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8028DE84 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028DE94 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                cur_pc = 0x8028DE9C;
            }
            0x8028DE9C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DF08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028DEAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028deac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DEAC => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8028DEE8;
                } else {
                    cur_pc = 0x8028DED4;
                }
            }
            0x8028DED4 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8028DEE8;
                } else {
                    cur_pc = 0x8028DEE0;
                }
            }
            0x8028DEE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    cur_pc = 0x8028DF0C;
                } else {
                    cur_pc = 0x8028DEE8;
                }
            }
            0x8028DEE8 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028DEAC; return; }
                    cur_pc = 0x8028DEAC;
                } else {
                    cur_pc = 0x8028DF08;
                }
            }
            0x8028DF08 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8028DF0C;
            }
            0x8028DF0C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028DF14 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                cur_pc = 0x8028DF1C;
            }
            0x8028DF1C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E998; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028DF34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028df34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DF34 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x19)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DFC8; return;
                } else {
                    cur_pc = 0x8028DF5C;
                }
            }
            0x8028DF5C => {
                cyc += 12;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x19), n.r[10] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x19)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DFC8; return;
                } else {
                    cur_pc = 0x8028DF8C;
                }
            }
            0x8028DF8C => {
                cyc += 12;
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F0), n.r[24] as u32);
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F8), n.r[9] as u32);
                n.r[10] = n.r16((n.r[14] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DFC8; return;
                } else {
                    cur_pc = 0x8028DFBC;
                }
            }
            0x8028DFBC => {
                cyc += 3;
                n.r[4] = n.r16((n.r[14] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028DFC8u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x802CDAE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028dfc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028DFC8 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E978; return;
                } else {
                    cur_pc = 0x8028DFF0;
                }
            }
            0x8028DFF0 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E03C; return;
                } else {
                    cur_pc = 0x8028DFFC;
                }
            }
            0x8028DFFC => {
                cyc += 3;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E03C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

