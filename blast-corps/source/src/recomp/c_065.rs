// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80269018 {
            if v_pc < 0x80268878 {
                if v_pc < 0x80268428 {
                    if v_pc < 0x802681AC {
                        if v_pc >= 0x80268024 && v_pc <= 0x8026809C { f_80268024(n); }
                        else                         if v_pc >= 0x802680C4 && v_pc <= 0x80268140 { f_802680c4(n); }
                        else                         if v_pc >= 0x8026814C && v_pc <= 0x80268194 { f_8026814c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802681AC && v_pc <= 0x8026823C { f_802681ac(n); }
                        else                         if v_pc >= 0x80268244 && v_pc <= 0x802682D0 { f_80268244(n); }
                        else                         if v_pc >= 0x802682DC && v_pc <= 0x80268380 { f_802682dc(n); }
                        else                         if v_pc >= 0x80268388 && v_pc <= 0x8026841C { f_80268388(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80268678 {
                        if v_pc >= 0x80268428 && v_pc <= 0x802684C0 { f_80268428(n); }
                        else                         if v_pc >= 0x802684D4 && v_pc <= 0x80268544 { f_802684d4(n); }
                        else                         if v_pc >= 0x8026854C && v_pc <= 0x802685B8 { f_8026854c(n); }
                        else                         if v_pc >= 0x802685EC && v_pc <= 0x80268670 { f_802685ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80268678 && v_pc <= 0x802686E8 { f_80268678(n); }
                        else                         if v_pc >= 0x802686F8 && v_pc <= 0x802686F8 { f_802686f8(n); }
                        else                         if v_pc >= 0x80268778 && v_pc <= 0x80268778 { f_80268778(n); }
                        else                         if v_pc >= 0x802687F8 && v_pc <= 0x802687F8 { f_802687f8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80268BF8 {
                    if v_pc < 0x80268A74 {
                        if v_pc >= 0x80268878 && v_pc <= 0x802688CC { f_80268878(n); }
                        else                         if v_pc >= 0x802688DC && v_pc <= 0x80268970 { f_802688dc(n); }
                        else                         if v_pc >= 0x8026897C && v_pc <= 0x802689D0 { f_8026897c(n); }
                        else                         if v_pc >= 0x802689F4 && v_pc <= 0x802689F4 { f_802689f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80268A74 && v_pc <= 0x80268A74 { f_80268a74(n); }
                        else                         if v_pc >= 0x80268AC4 && v_pc <= 0x80268AC4 { f_80268ac4(n); }
                        else                         if v_pc >= 0x80268B44 && v_pc <= 0x80268B44 { f_80268b44(n); }
                        else                         if v_pc >= 0x80268B78 && v_pc <= 0x80268B78 { f_80268b78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80268E04 {
                        if v_pc >= 0x80268BF8 && v_pc <= 0x80268C60 { f_80268bf8(n); }
                        else                         if v_pc >= 0x80268C68 && v_pc <= 0x80268CD4 { f_80268c68(n); }
                        else                         if v_pc >= 0x80268D04 && v_pc <= 0x80268D74 { f_80268d04(n); }
                        else                         if v_pc >= 0x80268D84 && v_pc <= 0x80268D84 { f_80268d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80268E04 && v_pc <= 0x80268E04 { f_80268e04(n); }
                        else                         if v_pc >= 0x80268E84 && v_pc <= 0x80268F18 { f_80268e84(n); }
                        else                         if v_pc >= 0x80268F2C && v_pc <= 0x80268F90 { f_80268f2c(n); }
                        else                         if v_pc >= 0x80268FA4 && v_pc <= 0x8026900C { f_80268fa4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80269820 {
                if v_pc < 0x80269388 {
                    if v_pc < 0x80269198 {
                        if v_pc >= 0x80269018 && v_pc <= 0x80269018 { f_80269018(n); }
                        else                         if v_pc >= 0x80269098 && v_pc <= 0x80269098 { f_80269098(n); }
                        else                         if v_pc >= 0x80269118 && v_pc <= 0x80269118 { f_80269118(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80269198 && v_pc <= 0x80269198 { f_80269198(n); }
                        else                         if v_pc >= 0x80269218 && v_pc <= 0x80269258 { f_80269218(n); }
                        else                         if v_pc >= 0x80269260 && v_pc <= 0x802692D8 { f_80269260(n); }
                        else                         if v_pc >= 0x802692E0 && v_pc <= 0x80269380 { f_802692e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802695B8 {
                        if v_pc >= 0x80269388 && v_pc <= 0x80269428 { f_80269388(n); }
                        else                         if v_pc >= 0x80269434 && v_pc <= 0x80269460 { f_80269434(n); }
                        else                         if v_pc >= 0x80269484 && v_pc <= 0x80269484 { f_80269484(n); }
                        else                         if v_pc >= 0x80269504 && v_pc <= 0x8026958C { f_80269504(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802695B8 && v_pc <= 0x802695B8 { f_802695b8(n); }
                        else                         if v_pc >= 0x80269638 && v_pc <= 0x802696C0 { f_80269638(n); }
                        else                         if v_pc >= 0x802696EC && v_pc <= 0x802696EC { f_802696ec(n); }
                        else                         if v_pc >= 0x8026976C && v_pc <= 0x802697F4 { f_8026976c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80269C58 {
                    if v_pc < 0x802699EC {
                        if v_pc >= 0x80269820 && v_pc <= 0x80269820 { f_80269820(n); }
                        else                         if v_pc >= 0x802698A0 && v_pc <= 0x802698A0 { f_802698a0(n); }
                        else                         if v_pc >= 0x80269918 && v_pc <= 0x80269918 { f_80269918(n); }
                        else                         if v_pc >= 0x80269998 && v_pc <= 0x80269998 { f_80269998(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802699EC && v_pc <= 0x802699EC { f_802699ec(n); }
                        else                         if v_pc >= 0x80269A6C && v_pc <= 0x80269B14 { f_80269a6c(n); }
                        else                         if v_pc >= 0x80269B18 && v_pc <= 0x80269B50 { f_80269b18(n); }
                        else                         if v_pc >= 0x80269BC4 && v_pc <= 0x80269C44 { f_80269bc4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80269E94 {
                        if v_pc >= 0x80269C58 && v_pc <= 0x80269CC4 { f_80269c58(n); }
                        else                         if v_pc >= 0x80269CEC && v_pc <= 0x80269D74 { f_80269cec(n); }
                        else                         if v_pc >= 0x80269D90 && v_pc <= 0x80269E18 { f_80269d90(n); }
                        else                         if v_pc >= 0x80269E34 && v_pc <= 0x80269E68 { f_80269e34(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80269E94 && v_pc <= 0x80269EF8 { f_80269e94(n); }
                        else                         if v_pc >= 0x80269F00 && v_pc <= 0x80269F64 { f_80269f00(n); }
                        else                         if v_pc >= 0x80269F6C && v_pc <= 0x80269FD0 { f_80269f6c(n); }
                        else                         if v_pc >= 0x80269FD8 && v_pc <= 0x80269FD8 { f_80269fd8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80268024 || nxt > 0x80269FD8 { return; }
    }
}

pub fn f_80268024(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268024 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802680C4; return;
                } else {
                    cur_pc = 0x8026804C;
                }
            }
            0x8026804C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026809C;
                } else {
                    cur_pc = 0x80268060;
                }
            }
            0x80268060 => {
                cyc += 13;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x3AF0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80268094u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80268094 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268244; return;
                } else {
                    cur_pc = 0x8026809C;
                }
            }
            0x8026809C => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80268024; return; }
                    cur_pc = 0x80268024;
                } else {
                    n.cycles = cyc; n.pc = 0x802680C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802680c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802680C4 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5060)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x802680E0;
                } else {
                    cur_pc = 0x802680DC;
                }
            }
            0x802680DC => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x5060), n.r[11] as u32);
                cur_pc = 0x802680E0;
            }
            0x802680E0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x5CF0)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802680FC;
                } else {
                    cur_pc = 0x802680F0;
                }
            }
            0x802680F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802680FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF97F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802680FC => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8026811C;
                } else {
                    cur_pc = 0x80268108;
                }
            }
            0x80268108 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF80268114u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5CF4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80268114 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268244; return;
                } else {
                    cur_pc = 0x8026811C;
                }
            }
            0x8026811C => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[31] = 0xFFFFFFFF80268134u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF0), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x80268134 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268154; return;
                } else {
                    cur_pc = 0x80268140;
                }
            }
            0x80268140 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026814Cu64;
                n.r[5] = n.r[25];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026814c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026814C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802681AC; return;
                } else {
                    cur_pc = 0x80268154;
                }
            }
            0x80268154 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x5CF4)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80268194;
                } else {
                    cur_pc = 0x80268164;
                }
            }
            0x80268164 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF4), n.r[8] as u32);
                n.w32(n.r[8] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802681AC; return;
                } else {
                    cur_pc = 0x80268194;
                }
            }
            0x80268194 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF4), n.r[12] as u32);
                n.w32(n.r[12] as u32, 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x802681AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802681ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802681AC => {
                cyc += 27;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x3AF0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x3AF4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFA8C8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFAE68)) as i32 as i64 as u64;
                n.r[15] = 0x200u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x3AF4), n.r[8] as u32);
                cur_pc = 0x80268214;
            }
            0x80268214 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0u64;
                cur_pc = 0x8026822C;
            }
            0x8026822C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80268234u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x80268234 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026823Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8026823C => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268244; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268244(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268244 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80268254 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x5CF8)) as u64;
                cur_pc = 0x8026825C;
            }
            0x8026825C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x80268288;
                } else {
                    cur_pc = 0x80268268;
                }
            }
            0x80268268 => {
                cyc += 9;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF4), 0u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFA318)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF0), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5CF8), n.r[24] as u8);
                cur_pc = 0x80268288;
            }
            0x80268288 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFA308)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80260000u64;
                n.w32(n.r[4] as u32, n.r[25] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7FE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802682A4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x3AF4)) as i32 as i64 as u64;
                cur_pc = 0x802682AC;
            }
            0x802682AC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268308; return;
                } else {
                    cur_pc = 0x802682BC;
                }
            }
            0x802682BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFAE68)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802682D0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802682D0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802682E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802682DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802682dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802682DC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802682E8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9818)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802682E8 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x3AF4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[1] = if n.r[24] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802682BC; return;
                } else {
                    cur_pc = 0x80268308;
                }
            }
            0x80268308 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5CF4)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802683B4; return;
                } else {
                    cur_pc = 0x80268318;
                }
            }
            0x80268318 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x3AF0)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802683A0; return;
                } else {
                    cur_pc = 0x80268340;
                }
            }
            0x80268340 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5CF4)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[9];
                if b_taken {
                    cur_pc = 0x8026835C;
                } else {
                    cur_pc = 0x80268350;
                }
            }
            0x80268350 => {
                cyc += 4;
                n.r[15] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF4), n.r[15] as u32);
                cur_pc = 0x8026835C;
            }
            0x8026835C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80268364u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x80268364 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x5CF0)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268388; return;
                } else {
                    cur_pc = 0x80268374;
                }
            }
            0x80268374 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80268380u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x80268380 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802683A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268388; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268388(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268388 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CF0), n.r[25] as u32);
                n.w32(n.r[25] as u32, 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802683A0;
            }
            0x802683A0 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268318; return;
                } else {
                    cur_pc = 0x802683B4;
                }
            }
            0x802683B4 => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x3AF0)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x3AF4), 0u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x3AF0), n.r[13] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802683E0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                cur_pc = 0x802683E8;
            }
            0x802683E8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                let b_taken = n.r[14] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268650; return;
                } else {
                    cur_pc = 0x80268400;
                }
            }
            0x80268400 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x27DA)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268650; return;
                } else {
                    cur_pc = 0x80268410;
                }
            }
            0x80268410 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268650; return;
                } else {
                    cur_pc = 0x8026841C;
                }
            }
            0x8026841C => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268650; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268428; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268428 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x3C10)) as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268630; return;
                } else {
                    cur_pc = 0x80268454;
                }
            }
            0x80268454 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                let b_taken = n.r[13] == n.r[12];
                n.w8((n.r[29] as u32).wrapping_add(0x3A), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802684D4; return;
                } else {
                    cur_pc = 0x80268470;
                }
            }
            0x80268470 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x3C11)) as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[8];
                if b_taken {
                    cur_pc = 0x802684A8;
                } else {
                    cur_pc = 0x8026849C;
                }
            }
            0x8026849C => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3A), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802684B4;
                } else {
                    cur_pc = 0x802684A8;
                }
            }
            0x802684A8 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                cur_pc = 0x802684B4;
            }
            0x802684B4 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802684D4; return;
                } else {
                    cur_pc = 0x802684C0;
                }
            }
            0x802684C0 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[14];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80268470; return; }
                    cur_pc = 0x80268470;
                } else {
                    n.cycles = cyc; n.pc = 0x802684D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802684d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802684D4 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268630; return;
                } else {
                    cur_pc = 0x802684E0;
                }
            }
            0x802684E0 => {
                cyc += 25;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[24] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[5] = n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80268544u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x80268544 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802685B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026854C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026854c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026854C => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[13] = n.r16((n.r[14] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[8] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[9] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[5] = n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802685B0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x802685B0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268630; return;
                } else {
                    cur_pc = 0x802685B8;
                }
            }
            0x802685B8 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802685ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802685ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802685EC => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[1] = if (n.r[16] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80268630;
                } else {
                    cur_pc = 0x8026861C;
                }
            }
            0x8026861C => {
                cyc += 6;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[8] as u8);
                n.w8((n.r[1] as u32).wrapping_add(0x49ED), n.r[14] as u8);
                cur_pc = 0x80268630;
            }
            0x80268630 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80268650;
                } else {
                    cur_pc = 0x80268644;
                }
            }
            0x80268644 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268428; return;
                } else {
                    cur_pc = 0x80268650;
                }
            }
            0x80268650 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80268664 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4750), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x80268670;
            }
            0x80268670 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4740), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80268678; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268678 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4740)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x3C24)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[4];
                if b_taken {
                    cur_pc = 0x802686B0;
                } else {
                    cur_pc = 0x802686A0;
                }
            }
            0x802686A0 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4750), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x802686C4;
                } else {
                    cur_pc = 0x802686B0;
                }
            }
            0x802686B0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x4740)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4740), n.r[9] as u8);
                cur_pc = 0x802686C4;
            }
            0x802686C4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x4740)) as u64;
                n.r[1] = if (n.r[10] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802686E8;
                } else {
                    cur_pc = 0x802686D8;
                }
            }
            0x802686D8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80268678; return; }
                    cur_pc = 0x80268678;
                } else {
                    cur_pc = 0x802686E8;
                }
            }
            0x802686E8 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802688BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802686F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802686f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802686F8 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x4740)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x3C28));
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_s(7, 6, 4, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_swc1(6, n.r[15] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.fpu_d(2, 18, 10, 16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[24] as u32).wrapping_add(0x4));
                n.cycles = cyc; n.pc = 0x80268778; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268778(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268778 => {
                cyc += 33;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.r[1] = 0x40080000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.fpu_s(7, 8, 6, 0);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[25] as u32).wrapping_add(0x8));
                n.fpu_swc1(10, (n.r[8] as u32).wrapping_add(0xC));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_s(33, 4, 18, 0);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(32, 8, 6, 0);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[9] as u32).wrapping_add(0x10));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(8, 0u32);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 18, 10, 0);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_d(1, 4, 18, 16);
                n.r[1] = 0x40000000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_mtc1(4, 0u32);
                n.cycles = cyc; n.pc = 0x802687F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802687f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802687F8 => {
                cyc += 33;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[10] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[11] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[12] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 18, 0);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x40080000u64;
                n.fpu_d(32, 8, 6, 0);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[13] as u32).wrapping_add(0x20));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 10, 0);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.fpu_d(2, 4, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0x1u64;
                n.fpu_d(1, 8, 6, 4);
                n.cycles = cyc; n.pc = 0x80268878; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268878 => {
                cyc += 18;
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[14] as u32).wrapping_add(0x24));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(10, 0u32);
                n.fpu_swc1(18, (n.r[15] as u32).wrapping_add(0x28));
                n.fpu_swc1(16, (n.r[24] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(6, (n.r[25] as u32).wrapping_add(0x30));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_s(7, 8, 4, 0);
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x34));
                n.fpu_swc1(10, (n.r[9] as u32).wrapping_add(0x38));
                n.fpu_swc1(18, (n.r[10] as u32).wrapping_add(0x3C));
                n.w32((n.r[1] as u32).wrapping_sub(0x46F8), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46F4), n.r[11] as u8);
                cur_pc = 0x802688BC;
            }
            0x802688BC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802688C4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4750)) as u64;
                cur_pc = 0x802688CC;
            }
            0x802688CC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268D74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802688DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802688dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802688DC => {
                cyc += 21;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x46F4)) as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[24] as u8);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x46F4)) as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1), n.r[8] as u8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x46F4)) as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x2), n.r[11] as u8);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x46F4)) as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x3), n.r[14] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                cur_pc = 0x8026892C;
            }
            0x8026892C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2B), 0u64 as u8);
                cur_pc = 0x80268934;
            }
            0x80268934 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3C48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026897C; return;
                } else {
                    cur_pc = 0x80268958;
                }
            }
            0x80268958 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x48)) as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026897C; return;
                } else {
                    cur_pc = 0x80268970;
                }
            }
            0x80268970 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2B), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268988; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026897C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026897c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026897C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                cur_pc = 0x80268988;
            }
            0x80268988 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (90i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802689A4;
                } else {
                    cur_pc = 0x80268998;
                }
            }
            0x80268998 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268934; return;
                } else {
                    cur_pc = 0x802689A4;
                }
            }
            0x802689A4 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802689D0;
                } else {
                    cur_pc = 0x802689B0;
                }
            }
            0x802689B0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF9864)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF985C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9830)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802689D0u64;
                n.r[7] = 0xB5u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802689D0 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x4C), n.r[12] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026892C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802689F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802689f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802689F4 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x46F8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x66D8));
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.fpu_w(32, 6, 4);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x3C48)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 16, 8, 10);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_s(2, 6, 4, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x3)) as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[9] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268A74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268a74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268A74 => {
                cyc += 20;
                n.r[8] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 8);
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 8, 8);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_w(32, 16, 16);
                n.r[7] = n.fpu_mfc1(8);
                n.fpu_w(32, 14, 10);
                n.r[6] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80268AC4u64;
                n.cycles = cyc; n.pc = 0x80268D84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268ac4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268AC4 => {
                cyc += 33;
                n.fpu_s(13, 10, 0, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.fpu_mfc1(10);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3C48)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x40));
                n.w32((n.r[1] as u32).wrapping_sub(0x474C), n.r[14] as u32);
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x1)) as u64;
                n.r[25] = n.r8(n.r[15] as u32) as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x44));
                n.r[13] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.r[24] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_mtc1(8, n.r[24] as u32);
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 16);
                n.r[13] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268B44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268b44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268B44 => {
                cyc += 13;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_w(32, 4, 4);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 18, 18);
                n.r[7] = n.fpu_mfc1(4);
                n.fpu_w(32, 14, 8);
                n.r[6] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80268B78u64;
                n.cycles = cyc; n.pc = 0x80268D84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268b78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268B78 => {
                cyc += 33;
                n.fpu_s(13, 8, 0, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.fpu_mfc1(8);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x3C48)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x40));
                n.w32((n.r[1] as u32).wrapping_sub(0x4748), n.r[9] as u32);
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = n.r8(n.r[13] as u32) as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x44));
                n.r[12] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[24] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 18);
                n.r[12] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268BF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268bf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268BF8 => {
                cyc += 13;
                n.fpu_mtc1(10, n.r[24] as u32);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_w(32, 10, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 6, 6);
                n.r[7] = n.fpu_mfc1(10);
                n.fpu_w(32, 14, 4);
                n.r[6] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80268C2Cu64;
                n.cycles = cyc; n.pc = 0x80268D84; return;
            }
            0x80268C2C => {
                cyc += 7;
                n.fpu_s(13, 4, 0, 0);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.fpu_mfc1(4);
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4744), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268D44; return;
                } else {
                    cur_pc = 0x80268C48;
                }
            }
            0x80268C48 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268D44; return;
                } else {
                    cur_pc = 0x80268C58;
                }
            }
            0x80268C58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80268C60u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80268C60 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268D44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268C68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268c68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268C68 => {
                cyc += 23;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x3C48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0xC)) as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0xC)) as u64;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x44));
                n.r[15] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[10] = n.r8((n.r[11] as u32).wrapping_add(0xC)) as u64;
                n.fpu_mtc1(18, n.r[10] as u32);
                n.fpu_s(2, 8, 10, 16);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 4, 18);
                if b_taken {
                    cur_pc = 0x80268CD4;
                } else {
                    cur_pc = 0x80268CC4;
                }
            }
            0x80268CC4 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 6);
                cur_pc = 0x80268CD4;
            }
            0x80268CD4 => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x4740)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.fpu_s(0, 10, 8, 4);
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x3C2C)) as u64;
                n.fpu_mtc1(16, n.r[13] as u32);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 18, 16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268D14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268D04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268d04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268D04 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 6);
                cur_pc = 0x80268D14;
            }
            0x80268D14 => {
                cyc += 13;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x46F8)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 18, 10);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 16, 4);
                n.fpu_s(0, 6, 16, 8);
                n.fpu_s(13, 18, 6, 0);
                n.r[25] = n.fpu_mfc1(18);
                n.w32((n.r[1] as u32).wrapping_sub(0x46F8), n.r[25] as u32);
                cur_pc = 0x80268D44;
            }
            0x80268D44 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x46F8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (1000i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80268D74;
                } else {
                    cur_pc = 0x80268D58;
                }
            }
            0x80268D58 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46F4)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x46F8), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46F4), n.r[11] as u8);
                cur_pc = 0x80268D74;
            }
            0x80268D74 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268d84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268D84 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB8C8)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[14] as u32);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x10));
                n.fpu_lwc1(18, (n.r[14] as u32).wrapping_add(0x20));
                n.fpu_s(2, 6, 4, 12);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(2, 10, 8, 14);
                n.fpu_s(0, 16, 6, 10);
                n.fpu_s(2, 8, 18, 4);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x30));
                n.fpu_s(0, 6, 16, 8);
                n.fpu_s(2, 16, 10, 18);
                n.fpu_s(0, 8, 16, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[24] = n.fpu_mfc1(10);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x14));
                n.fpu_s(2, 6, 16, 12);
                n.fpu_s(2, 10, 8, 14);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x24));
                n.fpu_s(0, 16, 6, 10);
                n.fpu_s(2, 6, 8, 4);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x34));
                n.fpu_s(0, 10, 16, 6);
                n.cycles = cyc; n.pc = 0x80268E04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268e04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268E04 => {
                cyc += 33;
                n.fpu_s(2, 16, 8, 18);
                n.fpu_s(0, 6, 16, 10);
                n.fpu_s(13, 8, 6, 0);
                n.r[8] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x8));
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x18));
                n.fpu_s(2, 10, 16, 12);
                n.fpu_s(2, 8, 6, 14);
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x28));
                n.fpu_s(0, 16, 10, 8);
                n.fpu_s(2, 10, 6, 4);
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x38));
                n.fpu_s(0, 8, 16, 10);
                n.fpu_s(2, 16, 6, 18);
                n.fpu_s(0, 10, 16, 8);
                n.fpu_s(13, 6, 10, 0);
                n.r[10] = n.fpu_mfc1(6);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0xC));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 8, 16, 12);
                n.fpu_s(2, 6, 10, 14);
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x2C));
                n.fpu_s(0, 16, 8, 6);
                n.fpu_s(2, 8, 10, 4);
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x3C));
                n.fpu_s(2, 4, 10, 18);
                n.cycles = cyc; n.pc = 0x80268E84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268e84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268E84 => {
                cyc += 25;
                n.fpu_mtc1(10, n.r[24] as u32);
                n.fpu_s(0, 6, 16, 8);
                n.fpu_w(32, 18, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(0, 16, 4, 6);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(13, 8, 16, 0);
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_s(2, 6, 18, 4);
                n.r[12] = n.fpu_mfc1(8);
                n.w32(n.r[29] as u32, n.r[12] as u32);
                n.fpu_w(32, 8, 16);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_s(2, 18, 10, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_s(0, 4, 6, 18);
                n.fpu_s(2, 6, 8, 10);
                n.fpu_w(32, 8, 16);
                n.fpu_s(0, 18, 4, 6);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(0, 0, 18, 8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80268EE8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80268EF0;
            }
            0x80268EF0 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x41E8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268F2C; return;
                } else {
                    cur_pc = 0x80268F18;
                }
            }
            0x80268F18 => {
                cyc += 5;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x5)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328B), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268F4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268F2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268f2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268F2C => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80268EF0; return;
                } else {
                    cur_pc = 0x80268F48;
                }
            }
            0x80268F48 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80268F4C;
            }
            0x80268F4C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80268F54 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                cur_pc = 0x80268F5C;
            }
            0x80268F5C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80268F84;
                } else {
                    cur_pc = 0x80268F70;
                }
            }
            0x80268F70 => {
                cyc += 3;
                n.r[1] = 0x800u64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x80268F84;
                } else {
                    cur_pc = 0x80268F7C;
                }
            }
            0x80268F7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469A), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80268F90;
                } else {
                    cur_pc = 0x80268F84;
                }
            }
            0x80268F84 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469A), n.r[24] as u8);
                cur_pc = 0x80268F90;
            }
            0x80268F90 => {
                cyc += 5;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46AB), 0u64 as u8);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268FA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80268fa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80268FA4 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x41E8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[13];
                if b_taken {
                    cur_pc = 0x80268FF8;
                } else {
                    cur_pc = 0x80268FD8;
                }
            }
            0x80268FD8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x469A)) as u64;
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x80268FF8;
                } else {
                    cur_pc = 0x80268FEC;
                }
            }
            0x80268FEC => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x8026900C;
                } else {
                    cur_pc = 0x80268FF8;
                }
            }
            0x80268FF8 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46AB), n.r[8] as u8);
                cur_pc = 0x8026900C;
            }
            0x8026900C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80268FA4; return; }
                    cur_pc = 0x80268FA4;
                } else {
                    n.cycles = cyc; n.pc = 0x80269018; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269018(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269018 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x41F0));
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_s(7, 6, 4, 0);
                n.fpu_swc1(4, n.r[29] as u32);
                n.fpu_swc1(6, n.r[13] as u32);
                n.fpu_lwc1(8, n.r[29] as u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.fpu_d(2, 18, 10, 16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[11] as u32).wrapping_add(0x4));
                n.cycles = cyc; n.pc = 0x80269098; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269098(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269098 => {
                cyc += 33;
                n.fpu_lwc1(6, n.r[29] as u32);
                n.r[1] = 0x40080000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.fpu_s(7, 8, 6, 0);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[14] as u32).wrapping_add(0x8));
                n.fpu_swc1(10, (n.r[15] as u32).wrapping_add(0xC));
                n.fpu_lwc1(18, n.r[29] as u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_s(33, 4, 18, 0);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(32, 8, 6, 0);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[24] as u32).wrapping_add(0x10));
                n.fpu_lwc1(10, n.r[29] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 18, 10, 0);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_d(1, 4, 18, 16);
                n.r[1] = 0x40000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_mtc1(4, 0u32);
                n.cycles = cyc; n.pc = 0x80269118; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269118(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269118 => {
                cyc += 33;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[25] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[9] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(18, n.r[29] as u32);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 18, 0);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x40080000u64;
                n.fpu_d(32, 8, 6, 0);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[10] as u32).wrapping_add(0x20));
                n.fpu_lwc1(10, n.r[29] as u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 10, 0);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.fpu_d(2, 4, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.cycles = cyc; n.pc = 0x80269198; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269198(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269198 => {
                cyc += 33;
                n.fpu_d(1, 8, 6, 4);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[12] as u32).wrapping_add(0x24));
                n.fpu_lwc1(18, n.r[29] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_swc1(18, (n.r[13] as u32).wrapping_add(0x28));
                n.fpu_swc1(16, (n.r[11] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, n.r[29] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[13] = 0x1u64;
                n.fpu_swc1(6, (n.r[14] as u32).wrapping_add(0x30));
                n.fpu_lwc1(4, n.r[29] as u32);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB958)) as i32 as i64 as u64;
                n.fpu_s(7, 8, 4, 0);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(8, (n.r[15] as u32).wrapping_add(0x34));
                n.fpu_swc1(10, (n.r[24] as u32).wrapping_add(0x38));
                n.fpu_swc1(18, (n.r[25] as u32).wrapping_add(0x3C));
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB958)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x41F4)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB958)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x32A0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80269218; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269218(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269218 => {
                cyc += 16;
                n.w32((n.r[1] as u32).wrapping_sub(0x46B0), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46AC), n.r[13] as u8);
                n.w8(n.r[11] as u32, 0u64 as u8);
                n.w8((n.r[14] as u32).wrapping_add(0x1), 0u64 as u8);
                n.w8((n.r[15] as u32).wrapping_add(0x2), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB958)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x3), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46A4), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469B), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80269258 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46AC)) as u64;
                n.cycles = cyc; n.pc = 0x80269260; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269260 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB960)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[15] as u8);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x46AC)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB960)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1), n.r[25] as u8);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x46AC)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB960)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x2), n.r[10] as u8);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x46AC)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB960)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x3), n.r[13] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                cur_pc = 0x802692C4;
            }
            0x802692C4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x3B), 0u64 as u8);
                cur_pc = 0x802692CC;
            }
            0x802692CC => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                cur_pc = 0x802692D8;
            }
            0x802692D8 => {
                cyc += 3;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802692E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802692e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802692E0 => {
                cyc += 7;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x8026934C;
                } else {
                    cur_pc = 0x802692FC;
                }
            }
            0x802692FC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x469A)) as u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    cur_pc = 0x8026934C;
                } else {
                    cur_pc = 0x80269310;
                }
            }
            0x80269310 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x5)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46A0)) as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x8026934C;
                } else {
                    cur_pc = 0x8026932C;
                }
            }
            0x8026932C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x46A4)) as u64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x13)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x8026934C;
                } else {
                    cur_pc = 0x80269340;
                }
            }
            0x80269340 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80269358;
                } else {
                    cur_pc = 0x8026934C;
                }
            }
            0x8026934C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                cur_pc = 0x80269358;
            }
            0x80269358 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (49i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80269374;
                } else {
                    cur_pc = 0x80269368;
                }
            }
            0x80269368 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802692CC; return;
                } else {
                    cur_pc = 0x80269374;
                }
            }
            0x80269374 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269434; return;
                } else {
                    cur_pc = 0x80269380;
                }
            }
            0x80269380 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269434; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269388; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269388(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269388 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x8026940C;
                } else {
                    cur_pc = 0x802693B8;
                }
            }
            0x802693B8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x469A)) as u64;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    cur_pc = 0x8026940C;
                } else {
                    cur_pc = 0x802693CC;
                }
            }
            0x802693CC => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x5)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46A0)) as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x8026940C;
                } else {
                    cur_pc = 0x802693E8;
                }
            }
            0x802693E8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x46A8)) as u64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x13)) as u64;
                let b_taken = n.r[8] != n.r[24];
                if b_taken {
                    cur_pc = 0x8026940C;
                } else {
                    cur_pc = 0x80269400;
                }
            }
            0x80269400 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80269418;
                } else {
                    cur_pc = 0x8026940C;
                }
            }
            0x8026940C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                cur_pc = 0x80269418;
            }
            0x80269418 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (49i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269434; return;
                } else {
                    cur_pc = 0x80269428;
                }
            }
            0x80269428 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80269388; return; }
                    cur_pc = 0x80269388;
                } else {
                    n.cycles = cyc; n.pc = 0x80269434; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269434(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269434 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80269460;
                } else {
                    cur_pc = 0x80269440;
                }
            }
            0x80269440 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF98A4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF989C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9870)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80269460u64;
                n.r[7] = 0x183u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80269460 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x64), n.r[13] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802692C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269484; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269484(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269484 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x46B0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x66D0));
                n.fpu_mtc1(4, n.r[10] as u32);
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.fpu_w(32, 6, 4);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 16, 8, 10);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_s(2, 6, 4, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 10, 0);
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80269504; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269504(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269504 => {
                cyc += 28;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_w(32, 4, 16);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[25] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x3)) as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_w(32, 16, 8);
                n.r[31] = 0xFFFFFFFF80269574u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x48));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80269574 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x50));
                n.r[31] = 0xFFFFFFFF80269580u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80269580 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[31] = 0xFFFFFFFF8026958Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x8026958C => {
                cyc += 11;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x50));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF802695B8u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802695b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802695B8 => {
                cyc += 33;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x44));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x66C8));
                n.fpu_s(33, 16, 8, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 4, 16, 10);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x66C0));
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_d(2, 6, 4, 18);
                n.fpu_d(13, 8, 6, 0);
                n.r[14] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_sub(0x3296), n.r[14] as u16);
                n.r[25] = n.r8(n.r[13] as u32) as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 10, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 10, 0);
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80269638; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269638(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269638 => {
                cyc += 28;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_w(32, 18, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x50));
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x3)) as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[14] as u32);
                n.fpu_w(32, 4, 16);
                n.r[31] = 0xFFFFFFFF802696A8u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x48));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802696A8 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x50));
                n.r[31] = 0xFFFFFFFF802696B4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802696B4 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[31] = 0xFFFFFFFF802696C0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802696C0 => {
                cyc += 11;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x50));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF802696ECu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802696ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802696EC => {
                cyc += 33;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x40));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x66B8));
                n.fpu_s(33, 4, 16, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 18, 4, 10);
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x66B0));
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.fpu_d(2, 8, 18, 6);
                n.fpu_d(13, 16, 8, 0);
                n.r[11] = n.fpu_mfc1(16);
                n.w16((n.r[1] as u32).wrapping_sub(0x3294), n.r[11] as u16);
                n.r[15] = n.r8(n.r[24] as u32) as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[8] as u32);
                n.fpu_w(32, 10, 4);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 10, 0);
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026976C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026976c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026976C => {
                cyc += 28;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[8] as u32);
                n.fpu_w(32, 16, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_w(32, 18, 4);
                n.r[31] = 0xFFFFFFFF802697DCu64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x48));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802697DC => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x50));
                n.r[31] = 0xFFFFFFFF802697E8u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802697E8 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[31] = 0xFFFFFFFF802697F4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x802697F4 => {
                cyc += 11;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x50));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF80269820u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269820(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269820 => {
                cyc += 33;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x66A8));
                n.fpu_s(33, 18, 4, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 6, 18, 10);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x66A0));
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.fpu_d(2, 16, 6, 8);
                n.fpu_d(13, 4, 16, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x60));
                n.r[13] = n.fpu_mfc1(4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.w16((n.r[1] as u32).wrapping_sub(0x3292), n.r[13] as u16);
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = n.r8(n.r[10] as u32) as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.cycles = cyc; n.pc = 0x802698A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802698a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802698A0 => {
                cyc += 30;
                n.r[25] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[24] as u32);
                n.fpu_mtc1(18, n.r[25] as u32);
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 18);
                n.r[15] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_w(32, 8, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 6, 6);
                n.r[7] = n.fpu_mfc1(8);
                n.fpu_w(32, 14, 10);
                n.r[6] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80269918u64;
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269918(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269918 => {
                cyc += 33;
                n.fpu_s(13, 10, 0, 0);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.fpu_mfc1(10);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.w32((n.r[1] as u32).wrapping_sub(0x32B8), n.r[11] as u32);
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x1)) as u64;
                n.r[10] = n.r8(n.r[15] as u32) as u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x60));
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_mtc1(6, n.r[14] as u32);
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80269998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269998(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269998 => {
                cyc += 21;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 6);
                n.r[25] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_mtc1(16, n.r[25] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_w(32, 4, 4);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 16, 16);
                n.r[7] = n.fpu_mfc1(4);
                n.fpu_w(32, 14, 8);
                n.r[6] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF802699ECu64;
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802699ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802699EC => {
                cyc += 33;
                n.fpu_s(13, 8, 0, 0);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.fpu_mfc1(8);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x5C));
                n.w32((n.r[1] as u32).wrapping_sub(0x32B4), n.r[9] as u32);
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = n.r8(n.r[25] as u32) as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x3)) as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80269A6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269a6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269A6C => {
                cyc += 21;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 16);
                n.r[14] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_w(32, 10, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 18, 18);
                n.r[7] = n.fpu_mfc1(10);
                n.fpu_w(32, 14, 4);
                n.r[6] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80269AC0u64;
                n.cycles = cyc; n.pc = 0x8026A184; return;
            }
            0x80269AC0 => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46AB)) as u64;
                n.fpu_s(13, 4, 0, 0);
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(4);
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x41F6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x32B0), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269B18; return;
                } else {
                    cur_pc = 0x80269AFC;
                }
            }
            0x80269AFC => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269B18; return;
                } else {
                    cur_pc = 0x80269B14;
                }
            }
            0x80269B14 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x32B4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80269B18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269b18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269B18 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D7)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3290), 0u64 as u8);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269C44; return;
                } else {
                    cur_pc = 0x80269B30;
                }
            }
            0x80269B30 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269C44; return;
                } else {
                    cur_pc = 0x80269B40;
                }
            }
            0x80269B40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80269B48u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80269B48 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269C44; return;
                } else {
                    cur_pc = 0x80269B50;
                }
            }
            0x80269B50 => {
                cyc += 29;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4224)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x12)) as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x12)) as u64;
                n.r[24] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x60));
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 18);
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_s(2, 8, 10, 6);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 4, 16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269BD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269BC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269bc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269BC4 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 18);
                cur_pc = 0x80269BD4;
            }
            0x80269BD4 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.fpu_s(0, 10, 8, 4);
                n.r[9] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x41F8)) as u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 16, 6);
                if b_taken {
                    cur_pc = 0x80269C14;
                } else {
                    cur_pc = 0x80269C04;
                }
            }
            0x80269C04 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                cur_pc = 0x80269C14;
            }
            0x80269C14 => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x46B0)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 16, 10);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_s(0, 18, 6, 8);
                n.fpu_s(13, 16, 18, 0);
                n.r[24] = n.fpu_mfc1(16);
                n.w32((n.r[1] as u32).wrapping_sub(0x46B0), n.r[24] as u32);
                cur_pc = 0x80269C44;
            }
            0x80269C44 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x46B0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (1000i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269C58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269c58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269C58 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x46AC)) as u64;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x46A4)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x46B0), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46AC), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80269C9C;
                } else {
                    cur_pc = 0x80269C80;
                }
            }
            0x80269C80 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80269CC4;
                } else {
                    cur_pc = 0x80269C8C;
                }
            }
            0x80269C8C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269CEC; return;
                } else {
                    cur_pc = 0x80269C94;
                }
            }
            0x80269C94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269D10; return;
                } else {
                    cur_pc = 0x80269C9C;
                }
            }
            0x80269C9C => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x41F9)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3A), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269D10; return;
                } else {
                    cur_pc = 0x80269CC4;
                }
            }
            0x80269CC4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x41FA)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3A), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269D10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269CEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269cec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269CEC => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x46AB)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x41FB)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3A), n.r[14] as u8);
                cur_pc = 0x80269D10;
            }
            0x80269D10 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x46AC)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269DA8; return;
                } else {
                    cur_pc = 0x80269D28;
                }
            }
            0x80269D28 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x46A4)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80269D48;
                } else {
                    cur_pc = 0x80269D38;
                }
            }
            0x80269D38 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269D90; return;
                } else {
                    cur_pc = 0x80269D40;
                }
            }
            0x80269D40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269DA8; return;
                } else {
                    cur_pc = 0x80269D48;
                }
            }
            0x80269D48 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x328B)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80269D74;
                } else {
                    cur_pc = 0x80269D5C;
                }
            }
            0x80269D5C => {
                cyc += 4;
                n.r[4] = 0x2000u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80269D6Cu64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x80269D6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269DA8; return;
                } else {
                    cur_pc = 0x80269D74;
                }
            }
            0x80269D74 => {
                cyc += 7;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269DA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269D90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269d90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269D90 => {
                cyc += 7;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[13] as u8);
                cur_pc = 0x80269DA8;
            }
            0x80269DA8 => {
                cyc += 11;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4238)) as u64;
                n.r[1] = if n.r[15] < 0xEu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269DD4;
                }
            }
            0x80269DD4 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x6698)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80269DEC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80269E10;
                } else {
                    cur_pc = 0x80269E00;
                }
            }
            0x80269E00 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46A4), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269E10;
                }
            }
            0x80269E10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80269E18u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80269E18 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x146E)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1588)) as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80269E4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269E34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269e34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269E34 => {
                cyc += 7;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469C), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x46A4), n.r[13] as u8);
                cur_pc = 0x80269E4C;
            }
            0x80269E4C => {
                cyc += 7;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x469B), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A84), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269E68;
                }
            }
            0x80269E68 => {
                cyc += 11;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4238)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3290), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269E94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269e94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269E94 => {
                cyc += 21;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF98B0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A4), n.r[9] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3AF4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4A8), n.r[12] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = 0xDAu64;
                n.w16((n.r[25] as u32).wrapping_add(0x296), n.r[24] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80269EF0;
                } else {
                    cur_pc = 0x80269EE8;
                }
            }
            0x80269EE8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269EF0;
                }
            }
            0x80269EF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80269EF8u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80269EF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269F00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269f00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269F00 => {
                cyc += 21;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF98C4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A4), n.r[9] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3B00)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4A8), n.r[12] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = 0x77u64;
                n.w16((n.r[25] as u32).wrapping_add(0x296), n.r[24] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80269F5C;
                } else {
                    cur_pc = 0x80269F54;
                }
            }
            0x80269F54 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269F5C;
                }
            }
            0x80269F5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80269F64u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80269F64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269F6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269f6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269F6C => {
                cyc += 21;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF98D8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A4), n.r[9] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3B10)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4A8), n.r[12] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = 0xD7u64;
                n.w16((n.r[25] as u32).wrapping_add(0x296), n.r[24] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80269FC8;
                } else {
                    cur_pc = 0x80269FC0;
                }
            }
            0x80269FC0 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x80269FC8;
                }
            }
            0x80269FC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80269FD0u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80269FD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80269FD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80269fd8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80269FD8 => {
                cyc += 21;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF98EC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A4), n.r[9] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3B24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4A8), n.r[12] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = 0x82u64;
                n.w16((n.r[25] as u32).wrapping_add(0x296), n.r[24] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A034; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026A02C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

