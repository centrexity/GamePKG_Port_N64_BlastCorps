// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8029D050 {
            if v_pc < 0x8029C86C {
                if v_pc < 0x8029C454 {
                    if v_pc < 0x8029C1D8 {
                        if v_pc >= 0x8029C000 && v_pc <= 0x8029C09C { f_8029c000(n); }
                        else                         if v_pc >= 0x8029C0A8 && v_pc <= 0x8029C114 { f_8029c0a8(n); }
                        else                         if v_pc >= 0x8029C138 && v_pc <= 0x8029C1D4 { f_8029c138(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029C1D8 && v_pc <= 0x8029C26C { f_8029c1d8(n); }
                        else                         if v_pc >= 0x8029C270 && v_pc <= 0x8029C300 { f_8029c270(n); }
                        else                         if v_pc >= 0x8029C308 && v_pc <= 0x8029C3A8 { f_8029c308(n); }
                        else                         if v_pc >= 0x8029C3B4 && v_pc <= 0x8029C43C { f_8029c3b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029C5EC {
                        if v_pc >= 0x8029C454 && v_pc <= 0x8029C4C4 { f_8029c454(n); }
                        else                         if v_pc >= 0x8029C4DC && v_pc <= 0x8029C574 { f_8029c4dc(n); }
                        else                         if v_pc >= 0x8029C588 && v_pc <= 0x8029C5B4 { f_8029c588(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029C5EC && v_pc <= 0x8029C66C { f_8029c5ec(n); }
                        else                         if v_pc >= 0x8029C680 && v_pc <= 0x8029C71C { f_8029c680(n); }
                        else                         if v_pc >= 0x8029C728 && v_pc <= 0x8029C7BC { f_8029c728(n); }
                        else                         if v_pc >= 0x8029C7C4 && v_pc <= 0x8029C860 { f_8029c7c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029CC8C {
                    if v_pc < 0x8029CA48 {
                        if v_pc >= 0x8029C86C && v_pc <= 0x8029C8E0 { f_8029c86c(n); }
                        else                         if v_pc >= 0x8029C914 && v_pc <= 0x8029C9A0 { f_8029c914(n); }
                        else                         if v_pc >= 0x8029C9A8 && v_pc <= 0x8029CA2C { f_8029c9a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029CA48 && v_pc <= 0x8029CAB4 { f_8029ca48(n); }
                        else                         if v_pc >= 0x8029CABC && v_pc <= 0x8029CB40 { f_8029cabc(n); }
                        else                         if v_pc >= 0x8029CB54 && v_pc <= 0x8029CBD8 { f_8029cb54(n); }
                        else                         if v_pc >= 0x8029CBE0 && v_pc <= 0x8029CC80 { f_8029cbe0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029CE3C {
                        if v_pc >= 0x8029CC8C && v_pc <= 0x8029CD0C { f_8029cc8c(n); }
                        else                         if v_pc >= 0x8029CD18 && v_pc <= 0x8029CDAC { f_8029cd18(n); }
                        else                         if v_pc >= 0x8029CDB4 && v_pc <= 0x8029CE30 { f_8029cdb4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029CE3C && v_pc <= 0x8029CEA0 { f_8029ce3c(n); }
                        else                         if v_pc >= 0x8029CEA8 && v_pc <= 0x8029CF3C { f_8029cea8(n); }
                        else                         if v_pc >= 0x8029CF40 && v_pc <= 0x8029CF90 { f_8029cf40(n); }
                        else                         if v_pc >= 0x8029CFA4 && v_pc <= 0x8029D040 { f_8029cfa4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8029D764 {
                if v_pc < 0x8029D3E0 {
                    if v_pc < 0x8029D1B0 {
                        if v_pc >= 0x8029D050 && v_pc <= 0x8029D0B0 { f_8029d050(n); }
                        else                         if v_pc >= 0x8029D0BC && v_pc <= 0x8029D120 { f_8029d0bc(n); }
                        else                         if v_pc >= 0x8029D140 && v_pc <= 0x8029D1A8 { f_8029d140(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029D1B0 && v_pc <= 0x8029D228 { f_8029d1b0(n); }
                        else                         if v_pc >= 0x8029D234 && v_pc <= 0x8029D2A8 { f_8029d234(n); }
                        else                         if v_pc >= 0x8029D2B4 && v_pc <= 0x8029D348 { f_8029d2b4(n); }
                        else                         if v_pc >= 0x8029D360 && v_pc <= 0x8029D3C8 { f_8029d360(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029D56C {
                        if v_pc >= 0x8029D3E0 && v_pc <= 0x8029D460 { f_8029d3e0(n); }
                        else                         if v_pc >= 0x8029D47C && v_pc <= 0x8029D4C0 { f_8029d47c(n); }
                        else                         if v_pc >= 0x8029D4C8 && v_pc <= 0x8029D554 { f_8029d4c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029D56C && v_pc <= 0x8029D56C { f_8029d56c(n); }
                        else                         if v_pc >= 0x8029D5EC && v_pc <= 0x8029D5EC { f_8029d5ec(n); }
                        else                         if v_pc >= 0x8029D66C && v_pc <= 0x8029D6C0 { f_8029d66c(n); }
                        else                         if v_pc >= 0x8029D70C && v_pc <= 0x8029D75C { f_8029d70c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029DB3C {
                    if v_pc < 0x8029D90C {
                        if v_pc >= 0x8029D764 && v_pc <= 0x8029D7E4 { f_8029d764(n); }
                        else                         if v_pc >= 0x8029D7EC && v_pc <= 0x8029D880 { f_8029d7ec(n); }
                        else                         if v_pc >= 0x8029D884 && v_pc <= 0x8029D904 { f_8029d884(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029D90C && v_pc <= 0x8029D90C { f_8029d90c(n); }
                        else                         if v_pc >= 0x8029D98C && v_pc <= 0x8029D98C { f_8029d98c(n); }
                        else                         if v_pc >= 0x8029DA0C && v_pc <= 0x8029DA0C { f_8029da0c(n); }
                        else                         if v_pc >= 0x8029DA90 && v_pc <= 0x8029DB34 { f_8029da90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029DDA8 {
                        if v_pc >= 0x8029DB3C && v_pc <= 0x8029DBD0 { f_8029db3c(n); }
                        else                         if v_pc >= 0x8029DBD4 && v_pc <= 0x8029DC64 { f_8029dbd4(n); }
                        else                         if v_pc >= 0x8029DC68 && v_pc <= 0x8029DCFC { f_8029dc68(n); }
                        else                         if v_pc >= 0x8029DD0C && v_pc <= 0x8029DD9C { f_8029dd0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029DDA8 && v_pc <= 0x8029DE38 { f_8029dda8(n); }
                        else                         if v_pc >= 0x8029DE50 && v_pc <= 0x8029DED4 { f_8029de50(n); }
                        else                         if v_pc >= 0x8029DEE4 && v_pc <= 0x8029DF54 { f_8029dee4(n); }
                        else                         if v_pc >= 0x8029DF78 && v_pc <= 0x8029DFE8 { f_8029df78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8029C000 || nxt > 0x8029DFE8 { return; }
    }
}

pub fn f_8029c000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C000 => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[4] as u32);
                n.fpu_mtc1(4, n.r[5] as u32);
                n.r[12] = ((n.r[7] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                let b_taken = 0u64 == 0u64;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x8029C050;
                } else {
                    cur_pc = 0x8029C01C;
                }
            }
            0x8029C01C => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[2] as u32);
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[12] = ((n.r[7] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                let b_taken = 0u64 == 0u64;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x8029C050;
                } else {
                    cur_pc = 0x8029C038;
                }
            }
            0x8029C038 => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[2] as u32);
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[12] = ((n.r[5] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                cur_pc = 0x8029C050;
            }
            0x8029C050 => {
                cyc += 12;
                n.fpu_mtc1(26, n.r[12] as u32);
                n.fpu_mtc1(28, n.r[13] as u32);
                n.fpu_s(1, 14, 10, 2);
                n.fpu_w(32, 26, 26);
                n.fpu_w(32, 28, 28);
                n.fpu_s(2, 14, 14, 26);
                n.fpu_s(1, 16, 12, 4);
                n.fpu_s(2, 16, 16, 28);
                n.fpu_s(1, 14, 14, 16);
                n.fpu_s(50, 0, 14, 0);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BFE4; return;
                } else {
                    cur_pc = 0x8029C080;
                }
            }
            0x8029C080 => {
                cyc += 7;
                n.fpu_s(1, 22, 18, 2);
                n.fpu_s(1, 24, 20, 4);
                n.fpu_s(2, 22, 22, 26);
                n.fpu_s(63, 0, 14, 0);
                n.fpu_s(2, 24, 24, 28);
                let b_taken = !n.fpu_cond();
                n.fpu_s(1, 22, 22, 24);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C0B0; return;
                } else {
                    cur_pc = 0x8029C09C;
                }
            }
            0x8029C09C => {
                cyc += 3;
                n.fpu_s(60, 0, 22, 0);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BFE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C0A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c0a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C0A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029C0BC;
                } else {
                    cur_pc = 0x8029C0B0;
                }
            }
            0x8029C0B0 => {
                cyc += 3;
                n.fpu_s(63, 0, 22, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BFE4; return;
                } else {
                    cur_pc = 0x8029C0BC;
                }
            }
            0x8029C0BC => {
                cyc += 2;
                n.r[15] = 0x0u64;
                cur_pc = 0x8029C0C0;
            }
            0x8029C0C0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C0DC => {
                cyc += 3;
                n.r[6] = n.r8((n.r[16] as u32).wrapping_add(0x4E)) as i8 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C138; return;
                } else {
                    cur_pc = 0x8029C0E8;
                }
            }
            0x8029C0E8 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029C114;
                } else {
                    cur_pc = 0x8029C0F0;
                }
            }
            0x8029C0F0 => {
                cyc += 9;
                n.r[8] = n.r[4];
                n.r[9] = n.r[5];
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C158; return;
                } else {
                    cur_pc = 0x8029C114;
                }
            }
            0x8029C114 => {
                cyc += 9;
                n.r[8] = n.r[3];
                n.r[9] = n.r[5];
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C158; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C138; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c138(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C138 => {
                cyc += 9;
                n.r[8] = n.r[3];
                n.r[9] = n.r[4];
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                cur_pc = 0x8029C158;
            }
            0x8029C158 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C160 => {
                cyc += 29;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[17]);
                n.r[2] = n.r64(n.r[16] as u32);
                n.r[3] = n.r64((n.r[16] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[16] as u32).wrapping_add(0x10));
                n.dmult(n.r[2] as i64, n.r[11] as i64);
                n.r[19] = n.r64((n.r[16] as u32).wrapping_add(0x18));
                n.fpu_lwc1(2, (n.r[16] as u32).wrapping_add(0x20));
                n.r[17] = n.lo;
                n.dmult(n.r[3] as i64, n.r[12] as i64);
                n.r[18] = n.lo;
                n.r[17] = n.r[17].wrapping_add(n.r[18]);
                n.dmult(n.r[4] as i64, n.r[13] as i64);
                n.r[18] = n.lo;
                n.r[17] = n.r[17].wrapping_add(n.r[18]);
                n.r[18] = n.r[17].wrapping_add(n.r[19]);
                n.fpu_dmtc1(0, n.r[18]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(37, 0, 0, 0);
                n.r[18] = n.fpu_dmfc1(0);
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C1D8; return;
                } else {
                    cur_pc = 0x8029C1D4;
                }
            }
            0x8029C1D4 => {
                cyc += 2;
                n.r[18] = 0u64.wrapping_sub(n.r[18]);
                n.cycles = cyc; n.pc = 0x8029C1D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c1d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C1D8 => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029C26C;
                } else {
                    cur_pc = 0x8029C1E4;
                }
            }
            0x8029C1E4 => {
                cyc += 33;
                n.r[19] = 0u64.wrapping_sub(n.r[19]);
                n.r[19] = n.r[19].wrapping_sub(n.r[17]);
                n.fpu_dmtc1(0, n.r[19]);
                n.fpu_lwc1(2, (n.r[16] as u32).wrapping_add(0x24));
                n.fpu_dmtc1(4, n.r[3]);
                n.fpu_l(32, 0, 0);
                n.fpu_dmtc1(6, n.r[4]);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_l(32, 4, 4);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_dmtc1(2, n.r[2]);
                n.r[2] = 0x1u64;
                n.fpu_l(32, 2, 2);
                n.fpu_l(32, 6, 6);
                n.fpu_s(2, 2, 0, 2);
                n.fpu_s(2, 4, 0, 4);
                n.fpu_s(2, 6, 0, 6);
                n.fpu_s(37, 2, 2, 0);
                n.fpu_s(37, 4, 4, 0);
                n.r[3] = n.fpu_dmfc1(2);
                n.fpu_s(37, 6, 6, 0);
                n.r[4] = n.fpu_dmfc1(4);
                n.r[3] = n.r[3].wrapping_add(n.r[11]);
                n.w32((n.r[1] as u32).wrapping_add(0x73FC), n.r[3] as u32);
                n.r[5] = n.fpu_dmfc1(6);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = n.r[4].wrapping_add(n.r[12]);
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r[5].wrapping_add(n.r[13]);
                cur_pc = 0x8029C264;
            }
            0x8029C264 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7404), n.r[5] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C270; return;
                } else {
                    cur_pc = 0x8029C26C;
                }
            }
            0x8029C26C => {
                cyc += 2;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029C270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C270 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C284 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE724)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[17] as i32);
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8029C2B0;
                } else {
                    cur_pc = 0x8029C2AC;
                }
            }
            0x8029C2AC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C2AC); return;
            }
            0x8029C2B0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[17] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8029C2C8;
                } else {
                    cur_pc = 0x8029C2BC;
                }
            }
            0x8029C2BC => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029C2C8;
                } else {
                    cur_pc = 0x8029C2C4;
                }
            }
            0x8029C2C4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C2C4); return;
            }
            0x8029C2C8 => {
                cyc += 10;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE728)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                n.div(n.r[16] as i32, n.r[17] as i32);
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8029C2F4;
                } else {
                    cur_pc = 0x8029C2F0;
                }
            }
            0x8029C2F0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C2F0); return;
            }
            0x8029C2F4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[17] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C30C; return;
                } else {
                    cur_pc = 0x8029C300;
                }
            }
            0x8029C300 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C30C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C308; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c308(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C308 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C308); return;
            }
            0x8029C30C => {
                cyc += 18;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[16] = n.lo;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE72C)) as i32 as i64 as u64;
                n.r[16] = n.lo;
                n.r[17] = n.r16(n.r[17] as u32) as i16 as i64 as u64;
                n.mult(n.r[16] as i32, n.r[17] as i32);
                n.r[16] = n.lo;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x7418)) as i32 as i64 as u64;
                n.w16(n.r[16] as u32, n.r[15] as u16);
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[16] as u32).wrapping_add(0x2), n.r[15] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C354 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[16]);
                n.r[12] = n.r16(n.r[9] as u32) as u64;
                n.r[13] = 0x10000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[12] = n.lo;
                n.divu(n.r[12] as u32, n.r[13] as u32);
                n.r[12] = n.lo;
                n.r[12] = n.lo;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8029C3A8;
                } else {
                    cur_pc = 0x8029C3A4;
                }
            }
            0x8029C3A4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C3A4); return;
            }
            0x8029C3A8 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                let b_taken = n.r[16] != n.r[15];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C3A8; return; }
                    cur_pc = 0x8029C3A8;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C3B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c3b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C3B4 => {
                cyc += 7;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.w8((n.r[14] as u32).wrapping_add(0x10), n.r[8] as u8);
                n.w8((n.r[14] as u32).wrapping_add(0x11), 0u64 as u8);
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                cur_pc = 0x8029C3CC;
            }
            0x8029C3CC => {
                cyc += 3;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[16] != n.r[15];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C3CC; return; }
                    cur_pc = 0x8029C3CC;
                } else {
                    cur_pc = 0x8029C3D8;
                }
            }
            0x8029C3D8 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x8029C43C;
                } else {
                    cur_pc = 0x8029C3E0;
                }
            }
            0x8029C3E0 => {
                cyc += 18;
                n.w8((n.r[14] as u32).wrapping_add(0x12), n.r[8] as u8);
                n.w8((n.r[14] as u32).wrapping_add(0x13), 0u64 as u8);
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_sub(0x4), n.r[15] as u16);
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[11] as u32);
                n.r[15] = n.lo;
                n.divu(n.r[15] as u32, n.r[13] as u32);
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                n.w32((n.r[14] as u32).wrapping_sub(0x8), n.r[15] as u32);
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8029C42C;
                } else {
                    cur_pc = 0x8029C428;
                }
            }
            0x8029C428 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029C428); return;
            }
            0x8029C42C => {
                cyc += 4;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C3D8; return; }
                    cur_pc = 0x8029C3D8;
                } else {
                    cur_pc = 0x8029C43C;
                }
            }
            0x8029C43C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C454 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x8029C480;
            }
            0x8029C480 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C480; return; }
                    cur_pc = 0x8029C480;
                } else {
                    cur_pc = 0x8029C48C;
                }
            }
            0x8029C48C => {
                cyc += 7;
                n.r[12] = 0x1u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[2] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[4] as u32);
                let b_taken = n.r[9] == n.r[10];
                n.w8((n.r[11] as u32).wrapping_add(0x11), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C504; return;
                } else {
                    cur_pc = 0x8029C4A8;
                }
            }
            0x8029C4A8 => {
                cyc += 3;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                cur_pc = 0x8029C4B0;
            }
            0x8029C4B0 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C4B0; return; }
                    cur_pc = 0x8029C4B0;
                } else {
                    cur_pc = 0x8029C4BC;
                }
            }
            0x8029C4BC => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C504; return;
                } else {
                    cur_pc = 0x8029C4C4;
                }
            }
            0x8029C4C4 => {
                cyc += 6;
                n.r[2] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as u64;
                n.r[31] = 0xFFFFFFFF8029C4DCu64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c4dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C4DC => {
                cyc += 10;
                n.r[5] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[2] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.w8((n.r[11] as u32).wrapping_add(0x13), n.r[12] as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C4BC; return;
                } else {
                    cur_pc = 0x8029C504;
                }
            }
            0x8029C504 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C52C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.r[31] = 0xFFFFFFFF8029C564u64;
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[13]);
                n.cycles = cyc; n.pc = 0x8029C9D4; return;
            }
            0x8029C564 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C56Cu64;
                n.cycles = cyc; n.pc = 0x8029C828; return;
            }
            0x8029C56C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C574u64;
                n.cycles = cyc; n.pc = 0x8029C748; return;
            }
            0x8029C574 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C5A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C588; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C588 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029C5B4;
                } else {
                    cur_pc = 0x8029C5A0;
                }
            }
            0x8029C5A0 => {
                cyc += 6;
                n.r[6] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7425), n.r[6] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[6] as u8);
                cur_pc = 0x8029C5B4;
            }
            0x8029C5B4 => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c5ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C5EC => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[28]);
                n.r[31] = 0xFFFFFFFF8029C650u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C6E4; return;
            }
            0x8029C64C => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                cur_pc = 0x8029C650;
            }
            0x8029C650 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C680; return;
                } else {
                    cur_pc = 0x8029C658;
                }
            }
            0x8029C658 => {
                cyc += 5;
                n.r[4] = n.r[16];
                n.r[5] = n.r[17];
                n.r[6] = n.r[18];
                n.r[31] = 0xFFFFFFFF8029C66Cu64;
                n.r[7] = n.r[19];
                n.cycles = cyc; n.pc = 0x8028FAC0; return;
            }
            0x8029C66C => {
                cyc += 5;
                n.r[4] = n.r[16];
                n.r[5] = n.r[17];
                n.r[6] = n.r[18];
                n.r[31] = 0xFFFFFFFF8029C680u64;
                n.r[7] = n.r[19];
                n.cycles = cyc; n.pc = 0x802920DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c680(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C680 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C6E4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = 0x6u64;
                n.r[11] = 0x3BDu64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                n.r[20] = 0x0u64;
                cur_pc = 0x8029C704;
            }
            0x8029C704 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[15] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C738; return;
                } else {
                    cur_pc = 0x8029C710;
                }
            }
            0x8029C710 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[15] != n.r[12];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C704; return; }
                    cur_pc = 0x8029C704;
                } else {
                    cur_pc = 0x8029C71C;
                }
            }
            0x8029C71C => {
                cyc += 3;
                n.r[19] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[19] != n.r[11];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C704; return; }
                    cur_pc = 0x8029C704;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C728; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c728(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C728 => {
                cyc += 5;
                n.r[16] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[20] = 0x1u64;
                cur_pc = 0x8029C738;
            }
            0x8029C738 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C748 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x8029C780;
            }
            0x8029C780 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    n.r[10] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C780; return; }
                    cur_pc = 0x8029C780;
                } else {
                    cur_pc = 0x8029C78C;
                }
            }
            0x8029C78C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C7F4; return;
                } else {
                    cur_pc = 0x8029C79C;
                }
            }
            0x8029C79C => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3E10)) as u64;
                cur_pc = 0x8029C7BC;
            }
            0x8029C7BC => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C7F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C7C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c7c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C7C4 => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029C7DCu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x8029C7DC => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029C7BC; return;
                } else {
                    cur_pc = 0x8029C7E4;
                }
            }
            0x8029C7E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C7ECu64;
                n.cycles = cyc; n.pc = 0x8029C914; return;
            }
            0x8029C7EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C7BC; return;
                } else {
                    cur_pc = 0x8029C7F4;
                }
            }
            0x8029C7F4 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C828 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x8029C860;
            }
            0x8029C860 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    n.r[10] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C860; return; }
                    cur_pc = 0x8029C860;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C86C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c86c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C86C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029C8E0;
                } else {
                    cur_pc = 0x8029C87C;
                }
            }
            0x8029C87C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                n.r[13] = 0x19u64;
                cur_pc = 0x8029C898;
            }
            0x8029C898 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8029C8E0;
                } else {
                    cur_pc = 0x8029C8A0;
                }
            }
            0x8029C8A0 => {
                cyc += 5;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C898; return; }
                    cur_pc = 0x8029C898;
                } else {
                    cur_pc = 0x8029C8B4;
                }
            }
            0x8029C8B4 => {
                cyc += 5;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029C8C8u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x8029C8C8 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C898; return; }
                    cur_pc = 0x8029C898;
                } else {
                    cur_pc = 0x8029C8D0;
                }
            }
            0x8029C8D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C8D8u64;
                n.cycles = cyc; n.pc = 0x8029C914; return;
            }
            0x8029C8D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C898; return; }
                    cur_pc = 0x8029C898;
                } else {
                    cur_pc = 0x8029C8E0;
                }
            }
            0x8029C8E0 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C914 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                cur_pc = 0x8029C940;
            }
            0x8029C940 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[16] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C9B0; return;
                } else {
                    cur_pc = 0x8029C94C;
                }
            }
            0x8029C94C => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[16] != n.r[24];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C940; return; }
                    cur_pc = 0x8029C940;
                } else {
                    cur_pc = 0x8029C958;
                }
            }
            0x8029C958 => {
                cyc += 2;
                n.r[30] = 0x0u64;
                cur_pc = 0x8029C95C;
            }
            0x8029C95C => {
                cyc += 3;
                n.r[17] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[17] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C9B0; return;
                } else {
                    cur_pc = 0x8029C968;
                }
            }
            0x8029C968 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[17] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C9B0; return;
                } else {
                    cur_pc = 0x8029C974;
                }
            }
            0x8029C974 => {
                cyc += 7;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029C990u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x8029C990 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029C95C; return; }
                    cur_pc = 0x8029C95C;
                } else {
                    cur_pc = 0x8029C998;
                }
            }
            0x8029C998 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C9A0u64;
                n.cycles = cyc; n.pc = 0x802CE204; return;
            }
            0x8029C9A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029C9A8u64;
                n.cycles = cyc; n.pc = 0x802BCCD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029c9a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029C9A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C95C; return;
                } else {
                    cur_pc = 0x8029C9B0;
                }
            }
            0x8029C9B0 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029C9D4 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[13]);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x8029CA10;
            }
            0x8029CA10 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    n.r[10] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CA10; return; }
                    cur_pc = 0x8029CA10;
                } else {
                    cur_pc = 0x8029CA1C;
                }
            }
            0x8029CA1C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CACC; return;
                } else {
                    cur_pc = 0x8029CA2C;
                }
            }
            0x8029CA2C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CA48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ca48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CA48 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CACC; return;
                } else {
                    cur_pc = 0x8029CA54;
                }
            }
            0x8029CA54 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[12] == n.r[24];
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CA48; return; }
                    cur_pc = 0x8029CA48;
                } else {
                    cur_pc = 0x8029CA60;
                }
            }
            0x8029CA60 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029CA7C;
                } else {
                    cur_pc = 0x8029CA6C;
                }
            }
            0x8029CA6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CA74u64;
                n.cycles = cyc; n.pc = 0x802AB41C; return;
            }
            0x8029CA74 => {
                cyc += 2;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CA48; return; }
                    cur_pc = 0x8029CA48;
                } else {
                    cur_pc = 0x8029CA7C;
                }
            }
            0x8029CA7C => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x49E8)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    cur_pc = 0x8029CA98;
                } else {
                    cur_pc = 0x8029CA90;
                }
            }
            0x8029CA90 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CA48; return; }
                    cur_pc = 0x8029CA48;
                } else {
                    cur_pc = 0x8029CA98;
                }
            }
            0x8029CA98 => {
                cyc += 5;
                n.r[6] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029CAACu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CB04; return;
            }
            0x8029CAAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CAB4u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x8029CAB4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CA48; return; }
                    cur_pc = 0x8029CA48;
                } else {
                    n.cycles = cyc; n.pc = 0x8029CABC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cabc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CABC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CAC4u64;
                n.cycles = cyc; n.pc = 0x8029CD54; return;
            }
            0x8029CAC4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CA48; return;
                } else {
                    cur_pc = 0x8029CACC;
                }
            }
            0x8029CACC => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029CB04 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[12] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CF40; return;
                } else {
                    cur_pc = 0x8029CB18;
                }
            }
            0x8029CB18 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA0)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029CB40;
                } else {
                    cur_pc = 0x8029CB28;
                }
            }
            0x8029CB28 => {
                cyc += 5;
                n.divu(n.r[9] as u32, n.r[2] as u32);
                n.r[9] = n.lo;
                n.r[9] = n.lo;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8029CB40;
                } else {
                    cur_pc = 0x8029CB3C;
                }
            }
            0x8029CB3C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029CB3C); return;
            }
            0x8029CB40 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cb54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CB54 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[16]);
                n.r[31] = 0xFFFFFFFF8029CB84u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.cycles = cyc; n.pc = 0x802BCCD4; return;
            }
            0x8029CB84 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029CBA4;
                } else {
                    cur_pc = 0x8029CB90;
                }
            }
            0x8029CB90 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[16] as u32).wrapping_sub(0x2)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8029CBC8;
                } else {
                    cur_pc = 0x8029CB9C;
                }
            }
            0x8029CB9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029CBBC;
                } else {
                    cur_pc = 0x8029CBA4;
                }
            }
            0x8029CBA4 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8029CBC8;
                } else {
                    cur_pc = 0x8029CBAC;
                }
            }
            0x8029CBAC => {
                cyc += 4;
                n.r[15] = n.r8((n.r[16] as u32).wrapping_sub(0x2)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029CBC8;
                } else {
                    cur_pc = 0x8029CBBC;
                }
            }
            0x8029CBBC => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7426), n.r[15] as u8);
                cur_pc = 0x8029CBC8;
            }
            0x8029CBC8 => {
                cyc += 4;
                n.r[15] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[30] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CBE0; return;
                } else {
                    cur_pc = 0x8029CBD8;
                }
            }
            0x8029CBD8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CD0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029CBE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cbe0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CBE0 => {
                cyc += 11;
                n.fpu_mtc1(0, n.r[15] as u32);
                n.fpu_mtc1(2, n.r[16] as u32);
                n.r[1] = if (n.r[6] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 0);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(4, 0, 0, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CC8C; return;
                } else {
                    cur_pc = 0x8029CC0C;
                }
            }
            0x8029CC0C => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029CC50;
                } else {
                    cur_pc = 0x8029CC18;
                }
            }
            0x8029CC18 => {
                cyc += 12;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[6] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF8029CC48u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x8029CC48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CD0C; return;
                } else {
                    cur_pc = 0x8029CC50;
                }
            }
            0x8029CC50 => {
                cyc += 12;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[4] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF8029CC80u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x8029CC80 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CD0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029CC8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cc8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CC8C => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8029CCD4;
                } else {
                    cur_pc = 0x8029CC98;
                }
            }
            0x8029CC98 => {
                cyc += 12;
                n.r[2] = ((n.r[2] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[2] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF8029CCC8u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x8029CCC8 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029CD0C;
                } else {
                    cur_pc = 0x8029CCD4;
                }
            }
            0x8029CCD4 => {
                cyc += 12;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[8] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF8029CD04u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x8029CD04 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                cur_pc = 0x8029CD0C;
            }
            0x8029CD0C => {
                cyc += 3;
                n.r[4] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029CD18u64;
                n.r[5] = ((n.r[30] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B7CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cd18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CD18 => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742C), n.r[2] as u8);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029CD54 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[14]);
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[17]);
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                cur_pc = 0x8029CD94;
            }
            0x8029CD94 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[15] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CECC; return;
                } else {
                    cur_pc = 0x8029CDA0;
                }
            }
            0x8029CDA0 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[15] != n.r[24];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CD94; return; }
                    cur_pc = 0x8029CD94;
                } else {
                    cur_pc = 0x8029CDAC;
                }
            }
            0x8029CDAC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CDB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cdb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CDB4 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[16] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CECC; return;
                } else {
                    cur_pc = 0x8029CDC0;
                }
            }
            0x8029CDC0 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[16] != n.r[12];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CDB4; return; }
                    cur_pc = 0x8029CDB4;
                } else {
                    cur_pc = 0x8029CDCC;
                }
            }
            0x8029CDCC => {
                cyc += 2;
                n.r[30] = 0x0u64;
                cur_pc = 0x8029CDD0;
            }
            0x8029CDD0 => {
                cyc += 4;
                n.r[17] = n.r8((n.r[14] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[16] = n.r[15];
                let b_taken = n.r[17] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CECC; return;
                } else {
                    cur_pc = 0x8029CDE0;
                }
            }
            0x8029CDE0 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[14] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[17] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CECC; return;
                } else {
                    cur_pc = 0x8029CDEC;
                }
            }
            0x8029CDEC => {
                cyc += 7;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x8029CE04;
            }
            0x8029CE04 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[16] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[17] == n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CDD0; return; }
                    cur_pc = 0x8029CDD0;
                } else {
                    cur_pc = 0x8029CE10;
                }
            }
            0x8029CE10 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[16] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[17] != n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029CDD0; return; }
                    cur_pc = 0x8029CDD0;
                } else {
                    cur_pc = 0x8029CE1C;
                }
            }
            0x8029CE1C => {
                cyc += 5;
                n.r[6] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029CE30u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CF04; return;
            }
            0x8029CE30 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029CE3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ce3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CE3C => {
                cyc += 3;
                n.r[1] = 0x30Eu64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE04; return;
                } else {
                    cur_pc = 0x8029CE48;
                }
            }
            0x8029CE48 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0x3BDu64;
                if b_taken {
                    cur_pc = 0x8029CE5C;
                } else {
                    cur_pc = 0x8029CE54;
                }
            }
            0x8029CE54 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE04; return;
                } else {
                    cur_pc = 0x8029CE5C;
                }
            }
            0x8029CE5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CE64u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x8029CE64 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE04; return;
                } else {
                    cur_pc = 0x8029CE6C;
                }
            }
            0x8029CE6C => {
                cyc += 3;
                n.r[1] = 0x7u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029CE98;
                } else {
                    cur_pc = 0x8029CE78;
                }
            }
            0x8029CE78 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x7430)) as u64;
                n.r[1] = if (n.r[10] as i64) < (201i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8029CE98;
                } else {
                    cur_pc = 0x8029CE8C;
                }
            }
            0x8029CE8C => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7430), n.r[10] as u8);
                cur_pc = 0x8029CE98;
            }
            0x8029CE98 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CEB4; return;
                } else {
                    cur_pc = 0x8029CEA0;
                }
            }
            0x8029CEA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CEA8u64;
                n.r[10] = n.r[6];
                n.cycles = cyc; n.pc = 0x802AB41C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cea8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CEA8 => {
                cyc += 2;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE04; return;
                } else {
                    cur_pc = 0x8029CEB0;
                }
            }
            0x8029CEB0 => {
                cyc += 2;
                n.r[6] = n.r[10];
                cur_pc = 0x8029CEB4;
            }
            0x8029CEB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CEBCu64;
                n.cycles = cyc; n.pc = 0x8029CB54; return;
            }
            0x8029CEBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029CEC4u64;
                n.cycles = cyc; n.pc = 0x8029CF54; return;
            }
            0x8029CEC4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CE04; return;
                } else {
                    cur_pc = 0x8029CECC;
                }
            }
            0x8029CECC => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029CF04 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[17] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CF40; return;
                } else {
                    cur_pc = 0x8029CF18;
                }
            }
            0x8029CF18 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA0)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CF40; return;
                } else {
                    cur_pc = 0x8029CF28;
                }
            }
            0x8029CF28 => {
                cyc += 5;
                n.divu(n.r[9] as u32, n.r[2] as u32);
                n.r[9] = n.lo;
                n.r[9] = n.lo;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029CF40; return;
                } else {
                    cur_pc = 0x8029CF3C;
                }
            }
            0x8029CF3C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029CF3C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cf40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CF40 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029CF54 => {
                cyc += 3;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x135)) as u64;
                cur_pc = 0x8029CF5C;
            }
            0x8029CF5C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[12]);
                let b_taken = n.r[6] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[24]);
                if b_taken {
                    cur_pc = 0x8029CF84;
                } else {
                    cur_pc = 0x8029CF70;
                }
            }
            0x8029CF70 => {
                cyc += 3;
                n.r[12] = n.r[17];
                n.r[31] = 0xFFFFFFFF8029CF7Cu64;
                n.r[24] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802AB41C; return;
            }
            0x8029CF7C => {
                cyc += 2;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x8029CF90;
                } else {
                    cur_pc = 0x8029CF84;
                }
            }
            0x8029CF84 => {
                cyc += 4;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x49ED)) as i32 as i64 as u64;
                n.w8(n.r[6] as u32, n.r[17] as u8);
                cur_pc = 0x8029CF90;
            }
            0x8029CF90 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029cfa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029CFA4 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[6] as i64, n.r[6] as i64);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[7]);
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[8]);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[5] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[10] = 0x0u64;
                n.fpu_w(32, 2, 2);
                n.r[6] = n.lo;
                n.dmult(n.r[7] as i64, n.r[7] as i64);
                n.r[7] = n.lo;
                n.r[6] = n.r[6].wrapping_add(n.r[7]);
                n.dmult(n.r[8] as i64, n.r[8] as i64);
                n.r[8] = n.lo;
                n.r[6] = n.r[6].wrapping_add(n.r[8]);
                n.fpu_dmtc1(0, n.r[6]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(4, 0, 0, 0);
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8029D024;
                } else {
                    cur_pc = 0x8029D020;
                }
            }
            0x8029D020 => {
                cyc += 2;
                n.r[10] = 0x1u64;
                cur_pc = 0x8029D024;
            }
            0x8029D024 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D040 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF8029D050u64;
                n.cycles = cyc; n.pc = 0x8029D24C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d050(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D050 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029D058u64;
                n.cycles = cyc; n.pc = 0x8029D120; return;
            }
            0x8029D058 => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF803C0000u64;
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFD304)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC1D0)) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029D06C;
            }
            0x8029D06C => {
                cyc += 2;
                let b_taken = n.r[20] == n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D110; return;
                } else {
                    cur_pc = 0x8029D074;
                }
            }
            0x8029D074 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[20] as u32).wrapping_add(0xC4)) as u64;
                let b_taken = n.r[12] != n.r[10];
                if b_taken {
                    n.r[20] = ((n.r[20] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D06C; return; }
                    cur_pc = 0x8029D06C;
                } else {
                    cur_pc = 0x8029D080;
                }
            }
            0x8029D080 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[20] as u32).wrapping_add(0xC5)) as u64;
                n.r[13] = n.r8((n.r[20] as u32).wrapping_add(0xC6)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8029D0A0;
                } else {
                    cur_pc = 0x8029D090;
                }
            }
            0x8029D090 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029D098u64;
                n.cycles = cyc; n.pc = 0x8029DA90; return;
            }
            0x8029D098 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029D0A8;
                } else {
                    cur_pc = 0x8029D0A0;
                }
            }
            0x8029D0A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029D0A8u64;
                n.cycles = cyc; n.pc = 0x8029DB7C; return;
            }
            0x8029D0A8 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.r[20] = ((n.r[20] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D06C; return; }
                    cur_pc = 0x8029D06C;
                } else {
                    cur_pc = 0x8029D0B0;
                }
            }
            0x8029D0B0 => {
                cyc += 4;
                n.r[12] = ((n.r[20] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[20] as u32).wrapping_add(0xC7)) as u64;
                n.r[15] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029D0BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d0bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D0BC => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8029D0DC;
                } else {
                    cur_pc = 0x8029D0C4;
                }
            }
            0x8029D0C4 => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[12] as u32) as u64;
                n.r[31] = 0xFFFFFFFF8029D0D4u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D1D4; return;
            }
            0x8029D0D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D0BC; return; }
                    cur_pc = 0x8029D0BC;
                } else {
                    cur_pc = 0x8029D0DC;
                }
            }
            0x8029D0DC => {
                cyc += 4;
                n.r[12] = ((n.r[20] as u32).wrapping_add(0xD1)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[20] as u32).wrapping_add(0xD0)) as u64;
                n.r[15] = n.r8((n.r[20] as u32).wrapping_add(0xC4)) as u64;
                cur_pc = 0x8029D0E8;
            }
            0x8029D0E8 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8029D108;
                } else {
                    cur_pc = 0x8029D0F0;
                }
            }
            0x8029D0F0 => {
                cyc += 4;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[12] as u32) as u64;
                n.r[31] = 0xFFFFFFFF8029D100u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D1D4; return;
            }
            0x8029D100 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D0E8; return; }
                    cur_pc = 0x8029D0E8;
                } else {
                    cur_pc = 0x8029D108;
                }
            }
            0x8029D108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D06C; return;
                } else {
                    cur_pc = 0x8029D110;
                }
            }
            0x8029D110 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D120 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[18] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029D140; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D140 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1C4; return;
                } else {
                    cur_pc = 0x8029D148;
                }
            }
            0x8029D148 => {
                cyc += 3;
                n.r[20] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[20] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1B8; return;
                } else {
                    cur_pc = 0x8029D154;
                }
            }
            0x8029D154 => {
                cyc += 2;
                let b_taken = n.r[20] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1BC; return;
                } else {
                    cur_pc = 0x8029D15C;
                }
            }
            0x8029D15C => {
                cyc += 7;
                n.r[21] = 0xFFFFFFFF803C0000u64;
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFD304)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x50)) as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC1D0)) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029D174;
            }
            0x8029D174 => {
                cyc += 2;
                let b_taken = n.r[20] == n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1BC; return;
                } else {
                    cur_pc = 0x8029D17C;
                }
            }
            0x8029D17C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[20] as u32).wrapping_add(0xC4)) as u64;
                let b_taken = n.r[12] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1B0; return;
                } else {
                    cur_pc = 0x8029D188;
                }
            }
            0x8029D188 => {
                cyc += 3;
                n.r[12] = ((n.r[20] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[20] as u32).wrapping_add(0xC7)) as u64;
                cur_pc = 0x8029D190;
            }
            0x8029D190 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1B0; return;
                } else {
                    cur_pc = 0x8029D198;
                }
            }
            0x8029D198 => {
                cyc += 4;
                n.r[14] = n.r8(n.r[12] as u32) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D1B8; return;
                } else {
                    cur_pc = 0x8029D1A8;
                }
            }
            0x8029D1A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D190; return; }
                    cur_pc = 0x8029D190;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D1B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d1b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D1B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D174; return;
                } else {
                    cur_pc = 0x8029D1B8;
                }
            }
            0x8029D1B8 => {
                cyc += 2;
                n.w8((n.r[16] as u32).wrapping_add(0x51), n.r[18] as u8);
                cur_pc = 0x8029D1BC;
            }
            0x8029D1BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D140; return;
                } else {
                    cur_pc = 0x8029D1C4;
                }
            }
            0x8029D1C4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D1D4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                cur_pc = 0x8029D1E4;
            }
            0x8029D1E4 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[17] != n.r[15];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D1E4; return; }
                    cur_pc = 0x8029D1E4;
                } else {
                    cur_pc = 0x8029D1F0;
                }
            }
            0x8029D1F0 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[16] as u32).wrapping_add(0x50)) as u64;
                let b_taken = n.r[17] != n.r[14];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D1E4; return; }
                    cur_pc = 0x8029D1E4;
                } else {
                    cur_pc = 0x8029D1FC;
                }
            }
            0x8029D1FC => {
                cyc += 5;
                n.w8((n.r[16] as u32).wrapping_add(0x51), 0u64 as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D210 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                cur_pc = 0x8029D228;
            }
            0x8029D228 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[16] as u32).wrapping_add(0x50)) as u64;
                let b_taken = n.r[17] != n.r[12];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D228; return; }
                    cur_pc = 0x8029D228;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D234; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d234(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D234 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[13] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D24C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[11]);
                n.r[13] = n.r16(n.r[14] as u32) as u64;
                n.r[12] = 0x1u64;
                cur_pc = 0x8029D278;
            }
            0x8029D278 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D50C; return;
                } else {
                    cur_pc = 0x8029D280;
                }
            }
            0x8029D280 => {
                cyc += 6;
                n.r[18] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029D294;
            }
            0x8029D294 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.r[17] = ((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029D2B4; return;
                } else {
                    cur_pc = 0x8029D29C;
                }
            }
            0x8029D29C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[2] != n.r[10];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D294; return; }
                    cur_pc = 0x8029D294;
                } else {
                    cur_pc = 0x8029D2A8;
                }
            }
            0x8029D2A8 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x50)) as u64;
                let b_taken = n.r[12] != n.r[2];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029D294; return; }
                    cur_pc = 0x8029D294;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D2B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d2b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D2B4 => {
                cyc += 17;
                n.r[21] = 0x14u64;
                n.r[2] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.multu(n.r[2] as u32, n.r[21] as u32);
                n.w32(n.r[18] as u32, n.r[17] as u32);
                n.w8((n.r[16] as u32).wrapping_add(0x4F), n.r[10] as u8);
                n.w8((n.r[16] as u32).wrapping_add(0x50), n.r[12] as u8);
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.r[6] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[19] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = n.lo;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029D2F8u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x8029D2F8 => {
                cyc += 10;
                n.r[2] = ((n.r[2] as i32) >> 2) as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 2) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[2] = n.r16((n.r[19] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029D320u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x8029D320 => {
                cyc += 10;
                n.r[2] = ((n.r[2] as i32) >> 2) as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 2) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[2] = n.r16((n.r[19] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029D348u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x8029D348 => {
                cyc += 7;
                n.r[2] = ((n.r[2] as i32) >> 2) as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 2) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x8029D360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D360 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[20]);
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[18] = n.r[4];
                n.r[24] = ((n.r[7] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[6] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[20] as i64, n.r[24] as i64);
                n.r[11] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[17] = n.r[3];
                n.r[23] = ((n.r[6] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[21] = ((n.r[7] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r[2];
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[22] = ((n.r[5] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[5] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.dmult(n.r[21] as i64, n.r[23] as i64);
                n.r[12] = n.lo;
                cur_pc = 0x8029D3C8;
            }
            0x8029D3C8 => {
                cyc += 7;
                n.r[25] = n.r[25].wrapping_sub(n.r[12]);
                n.fpu_dmtc1(0, n.r[25]);
                n.dmult(n.r[21] as i64, n.r[22] as i64);
                n.w64(n.r[16] as u32, n.r[25]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(2, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x8029D3E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d3e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D3E0 => {
                cyc += 27;
                n.r[12] = n.lo;
                n.dmult(n.r[19] as i64, n.r[24] as i64);
                n.r[13] = n.lo;
                n.r[12] = n.r[12].wrapping_sub(n.r[13]);
                n.fpu_dmtc1(2, n.r[12]);
                n.dmult(n.r[19] as i64, n.r[23] as i64);
                n.w64((n.r[16] as u32).wrapping_add(0x8), n.r[12]);
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[13] = n.lo;
                n.dmult(n.r[20] as i64, n.r[22] as i64);
                n.r[30] = n.lo;
                n.r[13] = n.r[13].wrapping_sub(n.r[30]);
                n.fpu_dmtc1(2, n.r[13]);
                n.dmult(n.r[25] as i64, n.r[8] as i64);
                n.w64((n.r[16] as u32).wrapping_add(0x10), n.r[13]);
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[30] = n.lo;
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x24));
                cur_pc = 0x8029D448;
            }
            0x8029D448 => {
                cyc += 7;
                n.fpu_s(4, 0, 0, 0);
                n.dmult(n.r[12] as i64, n.r[9] as i64);
                n.r[2] = n.lo;
                n.r[30] = n.r[30].wrapping_add(n.r[2]);
                n.dmult(n.r[13] as i64, n.r[11] as i64);
                cur_pc = 0x8029D460;
            }
            0x8029D460 => {
                cyc += 7;
                n.r[2] = n.lo;
                n.r[30] = n.r[30].wrapping_add(n.r[2]);
                n.r[30] = 0u64.wrapping_sub(n.r[30]);
                n.w64((n.r[16] as u32).wrapping_add(0x18), n.r[30]);
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x20));
                let b_taken = (n.r[25] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D480; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D47C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d47c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D47C => {
                cyc += 2;
                n.r[25] = 0u64.wrapping_sub(n.r[25]);
                cur_pc = 0x8029D480;
            }
            0x8029D480 => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029D48C;
                } else {
                    cur_pc = 0x8029D488;
                }
            }
            0x8029D488 => {
                cyc += 2;
                n.r[12] = 0u64.wrapping_sub(n.r[12]);
                cur_pc = 0x8029D48C;
            }
            0x8029D48C => {
                cyc += 2;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029D498;
                } else {
                    cur_pc = 0x8029D494;
                }
            }
            0x8029D494 => {
                cyc += 2;
                n.r[13] = 0u64.wrapping_sub(n.r[13]);
                cur_pc = 0x8029D498;
            }
            0x8029D498 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8029D4B4;
                } else {
                    cur_pc = 0x8029D4A4;
                }
            }
            0x8029D4A4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029D4B4;
                } else {
                    cur_pc = 0x8029D4AC;
                }
            }
            0x8029D4AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x4E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D4DC; return;
                } else {
                    cur_pc = 0x8029D4B4;
                }
            }
            0x8029D4B4 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D4D4; return;
                } else {
                    cur_pc = 0x8029D4C0;
                }
            }
            0x8029D4C0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D4D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D4C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d4c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D4C8 => {
                cyc += 3;
                n.r[21] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x4E), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x8029D4DC;
                } else {
                    cur_pc = 0x8029D4D4;
                }
            }
            0x8029D4D4 => {
                cyc += 3;
                n.r[21] = 0x2u64;
                n.w8((n.r[16] as u32).wrapping_add(0x4E), n.r[21] as u8);
                cur_pc = 0x8029D4DC;
            }
            0x8029D4DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029D4E4u64;
                n.cycles = cyc; n.pc = 0x8029D56C; return;
            }
            0x8029D4E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029D4ECu64;
                n.cycles = cyc; n.pc = 0x8029D534; return;
            }
            0x8029D4EC => {
                cyc += 8;
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D278; return;
                } else {
                    cur_pc = 0x8029D50C;
                }
            }
            0x8029D50C => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029D534 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0x7u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[10] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                if b_taken {
                    cur_pc = 0x8029D550;
                } else {
                    cur_pc = 0x8029D548;
                }
            }
            0x8029D548 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8029D554;
                } else {
                    cur_pc = 0x8029D550;
                }
            }
            0x8029D550 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x8029D554;
            }
            0x8029D554 => {
                cyc += 6;
                n.w8((n.r[16] as u32).wrapping_add(0x55), n.r[2] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d56c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D56C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x8029D5EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d5ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D5EC => {
                cyc += 33;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32) >> 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) >> 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) >> 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) >> 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[12] as i64, n.r[17] as i64);
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) >> 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) >> 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32) >> 3) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) >> 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) >> 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[18] = n.lo;
                n.dmult(n.r[13] as i64, n.r[15] as i64);
                n.r[19] = n.lo;
                n.r[18] = n.r[18].wrapping_sub(n.r[19]);
                n.cycles = cyc; n.pc = 0x8029D66C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d66c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D66C => {
                cyc += 17;
                n.dmult(n.r[13] as i64, n.r[14] as i64);
                n.r[19] = n.lo;
                n.dmult(n.r[11] as i64, n.r[17] as i64);
                n.r[20] = n.lo;
                n.r[19] = n.r[19].wrapping_sub(n.r[20]);
                n.dmult(n.r[11] as i64, n.r[15] as i64);
                n.r[20] = n.lo;
                n.dmult(n.r[12] as i64, n.r[14] as i64);
                n.r[21] = n.lo;
                n.r[20] = n.r[20].wrapping_sub(n.r[21]);
                let b_taken = (n.r[18] as i64) >= 0;
                n.r[21] = n.r[18].wrapping_add(0u64);
                if b_taken {
                    cur_pc = 0x8029D6B4;
                } else {
                    cur_pc = 0x8029D6B0;
                }
            }
            0x8029D6B0 => {
                cyc += 2;
                n.r[21] = 0u64.wrapping_sub(n.r[18]);
                cur_pc = 0x8029D6B4;
            }
            0x8029D6B4 => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) >= 0;
                n.r[22] = n.r[20].wrapping_add(0u64);
                if b_taken {
                    cur_pc = 0x8029D6C0;
                } else {
                    cur_pc = 0x8029D6BC;
                }
            }
            0x8029D6BC => {
                cyc += 2;
                n.r[22] = 0u64.wrapping_sub(n.r[20]);
                cur_pc = 0x8029D6C0;
            }
            0x8029D6C0 => {
                cyc += 19;
                n.dmult(n.r[21] as i64, n.r[21] as i64);
                n.r[21] = n.r[21] << 16;
                n.r[23] = n.lo;
                n.dmult(n.r[22] as i64, n.r[22] as i64);
                n.r[22] = n.lo;
                n.r[22] = n.r[22].wrapping_add(n.r[23]);
                n.fpu_dmtc1(0, n.r[22]);
                n.fpu_l(33, 0, 0);
                n.fpu_d(4, 0, 0, 0);
                n.fpu_d(37, 0, 0, 0);
                n.r[22] = n.fpu_dmfc1(0);
                n.ddiv(n.r[21] as i64, n.r[22] as i64);
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D710; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D70C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d70c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D70C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029D70C); return;
            }
            0x8029D710 => {
                cyc += 3;
                n.r[1] = 0u64.wrapping_add(0xFFFFFFFFFFFFFFFFu64);
                let b_taken = n.r[22] != n.r[1];
                n.r[1] = 0u64.wrapping_add(0x1u64);
                if b_taken {
                    cur_pc = 0x8029D72C;
                } else {
                    cur_pc = 0x8029D71C;
                }
            }
            0x8029D71C => {
                cyc += 3;
                n.r[1] = n.r[1] << 63;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029D72C;
                } else {
                    cur_pc = 0x8029D728;
                }
            }
            0x8029D728 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029D728); return;
            }
            0x8029D72C => {
                cyc += 3;
                n.r[3] = n.lo;
                n.r[31] = 0xFFFFFFFF8029D738u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x8029D738 => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) >= 0;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029D75C;
                } else {
                    cur_pc = 0x8029D740;
                }
            }
            0x8029D740 => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) < 0;
                if b_taken {
                    cur_pc = 0x8029D754;
                } else {
                    cur_pc = 0x8029D748;
                }
            }
            0x8029D748 => {
                cyc += 3;
                n.r[3] = 0xFFFu64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[3] as u32).wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D76C; return;
                } else {
                    cur_pc = 0x8029D754;
                }
            }
            0x8029D754 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D76C; return;
                } else {
                    cur_pc = 0x8029D75C;
                }
            }
            0x8029D75C => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D76C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029D764; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d764(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D764 => {
                cyc += 3;
                n.r[3] = 0x800u64;
                n.r[30] = ((n.r[3] as u32).wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029D76C;
            }
            0x8029D76C => {
                cyc += 31;
                n.dmult(n.r[18] as i64, n.r[18] as i64);
                n.fpu_dmtc1(2, n.r[18]);
                n.fpu_dmtc1(4, n.r[19]);
                n.fpu_dmtc1(6, n.r[20]);
                n.fpu_l(33, 2, 2);
                n.r[1] = 0x40590000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_l(33, 4, 4);
                n.fpu_mtc1(8, 0u32);
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_l(33, 6, 6);
                n.r[3] = ((n.r[3] as u32) >> 3) as i32 as i64 as u64;
                n.r[21] = n.lo;
                n.dmult(n.r[19] as i64, n.r[19] as i64);
                n.r[22] = n.lo;
                n.r[21] = n.r[21].wrapping_add(n.r[22]);
                n.dmult(n.r[20] as i64, n.r[20] as i64);
                n.r[22] = n.lo;
                n.r[21] = n.r[21].wrapping_add(n.r[22]);
                n.fpu_dmtc1(0, n.r[21]);
                n.fpu_l(33, 0, 0);
                n.fpu_d(4, 0, 0, 0);
                n.fpu_d(3, 2, 2, 0);
                n.fpu_d(3, 4, 4, 0);
                n.fpu_d(2, 2, 2, 8);
                n.fpu_d(37, 2, 2, 0);
                cur_pc = 0x8029D7E4;
            }
            0x8029D7E4 => {
                cyc += 3;
                n.r[18] = n.fpu_dmfc1(2);
                n.cycles = cyc; n.pc = 0x8029D7EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d7ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D7EC => {
                cyc += 12;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.fpu_d(3, 6, 6, 0);
                n.fpu_d(2, 4, 4, 8);
                n.fpu_d(37, 4, 4, 0);
                n.r[19] = n.fpu_dmfc1(4);
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 6, 6, 8);
                n.fpu_d(37, 6, 6, 0);
                n.r[20] = n.fpu_dmfc1(6);
                n.r[31] = 0xFFFFFFFF8029D81Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D90C; return;
            }
            0x8029D81C => {
                cyc += 15;
                n.dmult(n.r[2] as i64, n.r[5] as i64);
                n.w8((n.r[16] as u32).wrapping_add(0x56), 0u64 as u8);
                n.r[2] = n.lo;
                n.dmult(n.r[3] as i64, n.r[6] as i64);
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.dmult(n.r[4] as i64, n.r[7] as i64);
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.r[2] = n.r[2].wrapping_add(n.r[8]);
                let b_taken = (n.r[2] as i64) > 0;
                if b_taken {
                    cur_pc = 0x8029D868;
                } else {
                    cur_pc = 0x8029D858;
                }
            }
            0x8029D858 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D884; return;
                } else {
                    cur_pc = 0x8029D860;
                }
            }
            0x8029D860 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029D870;
                } else {
                    cur_pc = 0x8029D868;
                }
            }
            0x8029D868 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D884; return;
                } else {
                    cur_pc = 0x8029D870;
                }
            }
            0x8029D870 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[30] as i64) >= 0;
                n.w8((n.r[16] as u32).wrapping_add(0x56), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029D884; return;
                } else {
                    cur_pc = 0x8029D880;
                }
            }
            0x8029D880 => {
                cyc += 2;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D884; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D884 => {
                cyc += 32;
                n.w16((n.r[16] as u32).wrapping_add(0x4C), n.r[30] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                cur_pc = 0x8029D900;
            }
            0x8029D900 => {
                cyc += 2;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x8029D904;
            }
            0x8029D904 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d90c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D90C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[25]);
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.r[18] = ((n.r[18] as i32) >> 3) as i64 as u64;
                n.r[20] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[20] as i64, n.r[24] as i64);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D98C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029d98c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029D98C => {
                cyc += 33;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as i32) >> 3) as i64 as u64;
                n.r[17] = ((n.r[17] as i32) >> 3) as i64 as u64;
                n.r[21] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[10] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as i32) >> 3) as i64 as u64;
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as i32) >> 3) as i64 as u64;
                n.r[22] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.r[19] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[5] = n.lo;
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.dmult(n.r[21] as i64, n.r[23] as i64);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[2] = n.lo;
                n.r[5] = n.r[5].wrapping_sub(n.r[2]);
                n.dmult(n.r[21] as i64, n.r[22] as i64);
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[6] = n.lo;
                n.dmult(n.r[19] as i64, n.r[24] as i64);
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.cycles = cyc; n.pc = 0x8029DA0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029da0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DA0C => {
                cyc += 33;
                n.r[2] = n.lo;
                n.r[6] = n.r[6].wrapping_sub(n.r[2]);
                n.dmult(n.r[19] as i64, n.r[23] as i64);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[7] = n.lo;
                n.dmult(n.r[20] as i64, n.r[22] as i64);
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[2] = n.lo;
                n.r[7] = n.r[7].wrapping_sub(n.r[2]);
                n.dmult(n.r[5] as i64, n.r[12] as i64);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[2] = n.lo;
                n.dmult(n.r[6] as i64, n.r[13] as i64);
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.dmult(n.r[7] as i64, n.r[14] as i64);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.r[8] = 0u64.wrapping_sub(n.r[2]);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029da90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DA90 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[20]);
                n.r[12] = 0x1u64;
                n.r[10] = ((n.r[20] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                cur_pc = 0x8029DABC;
            }
            0x8029DABC => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DB54; return;
                } else {
                    cur_pc = 0x8029DAC4;
                }
            }
            0x8029DAC4 => {
                cyc += 9;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029DAE8u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x8029DAE8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DABC; return; }
                    cur_pc = 0x8029DABC;
                } else {
                    cur_pc = 0x8029DAF0;
                }
            }
            0x8029DAF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029DAF8u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x8029DAF8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DABC; return; }
                    cur_pc = 0x8029DABC;
                } else {
                    cur_pc = 0x8029DB00;
                }
            }
            0x8029DB00 => {
                cyc += 9;
                n.r[17] = 0x18u64;
                n.multu(n.r[13] as u32, n.r[17] as u32);
                n.r[13] = n.lo;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r16(n.r[10] as u32) as u64;
                n.r[19] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = if (n.r[19] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DB3C; return;
                } else {
                    cur_pc = 0x8029DB24;
                }
            }
            0x8029DB24 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[19] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DB50; return;
                } else {
                    cur_pc = 0x8029DB2C;
                }
            }
            0x8029DB2C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DB50; return;
                } else {
                    cur_pc = 0x8029DB34;
                }
            }
            0x8029DB34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DB54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029DB3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029db3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DB3C => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[19] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8029DB54;
                } else {
                    cur_pc = 0x8029DB48;
                }
            }
            0x8029DB48 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029DB54;
                } else {
                    cur_pc = 0x8029DB50;
                }
            }
            0x8029DB50 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                cur_pc = 0x8029DB54;
            }
            0x8029DB54 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DB7C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[12] = 0x1u64;
                n.r[14] = 0x18u64;
                n.r[10] = ((n.r[20] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                cur_pc = 0x8029DBA0;
            }
            0x8029DBA0 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DBD4; return;
                } else {
                    cur_pc = 0x8029DBA8;
                }
            }
            0x8029DBA8 => {
                cyc += 10;
                n.r[2] = n.r8(n.r[10] as u32) as u64;
                n.r[3] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.multu(n.r[2] as u32, n.r[14] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DBA0; return; }
                    cur_pc = 0x8029DBA0;
                } else {
                    cur_pc = 0x8029DBD0;
                }
            }
            0x8029DBD0 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029DBD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029dbd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DBD4 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DBF0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF8029DC00u64;
                n.r[2] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029DC14; return;
            }
            0x8029DC00 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[3];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DC14 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                cur_pc = 0x8029DC40;
            }
            0x8029DC40 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DC68; return;
                } else {
                    cur_pc = 0x8029DC48;
                }
            }
            0x8029DC48 => {
                cyc += 3;
                n.r[18] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[18] != n.r[2];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DC40; return; }
                    cur_pc = 0x8029DC40;
                } else {
                    cur_pc = 0x8029DC54;
                }
            }
            0x8029DC54 => {
                cyc += 4;
                n.r[18] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = n.r[18] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DC40; return; }
                    cur_pc = 0x8029DC40;
                } else {
                    cur_pc = 0x8029DC64;
                }
            }
            0x8029DC64 => {
                cyc += 2;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029DC68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029dc68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DC68 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DC80 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7FC8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w32((n.r[1] as u32).wrapping_sub(0x7A98), n.r[2] as u32);
                n.r[3] = 0x78u64;
                cur_pc = 0x8029DCA4;
            }
            0x8029DCA4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x8029DCC0;
                } else {
                    cur_pc = 0x8029DCAC;
                }
            }
            0x8029DCAC => {
                cyc += 5;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, 0u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DCA4; return; }
                    cur_pc = 0x8029DCA4;
                } else {
                    cur_pc = 0x8029DCC0;
                }
            }
            0x8029DCC0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DCD4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7FC8)) as i32 as i64 as u64;
                n.r[3] = 0x78u64;
                cur_pc = 0x8029DCF4;
            }
            0x8029DCF4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DD3C; return;
                } else {
                    cur_pc = 0x8029DCFC;
                }
            }
            0x8029DCFC => {
                cyc += 4;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DCF4; return; }
                    cur_pc = 0x8029DCF4;
                } else {
                    n.cycles = cyc; n.pc = 0x8029DD0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029dd0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DD0C => {
                cyc += 11;
                n.w32(n.r[2] as u32, n.r[18] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[3] = n.r[3] ^ 0x1u64;
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7A98)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                if b_taken {
                    cur_pc = 0x8029DD3C;
                } else {
                    cur_pc = 0x8029DD38;
                }
            }
            0x8029DD38 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x7A98), n.r[2] as u32);
                cur_pc = 0x8029DD3C;
            }
            0x8029DD3C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DD54 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7FC8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8568)) as i32 as i64 as u64;
                cur_pc = 0x8029DD78;
            }
            0x8029DD78 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DDB0; return;
                } else {
                    cur_pc = 0x8029DD84;
                }
            }
            0x8029DD84 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[18];
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DD78; return; }
                    cur_pc = 0x8029DD78;
                } else {
                    cur_pc = 0x8029DD90;
                }
            }
            0x8029DD90 => {
                cyc += 3;
                n.w32(n.r[2] as u32, 0u32);
                let b_taken = n.r[2] != n.r[3];
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DDA8; return;
                } else {
                    cur_pc = 0x8029DD9C;
                }
            }
            0x8029DD9C => {
                cyc += 4;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0xFFFFFFF4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7A98), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x8029DDA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029dda8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DDA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DD78; return;
                } else {
                    cur_pc = 0x8029DDB0;
                }
            }
            0x8029DDB0 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DDC8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7FC8)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[18]);
                n.r[6] = n.r[2];
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7A98)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x7FA4)) as u64;
                cur_pc = 0x8029DDF0;
            }
            0x8029DDF0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029DE38;
                } else {
                    cur_pc = 0x8029DDFC;
                }
            }
            0x8029DDFC => {
                cyc += 3;
                n.r[18] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DDF0; return; }
                    cur_pc = 0x8029DDF0;
                } else {
                    cur_pc = 0x8029DE08;
                }
            }
            0x8029DE08 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[4];
                if b_taken {
                    cur_pc = 0x8029DE20;
                } else {
                    cur_pc = 0x8029DE14;
                }
            }
            0x8029DE14 => {
                cyc += 3;
                n.r[6] = n.r[2];
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DDF0; return; }
                    cur_pc = 0x8029DDF0;
                } else {
                    cur_pc = 0x8029DE20;
                }
            }
            0x8029DE20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029DE28u64;
                n.r[13] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029DE50; return;
            }
            0x8029DE28 => {
                cyc += 4;
                n.w32(n.r[2] as u32, 0u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DDF0; return; }
                    cur_pc = 0x8029DDF0;
                } else {
                    cur_pc = 0x8029DE38;
                }
            }
            0x8029DE38 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[1] as u32).wrapping_sub(0x7A98), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029de50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DE50 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[18]);
                n.r[2] = 0x8u64;
                cur_pc = 0x8029DE6C;
            }
            0x8029DE6C => {
                cyc += 6;
                n.r[3] = n.r64(n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                n.w64((n.r[13] as u32).wrapping_sub(0x8), n.r[3]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DE6C; return; }
                    cur_pc = 0x8029DE6C;
                } else {
                    cur_pc = 0x8029DE84;
                }
            }
            0x8029DE84 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029DEA0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.r[2] = 0xCu64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7440)) as i32 as i64 as u64;
                cur_pc = 0x8029DECC;
            }
            0x8029DECC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029DEE4; return;
                } else {
                    cur_pc = 0x8029DED4;
                }
            }
            0x8029DED4 => {
                cyc += 4;
                n.w8((n.r[3] as u32).wrapping_add(0x6), 0u64 as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DECC; return; }
                    cur_pc = 0x8029DECC;
                } else {
                    n.cycles = cyc; n.pc = 0x8029DEE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029dee4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DEE4 => {
                cyc += 14;
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.r[3] = 0xFFFFFFFF803B0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x35F0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3500)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803B0000u64;
                n.r[3] = 0xFFFFFFFF802C0000u64;
                n.fpu_mtc1(0, 0u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x35F8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x23B4)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                cur_pc = 0x8029DF18;
            }
            0x8029DF18 => {
                cyc += 4;
                n.r[7] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[7] == n.r[1];
                n.w32(n.r[2] as u32, n.r[7] as u32);
                if b_taken {
                    cur_pc = 0x8029DF54;
                } else {
                    cur_pc = 0x8029DF28;
                }
            }
            0x8029DF28 => {
                cyc += 11;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.w16((n.r[2] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w16((n.r[2] as u32).wrapping_add(0xE), 0u64 as u16);
                n.w8((n.r[2] as u32).wrapping_add(0x10), n.r[4] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x11), n.r[5] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x12), n.r[6] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x13), 0u64 as u8);
                n.w8((n.r[2] as u32).wrapping_add(0x14), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DF18; return; }
                    cur_pc = 0x8029DF18;
                } else {
                    cur_pc = 0x8029DF54;
                }
            }
            0x8029DF54 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029df78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029DF78 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.r[3] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x35F0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x23B4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x8029DFC8;
            }
            0x8029DFC8 => {
                cyc += 4;
                n.r[5] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029E06C; return;
                } else {
                    cur_pc = 0x8029DFD8;
                }
            }
            0x8029DFD8 => {
                cyc += 4;
                n.r[6] = n.r8(n.r[5] as u32) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[18];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DFC8; return; }
                    cur_pc = 0x8029DFC8;
                } else {
                    cur_pc = 0x8029DFE8;
                }
            }
            0x8029DFE8 => {
                cyc += 8;
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x1)) as u64;
                n.r[6] = n.r8((n.r[5] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[7] = ((n.r[7] as u32) << 1) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029DFC8; return; }
                    cur_pc = 0x8029DFC8;
                } else {
                    n.cycles = cyc; n.pc = 0x8029E008; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

