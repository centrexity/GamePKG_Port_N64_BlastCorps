// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8026109C {
            if v_pc < 0x80260858 {
                if v_pc < 0x8026043C {
                    if v_pc < 0x80260210 {
                        if v_pc >= 0x80260010 && v_pc <= 0x802600A8 { f_80260010(n); }
                        else                         if v_pc >= 0x802600B0 && v_pc <= 0x80260148 { f_802600b0(n); }
                        else                         if v_pc >= 0x80260164 && v_pc <= 0x80260200 { f_80260164(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80260210 && v_pc <= 0x802602A0 { f_80260210(n); }
                        else                         if v_pc >= 0x802602B0 && v_pc <= 0x80260350 { f_802602b0(n); }
                        else                         if v_pc >= 0x80260360 && v_pc <= 0x80260390 { f_80260360(n); }
                        else                         if v_pc >= 0x802603B4 && v_pc <= 0x80260434 { f_802603b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802605FC {
                        if v_pc >= 0x8026043C && v_pc <= 0x802604B0 { f_8026043c(n); }
                        else                         if v_pc >= 0x802604C0 && v_pc <= 0x80260550 { f_802604c0(n); }
                        else                         if v_pc >= 0x80260560 && v_pc <= 0x802605F0 { f_80260560(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802605FC && v_pc <= 0x80260650 { f_802605fc(n); }
                        else                         if v_pc >= 0x80260678 && v_pc <= 0x802606F4 { f_80260678(n); }
                        else                         if v_pc >= 0x80260704 && v_pc <= 0x8026078C { f_80260704(n); }
                        else                         if v_pc >= 0x802607A4 && v_pc <= 0x80260834 { f_802607a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80260CB4 {
                    if v_pc < 0x80260A30 {
                        if v_pc >= 0x80260858 && v_pc <= 0x802608C8 { f_80260858(n); }
                        else                         if v_pc >= 0x802608E8 && v_pc <= 0x8026095C { f_802608e8(n); }
                        else                         if v_pc >= 0x80260980 && v_pc <= 0x80260A20 { f_80260980(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80260A30 && v_pc <= 0x80260AA8 { f_80260a30(n); }
                        else                         if v_pc >= 0x80260AB8 && v_pc <= 0x80260B40 { f_80260ab8(n); }
                        else                         if v_pc >= 0x80260B58 && v_pc <= 0x80260BFC { f_80260b58(n); }
                        else                         if v_pc >= 0x80260C04 && v_pc <= 0x80260C50 { f_80260c04(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80260E2C {
                        if v_pc >= 0x80260CB4 && v_pc <= 0x80260D0C { f_80260cb4(n); }
                        else                         if v_pc >= 0x80260D18 && v_pc <= 0x80260D7C { f_80260d18(n); }
                        else                         if v_pc >= 0x80260D88 && v_pc <= 0x80260E1C { f_80260d88(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80260E2C && v_pc <= 0x80260EC0 { f_80260e2c(n); }
                        else                         if v_pc >= 0x80260ED0 && v_pc <= 0x80260F50 { f_80260ed0(n); }
                        else                         if v_pc >= 0x80260F60 && v_pc <= 0x80260FD4 { f_80260f60(n); }
                        else                         if v_pc >= 0x80260FF4 && v_pc <= 0x80261090 { f_80260ff4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8026194C {
                if v_pc < 0x80261504 {
                    if v_pc < 0x80261284 {
                        if v_pc >= 0x8026109C && v_pc <= 0x80261114 { f_8026109c(n); }
                        else                         if v_pc >= 0x80261144 && v_pc <= 0x802611DC { f_80261144(n); }
                        else                         if v_pc >= 0x802611F0 && v_pc <= 0x80261274 { f_802611f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80261284 && v_pc <= 0x80261308 { f_80261284(n); }
                        else                         if v_pc >= 0x80261318 && v_pc <= 0x802613AC { f_80261318(n); }
                        else                         if v_pc >= 0x802613B4 && v_pc <= 0x802613E0 { f_802613b4(n); }
                        else                         if v_pc >= 0x80261460 && v_pc <= 0x802614E0 { f_80261460(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802616DC {
                        if v_pc >= 0x80261504 && v_pc <= 0x80261570 { f_80261504(n); }
                        else                         if v_pc >= 0x80261588 && v_pc <= 0x8026160C { f_80261588(n); }
                        else                         if v_pc >= 0x80261634 && v_pc <= 0x802616B4 { f_80261634(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802616DC && v_pc <= 0x80261750 { f_802616dc(n); }
                        else                         if v_pc >= 0x80261788 && v_pc <= 0x802617E8 { f_80261788(n); }
                        else                         if v_pc >= 0x802617F4 && v_pc <= 0x8026185C { f_802617f4(n); }
                        else                         if v_pc >= 0x802618A0 && v_pc <= 0x80261918 { f_802618a0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80261C3C {
                    if v_pc < 0x80261B28 {
                        if v_pc >= 0x8026194C && v_pc <= 0x802619EC { f_8026194c(n); }
                        else                         if v_pc >= 0x802619FC && v_pc <= 0x80261A8C { f_802619fc(n); }
                        else                         if v_pc >= 0x80261A98 && v_pc <= 0x80261B24 { f_80261a98(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80261B28 && v_pc <= 0x80261B58 { f_80261b28(n); }
                        else                         if v_pc >= 0x80261B5C && v_pc <= 0x80261BA4 { f_80261b5c(n); }
                        else                         if v_pc >= 0x80261BAC && v_pc <= 0x80261BDC { f_80261bac(n); }
                        else                         if v_pc >= 0x80261BE4 && v_pc <= 0x80261C34 { f_80261be4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80261DEC {
                        if v_pc >= 0x80261C3C && v_pc <= 0x80261C8C { f_80261c3c(n); }
                        else                         if v_pc >= 0x80261C94 && v_pc <= 0x80261CDC { f_80261c94(n); }
                        else                         if v_pc >= 0x80261CE4 && v_pc <= 0x80261D4C { f_80261ce4(n); }
                        else                         if v_pc >= 0x80261D58 && v_pc <= 0x80261DE0 { f_80261d58(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80261DEC && v_pc <= 0x80261E80 { f_80261dec(n); }
                        else                         if v_pc >= 0x80261E88 && v_pc <= 0x80261EF4 { f_80261e88(n); }
                        else                         if v_pc >= 0x80261EFC && v_pc <= 0x80261F54 { f_80261efc(n); }
                        else                         if v_pc >= 0x80261F60 && v_pc <= 0x80261FF8 { f_80261f60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80260010 || nxt > 0x80261FF8 { return; }
    }
}

pub fn f_80260010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260010 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80260024;
                } else {
                    cur_pc = 0x80260018;
                }
            }
            0x80260018 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[12] as u32).wrapping_add(0x3E)) as u64;
                n.r[14] = n.r[10] & 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                cur_pc = 0x80260024;
            }
            0x80260024 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80260048;
                } else {
                    cur_pc = 0x80260030;
                }
            }
            0x80260030 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80260048;
                } else {
                    cur_pc = 0x8026003C;
                }
            }
            0x8026003C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F11C; return;
                } else {
                    cur_pc = 0x80260048;
                }
            }
            0x80260048 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026005C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x3E)) as u64;
                n.r[24] = n.r[15] & 0x4u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802600A8;
                } else {
                    cur_pc = 0x8026007C;
                }
            }
            0x8026007C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = ((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260090u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D74E0; return;
            }
            0x80260090 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802600A8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7560; return;
            }
            0x802600A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802600B0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802604FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802600b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802600B0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFu64;
                n.r[31] = 0xFFFFFFFF802600C8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260148; return;
            }
            0x802600C8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802600D8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802600F8u64;
                n.r[4] = n.r8((n.r[24] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x802600F8 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0x10u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x2C));
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u16);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.fpu_s(2, 6, 0, 4);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0x8235u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260138u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x80260138 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260148 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF80260164u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260164(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260164 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802601F8;
                } else {
                    cur_pc = 0x80260178;
                }
            }
            0x80260178 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x802601E4;
                } else {
                    cur_pc = 0x802601A4;
                }
            }
            0x802601A4 => {
                cyc += 5;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0xC)) as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                n.r[13] = n.r[11] & n.r[12];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802601E4;
                } else {
                    cur_pc = 0x802601B8;
                }
            }
            0x802601B8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802601D0;
                } else {
                    cur_pc = 0x802601C0;
                }
            }
            0x802601C0 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x8), n.r[8] as u32);
                cur_pc = 0x802601D0;
            }
            0x802601D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802601D8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802601D8 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802601E4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802601E4 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80260178; return; }
                    cur_pc = 0x80260178;
                } else {
                    cur_pc = 0x802601F8;
                }
            }
            0x802601F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260200u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260200 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260210 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF80260228u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260228 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7318)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x731C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x2A), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80260274;
                } else {
                    cur_pc = 0x80260258;
                }
            }
            0x80260258 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[8] as u16);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80260258; return; }
                    cur_pc = 0x80260258;
                } else {
                    cur_pc = 0x80260274;
                }
            }
            0x80260274 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), 0u64 as u16);
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802602A0;
                } else {
                    cur_pc = 0x80260284;
                }
            }
            0x80260284 => {
                cyc += 7;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u16);
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80260284; return; }
                    cur_pc = 0x80260284;
                } else {
                    cur_pc = 0x802602A0;
                }
            }
            0x802602A0 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), 0u64 as u16);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802602CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802602B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802602b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802602B0 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[8] as u16);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802602B0; return; }
                    cur_pc = 0x802602B0;
                } else {
                    cur_pc = 0x802602CC;
                }
            }
            0x802602CC => {
                cyc += 8;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[11] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.w16(n.r[15] as u32, n.r[13] as u16);
                n.r[31] = 0xFFFFFFFF802602ECu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802602EC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260300 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7318)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802604E8; return;
                } else {
                    cur_pc = 0x8026032C;
                }
            }
            0x8026032C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260334u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260334 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF80260350u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7318), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x80260350 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260390; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260360; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260360 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7320), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802603B4; return;
                } else {
                    cur_pc = 0x80260390;
                }
            }
            0x80260390 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7320), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x731C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802603B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802603b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802603B4 => {
                cyc += 24;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0x5u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = if n.r[12] < 0x1u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0x2u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x36), n.r[15] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x3F), n.r[24] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[10] as u32).wrapping_add(0x2C));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x80260410;
            }
            0x80260410 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = n.r[13] & 0xF0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x3E), n.r[14] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x30), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x3E)) as u64;
                n.r[10] = n.r[25] & 0x20u64;
                cur_pc = 0x80260434;
            }
            0x80260434 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260470; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026043C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026043c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026043C => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.r[12] = ((n.r[4] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF80260464u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE890)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x80260464 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, (n.r[9] as u32).wrapping_add(0x28));
                if b_taken {
                    cur_pc = 0x802604A4;
                } else {
                    cur_pc = 0x80260470;
                }
            }
            0x80260470 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026049Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE890)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x8026049C => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[24] as u32).wrapping_add(0x28));
                cur_pc = 0x802604A4;
            }
            0x802604A4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802604C0; return;
                } else {
                    cur_pc = 0x802604B0;
                }
            }
            0x802604B0 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x3E)) as u64;
                n.r[12] = n.r[11] | 0x2u64;
                n.w8((n.r[10] as u32).wrapping_add(0x3E), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x802604C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802604c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802604C0 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0x40u64;
                n.r[15] = 0x7FFFu64;
                n.w8((n.r[9] as u32).wrapping_add(0x3D), 0u64 as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x3C), n.r[14] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x34), n.r[15] as u16);
                n.r[31] = 0xFFFFFFFF802604E8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802604E8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802604FC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x80260528;
                } else {
                    cur_pc = 0x8026051C;
                }
            }
            0x8026051C => {
                cyc += 4;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7320), n.r[24] as u32);
                cur_pc = 0x80260528;
            }
            0x80260528 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x731C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    cur_pc = 0x80260548;
                } else {
                    cur_pc = 0x8026053C;
                }
            }
            0x8026053C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x731C), n.r[9] as u32);
                cur_pc = 0x80260548;
            }
            0x80260548 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260550u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x80260550 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7318)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260590; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260560; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260560 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7318)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7318), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802605B0;
                } else {
                    cur_pc = 0x80260590;
                }
            }
            0x80260590 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7318), n.r[9] as u32);
                cur_pc = 0x802605B0;
            }
            0x802605B0 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x3E)) as u64;
                n.r[12] = n.r[11] & 0x4u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802605D8;
                } else {
                    cur_pc = 0x802605C4;
                }
            }
            0x802605C4 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x7310)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7310), n.r[14] as u16);
                cur_pc = 0x802605D8;
            }
            0x802605D8 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x3F), 0u64 as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260608; return;
                } else {
                    cur_pc = 0x802605F0;
                }
            }
            0x802605F0 => {
                cyc += 3;
                n.r[25] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260600; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802605FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802605fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802605FC => {
                cyc += 2;
                n.w32(n.r[8] as u32, 0u32);
                cur_pc = 0x80260600;
            }
            0x80260600 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x80260608;
            }
            0x80260608 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260618 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                n.r[5] = n.r[5] & 0xFFu64;
                if b_taken {
                    cur_pc = 0x8026062C;
                } else {
                    cur_pc = 0x80260620;
                }
            }
            0x80260620 => {
                cyc += 4;
                n.r[14] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.w8((n.r[4] as u32).wrapping_add(0x36), n.r[15] as u8);
                cur_pc = 0x8026062C;
            }
            0x8026062C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260634 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x80260644;
                } else {
                    cur_pc = 0x8026063C;
                }
            }
            0x8026063C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r8((n.r[4] as u32).wrapping_add(0x3F)) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260644 => {
                cyc += 3;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260650 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[5] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x46), 0u64 as u16);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802606C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260678; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260678 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[1] = 0xCu64;
                if b_taken {
                    cur_pc = 0x80260690;
                } else {
                    cur_pc = 0x80260688;
                }
            }
            0x80260688 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802606C4;
                } else {
                    cur_pc = 0x80260690;
                }
            }
            0x80260690 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[1] = 0x14u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x15u64;
                if b_taken {
                    cur_pc = 0x802606A8;
                } else {
                    cur_pc = 0x802606A0;
                }
            }
            0x802606A0 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x802606CC;
                } else {
                    cur_pc = 0x802606A8;
                }
            }
            0x802606A8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x26u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x31u64;
                if b_taken {
                    cur_pc = 0x802606C4;
                } else {
                    cur_pc = 0x802606BC;
                }
            }
            0x802606BC => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802606CC;
                } else {
                    cur_pc = 0x802606C4;
                }
            }
            0x802606C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802608B8; return;
                } else {
                    cur_pc = 0x802606CC;
                }
            }
            0x802606CC => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802606F4u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x80260300; return;
            }
            0x802606F4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802607CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260704; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260704(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260704 => {
                cyc += 25;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[14] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[12] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[12] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x3E)) as u64;
                n.r[13] = n.r[8] & 0x10u64;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFFFEFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802607A4; return;
                } else {
                    cur_pc = 0x80260768;
                }
            }
            0x80260768 => {
                cyc += 9;
                n.r[15] = n.r[8] & n.r[1];
                n.w8((n.r[25] as u32).wrapping_add(0x3E), n.r[15] as u8);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026078Cu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8026078C => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802607C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802607A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802607a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802607A4 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802607C0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802607C0 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802607DC;
                } else {
                    cur_pc = 0x802607CC;
                }
            }
            0x802607CC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9124)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802607DCu64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802607DC => {
                cyc += 16;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[25] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = n.r[14] & 0xC0u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80260828;
                } else {
                    cur_pc = 0x8026081C;
                }
            }
            0x8026081C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802606CC; return;
                } else {
                    cur_pc = 0x80260828;
                }
            }
            0x80260828 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802608A0; return;
                } else {
                    cur_pc = 0x80260834;
                }
            }
            0x80260834 => {
                cyc += 9;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x3E)) as u64;
                n.r[15] = n.r[8] | 0x1u64;
                n.w8((n.r[13] as u32).wrapping_add(0x3E), n.r[15] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802608A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260858; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260858(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260858 => {
                cyc += 18;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0x200u64;
                n.r[9] = n.r8((n.r[10] as u32).wrapping_add(0x3E)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r[9] | 0x10u64;
                n.w8((n.r[10] as u32).wrapping_add(0x3E), n.r[11] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u16);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802608A0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802608A0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802608B4;
                } else {
                    cur_pc = 0x802608AC;
                }
            }
            0x802608AC => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                cur_pc = 0x802608B4;
            }
            0x802608B4 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                cur_pc = 0x802608B8;
            }
            0x802608B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802608C8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260918; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802608E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802608e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802608E8 => {
                cyc += 10;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x3E)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFEFu64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r[24] & n.r[1];
                n.w8((n.r[15] as u32).wrapping_add(0x3E), n.r[25] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80260910u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x80260910 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80260924;
                } else {
                    cur_pc = 0x80260918;
                }
            }
            0x80260918 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80260924u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF914C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260924 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260934 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80260948u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260948 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802609B8; return;
                } else {
                    cur_pc = 0x8026095C;
                }
            }
            0x8026095C => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = 0x400u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x3E)) as u64;
                n.r[9] = n.r[25] & n.r[8];
                let b_taken = n.r[9] != n.r[8];
                n.r[1] = 0xFFFFFFFFFFFFFFEFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802609A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260980; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260980(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260980 => {
                cyc += 8;
                n.r[10] = n.r[25] & n.r[1];
                n.w8((n.r[24] as u32).wrapping_add(0x3E), n.r[10] as u8);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802609A0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802609A0 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026095C; return;
                } else {
                    cur_pc = 0x802609B8;
                }
            }
            0x802609B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802609C0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802609C0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802609D0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802609E0u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80260934; return;
            }
            0x802609E0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802609F0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80260A00u64;
                n.r[4] = 0x11u64;
                n.cycles = cyc; n.pc = 0x80260934; return;
            }
            0x80260A00 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260A10 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80260A20u64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x80260934; return;
            }
            0x80260A20 => {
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

pub fn f_80260a30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260A30 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80260A44u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260A44 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80260AA0;
                } else {
                    cur_pc = 0x80260A5C;
                }
            }
            0x80260A5C => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[9] = n.r[8] & 0x3Fu64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x80260A84;
                } else {
                    cur_pc = 0x80260A7C;
                }
            }
            0x80260A7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260A84u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x80260A84 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80260A5C; return; }
                    cur_pc = 0x80260A5C;
                } else {
                    cur_pc = 0x80260AA0;
                }
            }
            0x80260AA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260AA8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x80260AA8 => {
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

pub fn f_80260ab8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260AB8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80260B08;
                } else {
                    cur_pc = 0x80260AE8;
                }
            }
            0x80260AE8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80260B00u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x80260B00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80260B14;
                } else {
                    cur_pc = 0x80260B08;
                }
            }
            0x80260B08 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80260B14u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF917C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260B14 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260B24 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[15] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r16(n.r[24] as u32) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260B40 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF80260B58u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260B58 => {
                cyc += 15;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7320)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[15] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80260BFC;
                } else {
                    cur_pc = 0x80260B94;
                }
            }
            0x80260B94 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[25] = n.r[14] & 0x3Fu64;
                let b_taken = n.r[25] != n.r[24];
                if b_taken {
                    cur_pc = 0x80260BD8;
                } else {
                    cur_pc = 0x80260BB4;
                }
            }
            0x80260BB4 => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[8] = 0x800u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80260BD8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x80260BD8 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[12] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80260B94; return; }
                    cur_pc = 0x80260B94;
                } else {
                    cur_pc = 0x80260BFC;
                }
            }
            0x80260BFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80260C04u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260C04 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260C20 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x727C)) as u64;
                cur_pc = 0x80260C28;
            }
            0x80260C28 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r[14] ^ 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x727C), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF80260C50u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D76C0; return;
            }
            0x80260C50 => {
                cyc += 25;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x772A), 0u64 as u8);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x770C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7708), n.r[24] as u8);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7408)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7510)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80260CB4u64;
                n.r[4] = n.r[10];
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260cb4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260CB4 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x727C)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7510)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260CE0u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7C4C; return;
            }
            0x80260CE0 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x727C)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260D0Cu64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D81B0; return;
            }
            0x80260D0C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80260D18u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D81F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260d18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260D18 => {
                cyc += 21;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x7708)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x7300)) as i16 as i64 as u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x770C));
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x7278));
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 8, 6);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 8, 10);
                n.fpu_s(2, 4, 16, 18);
                n.fpu_s(13, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80260D6Cu64;
                n.cycles = cyc; n.pc = 0x802D8220; return;
            }
            0x80260D6C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260D7C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7708)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.cycles = cyc; n.pc = 0x80260D88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260d88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260D88 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x7300)) as i16 as i64 as u64;
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_mtc1(6, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x7278));
                n.fpu_w(32, 8, 6);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x770C));
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 8, 10);
                n.fpu_s(2, 18, 16, 4);
                n.fpu_s(13, 6, 18, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80260DE0u64;
                n.cycles = cyc; n.pc = 0x802D8220; return;
            }
            0x80260DE0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260DF0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x7278));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260DFC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                cur_pc = 0x80260E04;
            }
            0x80260E04 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260E1Cu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x7238)) as u64;
                n.cycles = cyc; n.pc = 0x80260EE0; return;
            }
            0x80260E1C => {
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

pub fn f_80260e2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260E2C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                cur_pc = 0x80260E34;
            }
            0x80260E34 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260E50u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7740), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D8260; return;
            }
            0x80260E50 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x772C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80260E70u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x71FC)) as u64;
                n.cycles = cyc; n.pc = 0x80261FB0; return;
            }
            0x80260E70 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260E80 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                cur_pc = 0x80260E90;
            }
            0x80260E90 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x71C0)) as u64;
                n.r[31] = 0xFFFFFFFF80260EB0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7740), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80261FB0; return;
            }
            0x80260EB0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260EC0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80260ED0u64;
                n.cycles = cyc; n.pc = 0x80260DFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260ed0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260ED0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80260EE0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7728)) as u64;
                cur_pc = 0x80260EE8;
            }
            0x80260EE8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                if b_taken {
                    cur_pc = 0x80260F0C;
                } else {
                    cur_pc = 0x80260EF8;
                }
            }
            0x80260EF8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80260F04u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF91F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260F04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80260F50;
                } else {
                    cur_pc = 0x80260F0C;
                }
            }
            0x80260F0C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9224)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260F1Cu64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260F1C => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7708)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x1u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1F0), n.r[15] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7708), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7730), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7729), n.r[8] as u8);
                cur_pc = 0x80260F50;
            }
            0x80260F50 => {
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

pub fn f_80260f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260F60 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF80260F78u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9234)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260F78 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6C30)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026100C; return;
                } else {
                    cur_pc = 0x80260F90;
                }
            }
            0x80260F90 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x6C30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFE0C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[25];
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80260FBC;
                } else {
                    cur_pc = 0x80260FB0;
                }
            }
            0x80260FB0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7730), n.r[9] as u8);
                cur_pc = 0x80260FBC;
            }
            0x80260FBC => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9240)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260FD4u64;
                n.r[5] = n.r8((n.r[10] as u32).wrapping_add(0x1F0)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80260FD4 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x1F0)) as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80260FF4u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7708), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x802D76C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80260ff4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80260FF4 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.r[13] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7728), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7714));
                cur_pc = 0x8026100C;
            }
            0x8026100C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026101C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261030u64;
                n.cycles = cyc; n.pc = 0x80260F60; return;
            }
            0x80261030 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261040 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF80261058u64;
                n.cycles = cyc; n.pc = 0x80260F60; return;
            }
            0x80261058 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261068 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7728)) as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802610C8; return;
                } else {
                    cur_pc = 0x80261088;
                }
            }
            0x80261088 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802611DC; return;
                } else {
                    cur_pc = 0x80261090;
                }
            }
            0x80261090 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8026109Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026109c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026109C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802611DC; return;
                } else {
                    cur_pc = 0x802610A4;
                }
            }
            0x802610A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7714)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802610B8u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7708)) as u64;
                n.cycles = cyc; n.pc = 0x80260C20; return;
            }
            0x802610B8 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7728), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802611DC; return;
                } else {
                    cur_pc = 0x802610C8;
                }
            }
            0x802610C8 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x727C)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802610F0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D76F0; return;
            }
            0x802610F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802610FCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x802610FC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802611DC; return;
                } else {
                    cur_pc = 0x80261108;
                }
            }
            0x80261108 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802611DC; return;
                } else {
                    cur_pc = 0x80261114;
                }
            }
            0x80261114 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x727C)) as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261144u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7790; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261144 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026115Cu64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x1EC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D82A0; return;
            }
            0x8026115C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x114), 0u32);
                cur_pc = 0x80261160;
            }
            0x80261160 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x40u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80261160; return; }
                    cur_pc = 0x80261160;
                } else {
                    cur_pc = 0x802611A0;
                }
            }
            0x802611A0 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7728), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x7714));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(50, 0, 6, 8);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x802611DC;
                } else {
                    cur_pc = 0x802611D0;
                }
            }
            0x802611D0 => {
                cyc += 3;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF802611DCu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x802611DC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802611f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802611F0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x727C)) as u64;
                cur_pc = 0x802611F8;
            }
            0x802611F8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEF8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261220u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D76F0; return;
            }
            0x80261220 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7729)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80261274;
                } else {
                    cur_pc = 0x80261230;
                }
            }
            0x80261230 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x7728)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80261274;
                } else {
                    cur_pc = 0x80261240;
                }
            }
            0x80261240 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8026124Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x8026124C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80261274;
                } else {
                    cur_pc = 0x80261254;
                }
            }
            0x80261254 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80261274;
                } else {
                    cur_pc = 0x80261260;
                }
            }
            0x80261260 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8026126Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9250)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026126C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80261274u64;
                n.cycles = cyc; n.pc = 0x8026101C; return;
            }
            0x80261274 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261284 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7729)) as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802612B4;
                } else {
                    cur_pc = 0x802612A4;
                }
            }
            0x802612A4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261388; return;
                } else {
                    cur_pc = 0x802612AC;
                }
            }
            0x802612AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802613B4; return;
                } else {
                    cur_pc = 0x802612B4;
                }
            }
            0x802612B4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802612C0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x802612C0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802613B4; return;
                } else {
                    cur_pc = 0x802612CC;
                }
            }
            0x802612CC => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x727C)) as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7518)) as i32 as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802612FCu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D76F0; return;
            }
            0x802612FC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80261308u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8260; return;
            }
            0x80261308 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x1EC), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x80261318; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261318 => {
                cyc += 16;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x40u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80261318; return; }
                    cur_pc = 0x80261318;
                } else {
                    cur_pc = 0x80261358;
                }
            }
            0x80261358 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80261364u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D76C0; return;
            }
            0x80261364 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x2u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1F4)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7729), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802613B4; return;
                } else {
                    cur_pc = 0x80261388;
                }
            }
            0x80261388 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80261394u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x80261394 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802613B4; return;
                } else {
                    cur_pc = 0x8026139C;
                }
            }
            0x8026139C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7708)) as u64;
                n.r[31] = 0xFFFFFFFF802613ACu64;
                n.r[5] = 0x3F800000u64;
                n.cycles = cyc; n.pc = 0x80260C20; return;
            }
            0x802613AC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7729), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802613B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802613b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802613B4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802613C8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF802613E0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8310; return;
            }
            0x802613E0 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7708)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x7300)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x7278));
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_w(32, 6, 4);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x770C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(2, 6, 18, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x6D60));
                n.fpu_s(1, 10, 6, 8);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(0, 16, 10, 4);
                n.fpu_d(13, 18, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.r[8] = n.fpu_mfc1(18);
                n.r[9] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261460; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261460(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261460 => {
                cyc += 9;
                n.r[10] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[8] as u16);
                n.fpu_w(32, 10, 8);
                n.fpu_s(1, 4, 10, 6);
                n.fpu_s(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802614A0;
                } else {
                    cur_pc = 0x80261484;
                }
            }
            0x80261484 => {
                cyc += 7;
                n.r[11] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_w(32, 8, 18);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(1, 20, 8, 6);
                if b_taken {
                    cur_pc = 0x802614C4;
                } else {
                    cur_pc = 0x802614A0;
                }
            }
            0x802614A0 => {
                cyc += 10;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x770C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_s(2, 16, 10, 4);
                n.fpu_w(32, 8, 18);
                n.fpu_s(1, 20, 8, 16);
                n.fpu_s(7, 20, 20, 0);
                cur_pc = 0x802614C4;
            }
            0x802614C4 => {
                cyc += 7;
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(60, 0, 20, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261504; return;
                } else {
                    cur_pc = 0x802614E0;
                }
            }
            0x802614E0 => {
                cyc += 10;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x770C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x772A), 0u64 as u8);
                n.fpu_s(2, 18, 10, 4);
                n.fpu_s(13, 8, 18, 0);
                n.r[15] = n.fpu_mfc1(8);
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x80261504; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261504(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261504 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261514u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8220; return;
            }
            0x80261514 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261528 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                cur_pc = 0x80261530;
            }
            0x80261530 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261560;
                } else {
                    cur_pc = 0x80261548;
                }
            }
            0x80261548 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x772C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261558u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x802D82A0; return;
            }
            0x80261558 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x772C), 0u32);
                cur_pc = 0x80261560;
            }
            0x80261560 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261570 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(12, (n.r[1] as u32).wrapping_add(0x770C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0x772A), n.r[14] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261588(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261588 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0x20000u64;
                n.r[6] = n.r[6] | 0xA280u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802615ACu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8320; return;
            }
            0x802615AC => {
                cyc += 16;
                n.r[14] = 0x350000u64;
                n.r[15] = 0x350000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x950)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x39A0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80040000u64;
                n.r[25] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = n.r[5] | 0xB400u64;
                n.r[4] = n.r[15];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.r[31] = 0xFFFFFFFF802615ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x802615EC => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8026160Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x8026160C => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[4] = 0x350000u64;
                n.r[9] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x950)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.r[31] = 0xFFFFFFFF80261634u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261634(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261634 => {
                cyc += 4;
                n.r[5] = 0x350000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x39A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261644u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8464; return;
            }
            0x80261644 => {
                cyc += 20;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = 0x3A0000u64;
                n.r[13] = 0x3A0000u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1920)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x48C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80040000u64;
                n.r[24] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[5] = n.r[5] | 0xB400u64;
                n.r[4] = n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.r[31] = 0xFFFFFFFF80261694u64;
                n.w32((n.r[1] as u32).wrapping_add(0x773C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80261694 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802616B4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802616B4 => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[2] as u32);
                n.r[4] = 0x3A0000u64;
                n.r[25] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1920)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.r[31] = 0xFFFFFFFF802616DCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802616dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802616DC => {
                cyc += 4;
                n.r[5] = 0x3A0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x48C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802616ECu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8464; return;
            }
            0x802616EC => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8026171Cu64;
                n.w32((n.r[1] as u32).wrapping_add(0x7738), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x8026171C => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7514), n.r[2] as u32);
                n.r[11] = 0x4u64;
                n.r[4] = 0x450000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF5C0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80261750u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80261750 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x214u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80261788u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261788(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261788 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7514), n.r[2] as u32);
                n.r[4] = 0x450000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF5C0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF802617B4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x802617B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0x450000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF5C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802617C8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8568; return;
            }
            0x802617C8 => {
                cyc += 8;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x21AEu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802617E8u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802617E8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7510), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x802617F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802617f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802617F4 => {
                cyc += 19;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7514)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7408)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7408), n.r[12] as u32);
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0x1u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80261848;
                } else {
                    cur_pc = 0x80261840;
                }
            }
            0x80261840 => {
                cyc += 3;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[11] as u32);
                cur_pc = 0x80261848;
            }
            0x80261848 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x42u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802617F4; return; }
                    cur_pc = 0x802617F4;
                } else {
                    cur_pc = 0x8026185C;
                }
            }
            0x8026185C => {
                cyc += 17;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x18u64;
                n.r[13] = 0x80u64;
                n.r[24] = 0x1u64;
                n.r[15] = 0x6u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802618A0u64;
                n.r[5] = 0xCu64;
                n.cycles = cyc; n.pc = 0x802676A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802618a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802618A0 => {
                cyc += 19;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x18u64;
                n.r[11] = 0x20u64;
                n.r[25] = 0x10u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[12] = 0x7Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x70), n.r[25] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[6] = n.r[9];
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802618ECu64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802618EC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7734), n.r[2] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261904u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9670; return;
            }
            0x80261904 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x773C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261918u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D97E0; return;
            }
            0x80261918 => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x40u64;
                n.r[13] = 0x20u64;
                n.r[24] = 0x8u64;
                n.r[15] = 0x8u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x94), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8026194Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025EDF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026194c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026194C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7718)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x771C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7720)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9260)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261978u64;
                n.r[5] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80261978 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x772A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7728), 0u64 as u8);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x1u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x770C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7710));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7730), n.r[12] as u8);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6C30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802619C0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80267A74; return;
            }
            0x802619C0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802619D0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < 0x1Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261A04; return;
                } else {
                    cur_pc = 0x802619EC;
                }
            }
            0x802619EC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9280)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802619FCu64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802619fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802619FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80261A34;
                } else {
                    cur_pc = 0x80261A04;
                }
            }
            0x80261A04 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x7184)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80261A34;
                } else {
                    cur_pc = 0x80261A20;
                }
            }
            0x80261A20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF80261A34u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80261A34 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261A44 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7708)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x26), 0u64 as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x80261A7C;
                } else {
                    cur_pc = 0x80261A70;
                }
            }
            0x80261A70 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80261A84;
                } else {
                    cur_pc = 0x80261A7C;
                }
            }
            0x80261A7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80261A84u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x80261A84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80261A8Cu64;
                n.cycles = cyc; n.pc = 0x802609F0; return;
            }
            0x80261A8C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261A98u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261E9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261a98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261A98 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0x8FE7u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r[8] & n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFBFF0000u64;
                n.r[1] = n.r[1] | 0xC0B0u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & n.r[1];
                if b_taken {
                    cur_pc = 0x80261ACC;
                } else {
                    cur_pc = 0x80261AC4;
                }
            }
            0x80261AC4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80261ADC;
                } else {
                    cur_pc = 0x80261ACC;
                }
            }
            0x80261ACC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80261AD4u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80260A30; return;
            }
            0x80261AD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80261ADCu64;
                n.r[4] = 0x5u64;
                n.cycles = cyc; n.pc = 0x80260A30; return;
            }
            0x80261ADC => {
                cyc += 10;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7710));
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x80261B10;
                } else {
                    cur_pc = 0x80261B04;
                }
            }
            0x80261B04 => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x1u64;
                n.r[1] = if n.r[13] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[12] < 0x1000u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261BF4; return;
                } else {
                    cur_pc = 0x80261B14;
                }
            }
            0x80261B10 => {
                cyc += 2;
                n.r[1] = if n.r[12] < 0x1000u64 { 1 } else { 0 };
                cur_pc = 0x80261B14;
            }
            0x80261B14 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[12] < 0x1001u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261B84; return;
                } else {
                    cur_pc = 0x80261B1C;
                }
            }
            0x80261B1C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261B28; return;
                } else {
                    cur_pc = 0x80261B24;
                }
            }
            0x80261B24 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261B84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261B2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261b28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261B28 => {
                cyc += 2;
                n.r[1] = 0x8000u64;
                cur_pc = 0x80261B2C;
            }
            0x80261B2C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261B38;
                } else {
                    cur_pc = 0x80261B34;
                }
            }
            0x80261B34 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E48; return;
                } else {
                    cur_pc = 0x80261B3C;
                }
            }
            0x80261B38 => {
                cyc += 2;
                n.r[1] = 0x40000u64;
                cur_pc = 0x80261B3C;
            }
            0x80261B3C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261B48;
                } else {
                    cur_pc = 0x80261B44;
                }
            }
            0x80261B44 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x100000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E28; return;
                } else {
                    cur_pc = 0x80261B4C;
                }
            }
            0x80261B48 => {
                cyc += 2;
                n.r[1] = 0x100000u64;
                cur_pc = 0x80261B4C;
            }
            0x80261B4C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261B58;
                } else {
                    cur_pc = 0x80261B54;
                }
            }
            0x80261B54 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261B5C; return;
                }
            }
            0x80261B58 => {
                cyc += 2;
                n.r[1] = 0x400000u64;
                n.cycles = cyc; n.pc = 0x80261B5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261b5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261B5C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261B68;
                } else {
                    cur_pc = 0x80261B64;
                }
            }
            0x80261B64 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D14; return;
                } else {
                    cur_pc = 0x80261B6C;
                }
            }
            0x80261B68 => {
                cyc += 2;
                n.r[1] = 0x40000000u64;
                cur_pc = 0x80261B6C;
            }
            0x80261B6C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261B7C;
                } else {
                    cur_pc = 0x80261B74;
                }
            }
            0x80261B74 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261B7C;
                }
            }
            0x80261B7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261B84;
                }
            }
            0x80261B84 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x20000000u64;
                if b_taken {
                    cur_pc = 0x80261B9C;
                } else {
                    cur_pc = 0x80261B94;
                }
            }
            0x80261B94 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261DE0; return;
                } else {
                    cur_pc = 0x80261B9C;
                }
            }
            0x80261B9C => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261BAC; return;
                } else {
                    cur_pc = 0x80261BA4;
                }
            }
            0x80261BA4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261BAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261bac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261BAC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80261BB8;
                } else {
                    cur_pc = 0x80261BB4;
                }
            }
            0x80261BB4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D20; return;
                } else {
                    cur_pc = 0x80261BBC;
                }
            }
            0x80261BB8 => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x80261BBC;
            }
            0x80261BBC => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261BC8;
                } else {
                    cur_pc = 0x80261BC4;
                }
            }
            0x80261BC4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D14; return;
                } else {
                    cur_pc = 0x80261BCC;
                }
            }
            0x80261BC8 => {
                cyc += 2;
                n.r[1] = 0x2u64;
                cur_pc = 0x80261BCC;
            }
            0x80261BCC => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80261BD8;
                } else {
                    cur_pc = 0x80261BD4;
                }
            }
            0x80261BD4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D14; return;
                } else {
                    cur_pc = 0x80261BDC;
                }
            }
            0x80261BD8 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x80261BDC;
            }
            0x80261BDC => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261BEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261BE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261be4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261BE4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261DEC; return;
                } else {
                    cur_pc = 0x80261BEC;
                }
            }
            0x80261BEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261BF4;
                }
            }
            0x80261BF4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = if n.r[25] < 0x1001u64 { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80261C0C;
                } else {
                    cur_pc = 0x80261C04;
                }
            }
            0x80261C04 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261C74; return;
                } else {
                    cur_pc = 0x80261C0C;
                }
            }
            0x80261C0C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x80261C1C;
                } else {
                    cur_pc = 0x80261C14;
                }
            }
            0x80261C14 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D7C; return;
                } else {
                    cur_pc = 0x80261C1C;
                }
            }
            0x80261C1C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x80261C2C;
                } else {
                    cur_pc = 0x80261C24;
                }
            }
            0x80261C24 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D40; return;
                } else {
                    cur_pc = 0x80261C2C;
                }
            }
            0x80261C2C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261C3C; return;
                } else {
                    cur_pc = 0x80261C34;
                }
            }
            0x80261C34 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261C3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261c3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261C3C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x20000u64;
                if b_taken {
                    cur_pc = 0x80261C4C;
                } else {
                    cur_pc = 0x80261C44;
                }
            }
            0x80261C44 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D14; return;
                } else {
                    cur_pc = 0x80261C4C;
                }
            }
            0x80261C4C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    cur_pc = 0x80261C5C;
                } else {
                    cur_pc = 0x80261C54;
                }
            }
            0x80261C54 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D14; return;
                } else {
                    cur_pc = 0x80261C5C;
                }
            }
            0x80261C5C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x80261C6C;
                } else {
                    cur_pc = 0x80261C64;
                }
            }
            0x80261C64 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D34; return;
                } else {
                    cur_pc = 0x80261C6C;
                }
            }
            0x80261C6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261C74;
                }
            }
            0x80261C74 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80261C8C;
                } else {
                    cur_pc = 0x80261C84;
                }
            }
            0x80261C84 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261CE4; return;
                } else {
                    cur_pc = 0x80261C8C;
                }
            }
            0x80261C8C => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261C9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261C94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261c94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261C94 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261DBC; return;
                } else {
                    cur_pc = 0x80261C9C;
                }
            }
            0x80261C9C => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80261CAC;
                } else {
                    cur_pc = 0x80261CA4;
                }
            }
            0x80261CA4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261CF0; return;
                } else {
                    cur_pc = 0x80261CAC;
                }
            }
            0x80261CAC => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80261CBC;
                } else {
                    cur_pc = 0x80261CB4;
                }
            }
            0x80261CB4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D40; return;
                } else {
                    cur_pc = 0x80261CBC;
                }
            }
            0x80261CBC => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x80261CCC;
                } else {
                    cur_pc = 0x80261CC4;
                }
            }
            0x80261CC4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261CFC; return;
                } else {
                    cur_pc = 0x80261CCC;
                }
            }
            0x80261CCC => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x80261CDC;
                } else {
                    cur_pc = 0x80261CD4;
                }
            }
            0x80261CD4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261CFC; return;
                } else {
                    cur_pc = 0x80261CDC;
                }
            }
            0x80261CDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261CE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261ce4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261CE4 => {
                cyc += 3;
                n.r[10] = 0x11u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261CF0;
                }
            }
            0x80261CF0 => {
                cyc += 3;
                n.r[11] = 0xAu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261CFC;
                }
            }
            0x80261CFC => {
                cyc += 3;
                n.r[12] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D08;
                }
            }
            0x80261D08 => {
                cyc += 3;
                n.r[13] = 0x21u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D14;
                }
            }
            0x80261D14 => {
                cyc += 3;
                n.r[14] = 0x21u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D20;
                }
            }
            0x80261D20 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261D2Cu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80261D2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D34;
                }
            }
            0x80261D34 => {
                cyc += 3;
                n.r[15] = 0xEu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D40;
                }
            }
            0x80261D40 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80261D4Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x80261D4C => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261D64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261D58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261d58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261D58 => {
                cyc += 3;
                n.r[24] = 0xCu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D64;
                }
            }
            0x80261D64 => {
                cyc += 3;
                n.r[25] = 0x13u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D70;
                }
            }
            0x80261D70 => {
                cyc += 3;
                n.r[8] = 0xFu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261D7C;
                }
            }
            0x80261D7C => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x80261DBC;
                } else {
                    cur_pc = 0x80261DA8;
                }
            }
            0x80261DA8 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261DB4u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80261DB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261DBC;
                }
            }
            0x80261DBC => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0x1u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7274)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[14] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    cur_pc = 0x80261DE0;
                }
            }
            0x80261DE0 => {
                cyc += 3;
                n.r[15] = 0x1Du64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261DEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261dec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261DEC => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0x1u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7274)) as u64;
                n.r[1] = 0x26u64;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[8] as u8);
                let b_taken = n.r[24] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x80261E54;
                } else {
                    cur_pc = 0x80261E14;
                }
            }
            0x80261E14 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x6D58));
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x7710));
                if b_taken {
                    cur_pc = 0x80261E54;
                } else {
                    cur_pc = 0x80261E28;
                }
            }
            0x80261E28 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261E34u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80261E34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80261E54;
                } else {
                    cur_pc = 0x80261E3C;
                }
            }
            0x80261E3C => {
                cyc += 3;
                n.r[9] = 0x28u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80261E54;
                } else {
                    cur_pc = 0x80261E48;
                }
            }
            0x80261E48 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261E54u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80261E54 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7708)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    cur_pc = 0x80261E74;
                } else {
                    cur_pc = 0x80261E68;
                }
            }
            0x80261E68 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E88; return;
                } else {
                    cur_pc = 0x80261E74;
                }
            }
            0x80261E74 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80261E80u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80261E80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261E8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261E88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261e88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261E88 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80261E8C;
            }
            0x80261E8C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261E9C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80261ECC;
                } else {
                    cur_pc = 0x80261EC0;
                }
            }
            0x80261EC0 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261F14; return;
                } else {
                    cur_pc = 0x80261ECC;
                }
            }
            0x80261ECC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80261EDC;
                } else {
                    cur_pc = 0x80261ED4;
                }
            }
            0x80261ED4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261F48; return;
                } else {
                    cur_pc = 0x80261EDC;
                }
            }
            0x80261EDC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x80261EEC;
                } else {
                    cur_pc = 0x80261EE4;
                }
            }
            0x80261EE4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261F68; return;
                } else {
                    cur_pc = 0x80261EEC;
                }
            }
            0x80261EEC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261EFC; return;
                } else {
                    cur_pc = 0x80261EF4;
                }
            }
            0x80261EF4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261F68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80261EFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261efc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261EFC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x20000000u64;
                if b_taken {
                    cur_pc = 0x80261F0C;
                } else {
                    cur_pc = 0x80261F04;
                }
            }
            0x80261F04 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80261F34;
                } else {
                    cur_pc = 0x80261F0C;
                }
            }
            0x80261F0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261F88; return;
                } else {
                    cur_pc = 0x80261F14;
                }
            }
            0x80261F14 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80261F20u64;
                n.r[5] = 0x5DC0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F20 => {
                cyc += 3;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80261F2Cu64;
                n.r[5] = 0x5DC0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261FA0; return;
                } else {
                    cur_pc = 0x80261F34;
                }
            }
            0x80261F34 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80261F40u64;
                n.r[5] = 0x61A8u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80261FA0; return;
                } else {
                    cur_pc = 0x80261F48;
                }
            }
            0x80261F48 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80261F54u64;
                n.r[5] = 0x4E20u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F54 => {
                cyc += 3;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80261F60u64;
                n.r[5] = 0x4E20u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80261f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80261F60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80261FA0;
                } else {
                    cur_pc = 0x80261F68;
                }
            }
            0x80261F68 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80261F74u64;
                n.r[5] = 0x6D60u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F74 => {
                cyc += 3;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80261F80u64;
                n.r[5] = 0x6D60u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80261FA0;
                } else {
                    cur_pc = 0x80261F88;
                }
            }
            0x80261F88 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80261F94u64;
                n.r[5] = 0x7FFFu64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261F94 => {
                cyc += 3;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80261FA0u64;
                n.r[5] = 0x7FFFu64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80261FA0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80261FB0 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7728), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7729), 0u64 as u8);
                n.r[14] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80261FC4;
            }
            0x80261FC4 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x6C30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7400), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x1u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7730), n.r[15] as u8);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7710)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80261FF8u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.cycles = cyc; n.pc = 0x80260C20; return;
            }
            0x80261FF8 => {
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

