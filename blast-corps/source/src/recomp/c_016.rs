// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80206824 {
            if v_pc < 0x80206408 {
                if v_pc < 0x802061A8 {
                    if v_pc >= 0x80206008 && v_pc <= 0x80206044 { f_80206008(n); }
                    else                     if v_pc >= 0x80206074 && v_pc <= 0x80206114 { f_80206074(n); }
                    else                     if v_pc >= 0x8020611C && v_pc <= 0x802061A0 { f_8020611c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802061A8 && v_pc <= 0x8020621C { f_802061a8(n); }
                    else                     if v_pc >= 0x8020622C && v_pc <= 0x802062AC { f_8020622c(n); }
                    else                     if v_pc >= 0x802062D0 && v_pc <= 0x8020635C { f_802062d0(n); }
                    else                     if v_pc >= 0x80206364 && v_pc <= 0x80206404 { f_80206364(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x802065C0 {
                    if v_pc >= 0x80206408 && v_pc <= 0x80206478 { f_80206408(n); }
                    else                     if v_pc >= 0x8020647C && v_pc <= 0x802064E0 { f_8020647c(n); }
                    else                     if v_pc >= 0x80206520 && v_pc <= 0x802065A4 { f_80206520(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802065C0 && v_pc <= 0x80206638 { f_802065c0(n); }
                    else                     if v_pc >= 0x80206664 && v_pc <= 0x802066DC { f_80206664(n); }
                    else                     if v_pc >= 0x8020670C && v_pc <= 0x80206784 { f_8020670c(n); }
                    else                     if v_pc >= 0x80206788 && v_pc <= 0x80206804 { f_80206788(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        } else {
            if v_pc < 0x80206C84 {
                if v_pc < 0x80206A1C {
                    if v_pc >= 0x80206824 && v_pc <= 0x802068C0 { f_80206824(n); }
                    else                     if v_pc >= 0x802068CC && v_pc <= 0x8020693C { f_802068cc(n); }
                    else                     if v_pc >= 0x80206970 && v_pc <= 0x80206A18 { f_80206970(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x80206A1C && v_pc <= 0x80206AB4 { f_80206a1c(n); }
                    else                     if v_pc >= 0x80206AC0 && v_pc <= 0x80206B58 { f_80206ac0(n); }
                    else                     if v_pc >= 0x80206B68 && v_pc <= 0x80206BC4 { f_80206b68(n); }
                    else                     if v_pc >= 0x80206BEC && v_pc <= 0x80206C7C { f_80206bec(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x80206E64 {
                    if v_pc >= 0x80206C84 && v_pc <= 0x80206CEC { f_80206c84(n); }
                    else                     if v_pc >= 0x80206D20 && v_pc <= 0x80206DB4 { f_80206d20(n); }
                    else                     if v_pc >= 0x80206DD0 && v_pc <= 0x80206E54 { f_80206dd0(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x80206E64 && v_pc <= 0x80206ED4 { f_80206e64(n); }
                    else                     if v_pc >= 0x80206EFC && v_pc <= 0x80206F60 { f_80206efc(n); }
                    else                     if v_pc >= 0x80206FA8 && v_pc <= 0x80206FE0 { f_80206fa8(n); }
                    else                     if v_pc >= 0x8020701C && v_pc <= 0x8020707C { f_8020701c(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80206008 || nxt > 0x8020707C { return; }
    }
}

pub fn f_80206008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206008 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80206020;
                } else {
                    cur_pc = 0x80206018;
                }
            }
            0x80206018 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80206020;
                }
            }
            0x80206020 => {
                cyc += 6;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[15] = n.r[13] & 0x1u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80206040;
                } else {
                    cur_pc = 0x80206038;
                }
            }
            0x80206038 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80206040;
                }
            }
            0x80206040 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                cur_pc = 0x80206044;
            }
            0x80206044 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[25] as u32) as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0xC), n.r[10] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206044; return; }
                    cur_pc = 0x80206044;
                } else {
                    n.cycles = cyc; n.pc = 0x80206074; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206074(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206074 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[6] = 0x7u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x1B)) as u64;
                n.r[13] = 0x10u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = 0x8u64;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x1A)) as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x64), n.r[11] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x64)) as u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x64)) as u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x64)) as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                cur_pc = 0x802060F4;
            }
            0x802060F4 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206104u64;
                n.r[7] = ((n.r[25] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80206104 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020611C; return;
                } else {
                    cur_pc = 0x80206114;
                }
            }
            0x80206114 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8020611C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020611c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020611C => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80206120;
            }
            0x80206120 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80206130 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80206170;
                } else {
                    cur_pc = 0x8020614C;
                }
            }
            0x8020614C => {
                cyc += 3;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80206158u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80206158 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80206170;
                } else {
                    cur_pc = 0x80206168;
                }
            }
            0x80206168 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020621C; return;
                } else {
                    cur_pc = 0x80206170;
                }
            }
            0x80206170 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206188u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80206188 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802061D8; return;
                } else {
                    cur_pc = 0x80206198;
                }
            }
            0x80206198 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802061A8; return;
                } else {
                    cur_pc = 0x802061A0;
                }
            }
            0x802061A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020621C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802061A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802061a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802061A8 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802061C0u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x802061C0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802061D8;
                } else {
                    cur_pc = 0x802061D0;
                }
            }
            0x802061D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    cur_pc = 0x8020621C;
                } else {
                    cur_pc = 0x802061D8;
                }
            }
            0x802061D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x802061DC;
            }
            0x802061DC => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0xC)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x1C)) as u64;
                let b_taken = n.r[12] == n.r[14];
                if b_taken {
                    cur_pc = 0x80206204;
                } else {
                    cur_pc = 0x802061FC;
                }
            }
            0x802061FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8020621C;
                } else {
                    cur_pc = 0x80206204;
                }
            }
            0x80206204 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802061DC; return; }
                    cur_pc = 0x802061DC;
                } else {
                    cur_pc = 0x80206218;
                }
            }
            0x80206218 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8020621C;
            }
            0x8020621C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020622c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020622C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80206278;
                } else {
                    cur_pc = 0x80206254;
                }
            }
            0x80206254 => {
                cyc += 3;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80206260u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80206260 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80206278;
                } else {
                    cur_pc = 0x80206270;
                }
            }
            0x80206270 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020653C; return;
                } else {
                    cur_pc = 0x80206278;
                }
            }
            0x80206278 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80206290;
                } else {
                    cur_pc = 0x80206284;
                }
            }
            0x80206284 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x8020629C;
                } else {
                    cur_pc = 0x80206290;
                }
            }
            0x80206290 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                cur_pc = 0x8020629C;
            }
            0x8020629C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802062D8; return;
                } else {
                    cur_pc = 0x802062AC;
                }
            }
            0x802062AC => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[15] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802062D0u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205860; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802062d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802062D0 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1), n.r[2] as u8);
                cur_pc = 0x802062D8;
            }
            0x802062D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x802062DC;
            }
            0x802062DC => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206364; return;
                } else {
                    cur_pc = 0x802062FC;
                }
            }
            0x802062FC => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[7] = n.r[10];
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206328u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80206328 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020635Cu64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x8020635C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206394; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80206364; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206364(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206364 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206390u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80206390 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                cur_pc = 0x80206394;
            }
            0x80206394 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802063A8;
                } else {
                    cur_pc = 0x802063A0;
                }
            }
            0x802063A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020653C; return;
                } else {
                    cur_pc = 0x802063A8;
                }
            }
            0x802063A8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802062DC; return;
                } else {
                    cur_pc = 0x802063BC;
                }
            }
            0x802063BC => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206538; return;
                } else {
                    cur_pc = 0x802063C8;
                }
            }
            0x802063C8 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[24] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802063ECu64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205860; return;
            }
            0x802063EC => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[2] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[11] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802064DC; return;
                } else {
                    cur_pc = 0x80206404;
                }
            }
            0x80206404 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x80206408; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206408 => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = n.r[14];
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206444u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80206444 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206408; return; }
                    cur_pc = 0x80206408;
                } else {
                    cur_pc = 0x8020645C;
                }
            }
            0x8020645C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[24] == n.r[10];
                if b_taken {
                    cur_pc = 0x80206478;
                } else {
                    cur_pc = 0x80206470;
                }
            }
            0x80206470 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020653C; return;
                } else {
                    cur_pc = 0x80206478;
                }
            }
            0x80206478 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x8020647C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020647c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020647C => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[9] = n.r32((n.r[14] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = n.r[13];
                n.r[31] = 0xFFFFFFFF802064BCu64;
                n.r[6] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x802064BC => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020647C; return; }
                    cur_pc = 0x8020647C;
                } else {
                    cur_pc = 0x802064D4;
                }
            }
            0x802064D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206538; return;
                } else {
                    cur_pc = 0x802064DC;
                }
            }
            0x802064DC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x802064E0;
            }
            0x802064E0 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = n.r[9];
                n.r[31] = 0xFFFFFFFF80206520u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206520(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206520 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802064E0; return;
                } else {
                    cur_pc = 0x80206538;
                }
            }
            0x80206538 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8020653C;
            }
            0x8020653C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8020654C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x80206560;
            }
            0x80206560 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x28), n.r[15] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206560; return; }
                    cur_pc = 0x80206560;
                } else {
                    cur_pc = 0x80206588;
                }
            }
            0x80206588 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[6] = 0x400u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802065A4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x802065A4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802065c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802065C0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802065F8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x802065F8 => {
                cyc += 6;
                n.r[24] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[24] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206610u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.cycles = cyc; n.pc = 0x80206804; return;
            }
            0x80206610 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206620u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80206620 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80206634u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206634 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                cur_pc = 0x80206638;
            }
            0x80206638 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5410), n.r[25] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206638; return; }
                    cur_pc = 0x80206638;
                } else {
                    n.cycles = cyc; n.pc = 0x80206664; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206664(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206664 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x53D4), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020667Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x8020667C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80206690u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206690 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x802066D0;
                } else {
                    cur_pc = 0x802066A4;
                }
            }
            0x802066A4 => {
                cyc += 2;
                let b_taken = (n.r[13] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                if b_taken {
                    cur_pc = 0x802066D0;
                } else {
                    cur_pc = 0x802066AC;
                }
            }
            0x802066AC => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802066AC; return; }
                    cur_pc = 0x802066AC;
                } else {
                    cur_pc = 0x802066D0;
                }
            }
            0x802066D0 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802066DC;
            }
            0x802066DC => {
                cyc += 12;
                n.r[1] = n.lwl(n.r[1], n.r[10] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[10] as u32).wrapping_add(0x3));
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[10] as u32).wrapping_sub(0x8));
                n.r[1] = n.lwr(n.r[1], (n.r[10] as u32).wrapping_sub(0x5));
                n.w32((n.r[9] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[10] as u32).wrapping_sub(0x4));
                n.r[1] = n.lwr(n.r[1], (n.r[10] as u32).wrapping_sub(0x1));
                let b_taken = n.r[10] != n.r[12];
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802066DC; return; }
                    cur_pc = 0x802066DC;
                } else {
                    n.cycles = cyc; n.pc = 0x8020670C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020670c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020670C => {
                cyc += 8;
                n.r[1] = n.lwl(n.r[1], n.r[10] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[10] as u32).wrapping_add(0x3));
                n.w32(n.r[9] as u32, n.r[1] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[14] = n.r[13] & 0xC0u64;
                n.r[15] = ((n.r[14] as i32) >> 4) as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802067BC; return;
                } else {
                    cur_pc = 0x8020672C;
                }
            }
            0x8020672C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206738u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205790; return;
            }
            0x80206738 => {
                cyc += 5;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[2] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[24] == n.r[8];
                if b_taken {
                    cur_pc = 0x80206784;
                } else {
                    cur_pc = 0x8020674C;
                }
            }
            0x8020674C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206758u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203404; return;
            }
            0x80206758 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80206778;
                } else {
                    cur_pc = 0x80206768;
                }
            }
            0x80206768 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206770u64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80206770 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802067F0; return;
                } else {
                    cur_pc = 0x80206778;
                }
            }
            0x80206778 => {
                cyc += 3;
                n.r[11] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802067BC; return;
                } else {
                    cur_pc = 0x80206784;
                }
            }
            0x80206784 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                n.cycles = cyc; n.pc = 0x80206788; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206788(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206788 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x32)) as u64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (32i64) { 1 } else { 0 };
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[24] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206788; return; }
                    cur_pc = 0x80206788;
                } else {
                    cur_pc = 0x802067BC;
                }
            }
            0x802067BC => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802067E4;
                } else {
                    cur_pc = 0x802067CC;
                }
            }
            0x802067CC => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = if (n.r[25] as i64) < (0i64) { 1 } else { 0 };
                n.r[16] = n.r[16] ^ 0x1u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206634; return;
                } else {
                    cur_pc = 0x802067E4;
                }
            }
            0x802067E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802067ECu64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x802067EC => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                cur_pc = 0x802067F0;
            }
            0x802067F0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80206804 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.cycles = cyc; n.pc = 0x80206824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206824 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5410), 0u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206824; return; }
                    cur_pc = 0x80206824;
                } else {
                    cur_pc = 0x8020684C;
                }
            }
            0x8020684C => {
                cyc += 13;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0x3u64;
                n.r[12] = 0x21u64;
                n.r[13] = 0x2u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x53D4), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1D), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1E), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[13] as u8);
                n.r[31] = 0xFFFFFFFF80206880u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as u64;
                n.cycles = cyc; n.pc = 0x802056E0; return;
            }
            0x80206880 => {
                cyc += 8;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as u64;
                n.r[25] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[25] as u8);
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r[2] | n.r[15];
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x8020689C;
            }
            0x8020689C => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0xFFu64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x22), n.r[8] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020689C; return; }
                    cur_pc = 0x8020689C;
                } else {
                    cur_pc = 0x802068C0;
                }
            }
            0x802068C0 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206900; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802068CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802068cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802068CC => {
                cyc += 2;
                let b_taken = (n.r[13] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                if b_taken {
                    cur_pc = 0x80206900;
                } else {
                    cur_pc = 0x802068D4;
                }
            }
            0x802068D4 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8(n.r[14] as u32, 0u64 as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802068D4; return; }
                    cur_pc = 0x802068D4;
                } else {
                    cur_pc = 0x80206900;
                }
            }
            0x80206900 => {
                cyc += 4;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                cur_pc = 0x8020690C;
            }
            0x8020690C => {
                cyc += 12;
                n.r[1] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.swl((n.r[10] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.swr((n.r[10] as u32).wrapping_sub(0x9), n.r[1] as u32);
                n.r[1] = n.r32((n.r[11] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.swl((n.r[10] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.swr((n.r[10] as u32).wrapping_sub(0x5), n.r[1] as u32);
                n.r[1] = n.r32((n.r[11] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.swl((n.r[10] as u32).wrapping_sub(0x4), n.r[1] as u32);
                let b_taken = n.r[11] != n.r[13];
                n.swr((n.r[10] as u32).wrapping_sub(0x1), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020690C; return; }
                    cur_pc = 0x8020690C;
                } else {
                    cur_pc = 0x8020693C;
                }
            }
            0x8020693C => {
                cyc += 12;
                n.r[1] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFEu64;
                n.swl(n.r[10] as u32, n.r[1] as u32);
                n.swr((n.r[10] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.w8(n.r[15] as u32, n.r[24] as u8);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206970(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206970 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                let b_taken = n.r[24] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802069D0;
                } else {
                    cur_pc = 0x802069B0;
                }
            }
            0x802069B0 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.r[1] = if (n.r[25] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802069D0;
                } else {
                    cur_pc = 0x802069C0;
                }
            }
            0x802069C0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802069D0;
                } else {
                    cur_pc = 0x802069C8;
                }
            }
            0x802069C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206B8C; return;
                } else {
                    cur_pc = 0x802069D0;
                }
            }
            0x802069D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802069D8u64;
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x802069D8 => {
                cyc += 7;
                n.r[8] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[8] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as u64;
                n.r[31] = 0xFFFFFFFF802069F4u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206BA0; return;
            }
            0x802069F4 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206A04u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80206A04 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80206A18u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206A18 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                n.cycles = cyc; n.pc = 0x80206A1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206a1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206A1C => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5410), n.r[9] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206A1C; return; }
                    cur_pc = 0x80206A1C;
                } else {
                    cur_pc = 0x80206A48;
                }
            }
            0x80206A48 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x53D4), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206A60u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80206A60 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80206A74u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206A74 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80206AB4;
                } else {
                    cur_pc = 0x80206A88;
                }
            }
            0x80206A88 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                if b_taken {
                    cur_pc = 0x80206AB4;
                } else {
                    cur_pc = 0x80206A90;
                }
            }
            0x80206A90 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206A90; return; }
                    cur_pc = 0x80206A90;
                } else {
                    cur_pc = 0x80206AB4;
                }
            }
            0x80206AB4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206AC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206ac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206AC0 => {
                cyc += 12;
                n.r[1] = n.lwl(n.r[1], n.r[12] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0x3));
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[12] as u32).wrapping_sub(0x8));
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_sub(0x5));
                n.w32((n.r[11] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[12] as u32).wrapping_sub(0x4));
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_sub(0x1));
                let b_taken = n.r[12] != n.r[14];
                n.w32((n.r[11] as u32).wrapping_sub(0x4), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206AC0; return; }
                    cur_pc = 0x80206AC0;
                } else {
                    cur_pc = 0x80206AF0;
                }
            }
            0x80206AF0 => {
                cyc += 8;
                n.r[1] = n.lwl(n.r[1], n.r[12] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0x3));
                n.w32(n.r[11] as u32, n.r[1] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[24] = n.r[15] & 0xC0u64;
                n.r[25] = ((n.r[24] as i32) >> 4) as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80206B58;
                } else {
                    cur_pc = 0x80206B10;
                }
            }
            0x80206B10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206B18u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205790; return;
            }
            0x80206B18 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[2] == n.r[8];
                if b_taken {
                    cur_pc = 0x80206B58;
                } else {
                    cur_pc = 0x80206B24;
                }
            }
            0x80206B24 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206B30u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203404; return;
            }
            0x80206B30 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80206B50;
                } else {
                    cur_pc = 0x80206B40;
                }
            }
            0x80206B40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206B48u64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80206B48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206B8C; return;
                } else {
                    cur_pc = 0x80206B50;
                }
            }
            0x80206B50 => {
                cyc += 3;
                n.r[9] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                cur_pc = 0x80206B58;
            }
            0x80206B58 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206B80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80206B68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206b68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206B68 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = if (n.r[14] as i64) < (0i64) { 1 } else { 0 };
                n.r[16] = n.r[16] ^ 0x1u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206A18; return;
                } else {
                    cur_pc = 0x80206B80;
                }
            }
            0x80206B80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206B88u64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80206B88 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                cur_pc = 0x80206B8C;
            }
            0x80206B8C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80206BA0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x80206BC4;
            }
            0x80206BC4 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5410), 0u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206BC4; return; }
                    cur_pc = 0x80206BC4;
                } else {
                    n.cycles = cyc; n.pc = 0x80206BEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206bec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206BEC => {
                cyc += 13;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0x23u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x3u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x53D4), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1D), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1E), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[13] as u8);
                n.r[31] = 0xFFFFFFFF80206C20u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as u64;
                n.cycles = cyc; n.pc = 0x802056E0; return;
            }
            0x80206C20 => {
                cyc += 8;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as u64;
                n.r[25] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[25] as u8);
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r[2] | n.r[15];
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x80206C3C;
            }
            0x80206C3C => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x22), n.r[9] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (32i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206C3C; return; }
                    cur_pc = 0x80206C3C;
                } else {
                    cur_pc = 0x80206C70;
                }
            }
            0x80206C70 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206CB0; return;
                } else {
                    cur_pc = 0x80206C7C;
                }
            }
            0x80206C7C => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206CB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80206C84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206c84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206C84 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, 0u64 as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206C84; return; }
                    cur_pc = 0x80206C84;
                } else {
                    cur_pc = 0x80206CB0;
                }
            }
            0x80206CB0 => {
                cyc += 4;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                cur_pc = 0x80206CBC;
            }
            0x80206CBC => {
                cyc += 12;
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.swl((n.r[13] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_sub(0x9), n.r[1] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.swl((n.r[13] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_sub(0x5), n.r[1] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.swl((n.r[13] as u32).wrapping_sub(0x4), n.r[1] as u32);
                let b_taken = n.r[14] != n.r[24];
                n.swr((n.r[13] as u32).wrapping_sub(0x1), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206CBC; return; }
                    cur_pc = 0x80206CBC;
                } else {
                    cur_pc = 0x80206CEC;
                }
            }
            0x80206CEC => {
                cyc += 12;
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[9] = 0xFEu64;
                n.swl(n.r[13] as u32, n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206D20 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80206D44u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x80206D44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206D4Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80206EC0; return;
            }
            0x80206D4C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206D5Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80206D5C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206D70u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206D70 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206D80u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80206D80 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206D94u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80206D94 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80206DA0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206FBC; return;
            }
            0x80206DA0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xD7F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206E00; return;
                } else {
                    cur_pc = 0x80206DB4;
                }
            }
            0x80206DB4 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x26)) as u64;
                n.r[9] = n.r[8] & 0x4u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206DE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80206DD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206dd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206DD0 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80206E00;
                } else {
                    cur_pc = 0x80206DE0;
                }
            }
            0x80206DE0 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206DB4; return;
                } else {
                    cur_pc = 0x80206E00;
                }
            }
            0x80206E00 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[24];
                if b_taken {
                    cur_pc = 0x80206E18;
                } else {
                    cur_pc = 0x80206E14;
                }
            }
            0x80206E14 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x80206E18;
            }
            0x80206E18 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206D44; return;
                } else {
                    cur_pc = 0x80206E24;
                }
            }
            0x80206E24 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0xD7F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206E98; return;
                } else {
                    cur_pc = 0x80206E38;
                }
            }
            0x80206E38 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206E78; return;
                } else {
                    cur_pc = 0x80206E54;
                }
            }
            0x80206E54 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = n.r[14] & 0x1u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206E78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80206E64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206e64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206E64 => {
                cyc += 6;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[25] = 0x1u64;
                n.r[8] = ((n.r[25] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[8];
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[10] as u8);
                cur_pc = 0x80206E78;
            }
            0x80206E78 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206E38; return;
                } else {
                    cur_pc = 0x80206E98;
                }
            }
            0x80206E98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80206EA0u64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80206EA0 => {
                cyc += 8;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[14] as u8);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80206EC0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[4] as u8);
                n.w32(n.r[29] as u32, 0u32);
                cur_pc = 0x80206ED4;
            }
            0x80206ED4 => {
                cyc += 10;
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5410), 0u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32(n.r[29] as u32, n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206ED4; return; }
                    cur_pc = 0x80206ED4;
                } else {
                    n.cycles = cyc; n.pc = 0x80206EFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206efc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206EFC => {
                cyc += 25;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0x1u64;
                n.r[12] = 0x3u64;
                n.r[13] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x53D4), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x6), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[4] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x8), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x9), n.r[14] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xA), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[24] as u8);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206FA8; return;
                } else {
                    cur_pc = 0x80206F60;
                }
            }
            0x80206F60 => {
                cyc += 18;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.swl(n.r[8] as u32, n.r[1] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.swr((n.r[8] as u32).wrapping_add(0x7), n.r[11] as u32);
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80206F60; return; }
                    cur_pc = 0x80206F60;
                } else {
                    n.cycles = cyc; n.pc = 0x80206FA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80206fa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80206FA8 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFEu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[10] as u32, n.r[25] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80206FBC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xD7F)) as u64;
                cur_pc = 0x80206FC4;
            }
            0x80206FC4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020707C; return;
                } else {
                    cur_pc = 0x80206FE0;
                }
            }
            0x80206FE0 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[25] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[25] as u32).wrapping_add(0x3));
                n.w32(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = n.lwl(n.r[9], (n.r[25] as u32).wrapping_add(0x4));
                n.r[9] = n.lwr(n.r[9], (n.r[25] as u32).wrapping_add(0x7));
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xE)) as u64;
                n.r[11] = n.r[10] & 0xC0u64;
                n.r[12] = ((n.r[11] as i32) >> 4) as i64 as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x3), n.r[12] as u8);
                n.r[13] = n.r8((n.r[5] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80207050; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8020701C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020701c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020701C => {
                cyc += 14;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x10)) as u64;
                n.r[11] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = n.r[15] | n.r[8];
                n.w16(n.r[5] as u32, n.r[24] as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x12)) as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x2), n.r[25] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[12] = ((n.r[11] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = n.r[9] | n.r[12];
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[13] as u8);
                cur_pc = 0x80207050;
            }
            0x80207050 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0xD7F)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206FE0; return;
                } else {
                    cur_pc = 0x8020707C;
                }
            }
            0x8020707C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[4] as u32, n.r[11] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

