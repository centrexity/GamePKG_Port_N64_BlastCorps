// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80292F38 {
            if v_pc < 0x802927BC {
                if v_pc < 0x80292398 {
                    if v_pc < 0x8029219C {
                        if v_pc >= 0x8029200C && v_pc <= 0x8029208C { f_8029200c(n); }
                        else                         if v_pc >= 0x8029209C && v_pc <= 0x802920DC { f_8029209c(n); }
                        else                         if v_pc >= 0x80292134 && v_pc <= 0x80292168 { f_80292134(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029219C && v_pc <= 0x80292240 { f_8029219c(n); }
                        else                         if v_pc >= 0x80292248 && v_pc <= 0x802922E0 { f_80292248(n); }
                        else                         if v_pc >= 0x802922E8 && v_pc <= 0x80292310 { f_802922e8(n); }
                        else                         if v_pc >= 0x80292318 && v_pc <= 0x80292318 { f_80292318(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80292554 {
                        if v_pc >= 0x80292398 && v_pc <= 0x80292398 { f_80292398(n); }
                        else                         if v_pc >= 0x80292418 && v_pc <= 0x80292418 { f_80292418(n); }
                        else                         if v_pc >= 0x80292498 && v_pc <= 0x80292498 { f_80292498(n); }
                        else                         if v_pc >= 0x802924D4 && v_pc <= 0x802924D4 { f_802924d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80292554 && v_pc <= 0x802925F4 { f_80292554(n); }
                        else                         if v_pc >= 0x80292600 && v_pc <= 0x80292698 { f_80292600(n); }
                        else                         if v_pc >= 0x802926AC && v_pc <= 0x80292720 { f_802926ac(n); }
                        else                         if v_pc >= 0x80292734 && v_pc <= 0x802927A8 { f_80292734(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80292B84 {
                    if v_pc < 0x8029292C {
                        if v_pc >= 0x802927BC && v_pc <= 0x80292830 { f_802927bc(n); }
                        else                         if v_pc >= 0x80292854 && v_pc <= 0x8029287C { f_80292854(n); }
                        else                         if v_pc >= 0x802928AC && v_pc <= 0x802928AC { f_802928ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029292C && v_pc <= 0x802929B8 { f_8029292c(n); }
                        else                         if v_pc >= 0x802929C0 && v_pc <= 0x80292A58 { f_802929c0(n); }
                        else                         if v_pc >= 0x80292A60 && v_pc <= 0x80292AF4 { f_80292a60(n); }
                        else                         if v_pc >= 0x80292B00 && v_pc <= 0x80292B74 { f_80292b00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80292D88 {
                        if v_pc >= 0x80292B84 && v_pc <= 0x80292C04 { f_80292b84(n); }
                        else                         if v_pc >= 0x80292C0C && v_pc <= 0x80292C70 { f_80292c0c(n); }
                        else                         if v_pc >= 0x80292C78 && v_pc <= 0x80292CD4 { f_80292c78(n); }
                        else                         if v_pc >= 0x80292CF0 && v_pc <= 0x80292D80 { f_80292cf0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80292D88 && v_pc <= 0x80292DCC { f_80292d88(n); }
                        else                         if v_pc >= 0x80292DDC && v_pc <= 0x80292E5C { f_80292ddc(n); }
                        else                         if v_pc >= 0x80292E7C && v_pc <= 0x80292EA8 { f_80292e7c(n); }
                        else                         if v_pc >= 0x80292EB8 && v_pc <= 0x80292EB8 { f_80292eb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802937EC {
                if v_pc < 0x8029331C {
                    if v_pc < 0x802930CC {
                        if v_pc >= 0x80292F38 && v_pc <= 0x80292F38 { f_80292f38(n); }
                        else                         if v_pc >= 0x80292FB8 && v_pc <= 0x80293034 { f_80292fb8(n); }
                        else                         if v_pc >= 0x8029304C && v_pc <= 0x802930B8 { f_8029304c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802930CC && v_pc <= 0x80293138 { f_802930cc(n); }
                        else                         if v_pc >= 0x8029314C && v_pc <= 0x802931DC { f_8029314c(n); }
                        else                         if v_pc >= 0x802931F8 && v_pc <= 0x802931F8 { f_802931f8(n); }
                        else                         if v_pc >= 0x80293278 && v_pc <= 0x802932F8 { f_80293278(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029357C {
                        if v_pc >= 0x8029331C && v_pc <= 0x8029335C { f_8029331c(n); }
                        else                         if v_pc >= 0x802933A0 && v_pc <= 0x8029343C { f_802933a0(n); }
                        else                         if v_pc >= 0x80293444 && v_pc <= 0x802934F0 { f_80293444(n); }
                        else                         if v_pc >= 0x802934F8 && v_pc <= 0x80293578 { f_802934f8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029357C && v_pc <= 0x802935E8 { f_8029357c(n); }
                        else                         if v_pc >= 0x802935F4 && v_pc <= 0x80293664 { f_802935f4(n); }
                        else                         if v_pc >= 0x80293694 && v_pc <= 0x8029373C { f_80293694(n); }
                        else                         if v_pc >= 0x80293744 && v_pc <= 0x802937D4 { f_80293744(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80293BE0 {
                    if v_pc < 0x80293984 {
                        if v_pc >= 0x802937EC && v_pc <= 0x80293868 { f_802937ec(n); }
                        else                         if v_pc >= 0x80293874 && v_pc <= 0x80293910 { f_80293874(n); }
                        else                         if v_pc >= 0x80293918 && v_pc <= 0x80293978 { f_80293918(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80293984 && v_pc <= 0x80293A14 { f_80293984(n); }
                        else                         if v_pc >= 0x80293A20 && v_pc <= 0x80293AA0 { f_80293a20(n); }
                        else                         if v_pc >= 0x80293AAC && v_pc <= 0x80293B38 { f_80293aac(n); }
                        else                         if v_pc >= 0x80293B48 && v_pc <= 0x80293BD0 { f_80293b48(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80293E10 {
                        if v_pc >= 0x80293BE0 && v_pc <= 0x80293C58 { f_80293be0(n); }
                        else                         if v_pc >= 0x80293C6C && v_pc <= 0x80293CC8 { f_80293c6c(n); }
                        else                         if v_pc >= 0x80293D04 && v_pc <= 0x80293D3C { f_80293d04(n); }
                        else                         if v_pc >= 0x80293D74 && v_pc <= 0x80293E04 { f_80293d74(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80293E10 && v_pc <= 0x80293E6C { f_80293e10(n); }
                        else                         if v_pc >= 0x80293E9C && v_pc <= 0x80293F3C { f_80293e9c(n); }
                        else                         if v_pc >= 0x80293F44 && v_pc <= 0x80293FB8 { f_80293f44(n); }
                        else                         if v_pc >= 0x80293FF8 && v_pc <= 0x80293FF8 { f_80293ff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8029200C || nxt > 0x80293FF8 { return; }
    }
}

pub fn f_8029200c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029200C => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292038u64;
                n.r[6] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            0x80292038 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AAC), n.r[2] as u32);
                cur_pc = 0x80292054;
            }
            0x80292054 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[1] = if (n.r[9] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291FC8; return;
                } else {
                    cur_pc = 0x80292074;
                }
            }
            0x80292074 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80292084 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                cur_pc = 0x8029208C;
            }
            0x8029208C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802920D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029209C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029209c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029209C => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A87), 0u64 as u8);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029209C; return; }
                    cur_pc = 0x8029209C;
                } else {
                    cur_pc = 0x802920D4;
                }
            }
            0x802920D4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802920DC => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                let b_taken = (n.r[12] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292224; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80292134; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292134(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292134 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292204; return;
                } else {
                    cur_pc = 0x8029215C;
                }
            }
            0x8029215C => {
                cyc += 3;
                n.r[8] = n.r8((n.r[24] as u32).wrapping_add(0x29)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292204; return;
                } else {
                    cur_pc = 0x80292168;
                }
            }
            0x80292168 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[7] = n.r[9];
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029219Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029219c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029219C => {
                cyc += 23;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2174)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80292204;
                } else {
                    cur_pc = 0x802921F8;
                }
            }
            0x802921F8 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[13] as u8);
                cur_pc = 0x80292204;
            }
            0x80292204 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292134; return;
                } else {
                    cur_pc = 0x80292224;
                }
            }
            0x80292224 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80292240 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80292248; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292248(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292248 => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3678), 0u64 as u8);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80292248; return; }
                    cur_pc = 0x80292248;
                } else {
                    cur_pc = 0x80292280;
                }
            }
            0x80292280 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80292288 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2B), 0u64 as u8);
                cur_pc = 0x802922A8;
            }
            0x802922A8 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3678)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802922E0;
                } else {
                    cur_pc = 0x802922D4;
                }
            }
            0x802922D4 => {
                cyc += 3;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802922E8; return;
                } else {
                    cur_pc = 0x802922E0;
                }
            }
            0x802922E0 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2B), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x802922E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802922e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802922E8 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80292304;
                } else {
                    cur_pc = 0x802922F4;
                }
            }
            0x802922F4 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802922A8; return;
                } else {
                    cur_pc = 0x80292304;
                }
            }
            0x80292304 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292318; return;
                } else {
                    cur_pc = 0x80292310;
                }
            }
            0x80292310 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292820; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80292318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292318(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292318 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3678), n.r[12] as u8);
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x52)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3688), n.r[24] as u8);
                n.r[12] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292398; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292398(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292398 => {
                cyc += 33;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3686), n.r[8] as u16);
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36A0), n.r[11] as u32);
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x369C), n.r[15] as u32);
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292418; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292418(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292418 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3698), n.r[25] as u32);
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3684), n.r[10] as u32);
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x367C), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3677), n.r[15] as u8);
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292498; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292498(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292498 => {
                cyc += 15;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 6, 4);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_w(32, 18, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF802924D4u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802DB900; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802924d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802924D4 => {
                cyc += 33;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                n.fpu_s(2, 10, 6, 8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(2, 8, 4, 6);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[24] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 16, 10, 0);
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[8] = n.fpu_mfc1(16);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_w(32, 18, 16);
                n.cycles = cyc; n.pc = 0x80292554; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292554 => {
                cyc += 30;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3690), n.r[8] as u16);
                n.r[14] = n.fpu_mfc1(10);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 18, 4);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368E), n.r[14] as u16);
                n.r[14] = n.lo;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[25] as u32);
                n.fpu_s(13, 8, 6, 0);
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(8);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.w32((n.r[1] as u32).wrapping_sub(0x3680), n.r[13] as u32);
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802925CCu64;
                n.fpu_w(32, 12, 10);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x802925CC => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292600; return;
                } else {
                    cur_pc = 0x802925F4;
                }
            }
            0x802925F4 => {
                cyc += 4;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80292600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292600(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292600 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80292684;
                } else {
                    cur_pc = 0x80292614;
                }
            }
            0x80292614 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80292684;
                } else {
                    cur_pc = 0x80292628;
                }
            }
            0x80292628 => {
                cyc += 13;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3310));
                n.fpu_w(33, 10, 8);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(2, 18, 10, 16);
                n.fpu_d(3, 8, 18, 6);
                n.fpu_d(13, 10, 8, 0);
                n.r[4] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8029265Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x8029265C => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368C), n.r[25] as u16);
                cur_pc = 0x80292684;
            }
            0x80292684 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029270C; return;
                } else {
                    cur_pc = 0x80292698;
                }
            }
            0x80292698 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029270C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802926AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802926ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802926AC => {
                cyc += 13;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3308));
                n.fpu_w(33, 4, 16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 6, 4, 18);
                n.fpu_d(3, 16, 6, 10);
                n.fpu_d(13, 4, 16, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802926E0u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x802926E0 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368C), n.r[14] as u16);
                cur_pc = 0x8029270C;
            }
            0x8029270C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292794; return;
                } else {
                    cur_pc = 0x80292720;
                }
            }
            0x80292720 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80292734; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292734(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292734 => {
                cyc += 13;
                n.r[11] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x3300));
                n.fpu_w(33, 8, 18);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(2, 10, 8, 6);
                n.fpu_d(3, 18, 10, 4);
                n.fpu_d(13, 8, 18, 0);
                n.r[4] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80292768u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80292768 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368C), n.r[25] as u16);
                cur_pc = 0x80292794;
            }
            0x80292794 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029281C; return;
                } else {
                    cur_pc = 0x802927A8;
                }
            }
            0x802927A8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029281C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802927BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802927bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802927BC => {
                cyc += 13;
                n.r[11] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x32F8));
                n.fpu_w(33, 16, 6);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(33, 8, 18, 0);
                n.fpu_d(2, 4, 16, 10);
                n.fpu_d(3, 6, 4, 8);
                n.fpu_d(13, 16, 6, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF802927F0u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x802927F0 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368C), n.r[14] as u16);
                cur_pc = 0x8029281C;
            }
            0x8029281C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x80292820;
            }
            0x80292820 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80292830 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x18F4)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x18EC)) as u64;
                n.r[25] = 0xFFFFFFFF803C0000u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x18F0)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x18EA)) as u64;
                n.cycles = cyc; n.pc = 0x80292854; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292854(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292854 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[24] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.multu(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                cur_pc = 0x8029287C;
            }
            0x8029287C => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292DB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802928AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802928ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802928AC => {
                cyc += 33;
                n.r[15] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC0280000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029292C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029292c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029292C => {
                cyc += 29;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.multu(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.fpu_w(33, 8, 6);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 4, 8);
                n.r[12] = n.lo;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_d(2, 16, 8, 10);
                n.fpu_w(33, 6, 18);
                n.fpu_d(0, 4, 16, 6);
                n.fpu_d(13, 8, 4, 0);
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x4));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (1024i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x802929A8;
                } else {
                    cur_pc = 0x802929A0;
                }
            }
            0x802929A0 => {
                cyc += 3;
                n.r[8] = 0x3FFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[8] as u16);
                cur_pc = 0x802929A8;
            }
            0x802929A8 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (-1023i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802929C0; return;
                } else {
                    cur_pc = 0x802929B8;
                }
            }
            0x802929B8 => {
                cyc += 3;
                n.r[25] = 0xFFFFFFFFFFFFFC01u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x802929C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802929c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802929C0 => {
                cyc += 24;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x368A), n.r[13] as u16);
                n.r[8] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80292A50;
                } else {
                    cur_pc = 0x80292A20;
                }
            }
            0x80292A20 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80292A50;
                } else {
                    cur_pc = 0x80292A34;
                }
            }
            0x80292A34 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x80292A50;
                } else {
                    cur_pc = 0x80292A3C;
                }
            }
            0x80292A3C => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    cur_pc = 0x80292A50;
                } else {
                    cur_pc = 0x80292A44;
                }
            }
            0x80292A44 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292A60; return;
                } else {
                    cur_pc = 0x80292A50;
                }
            }
            0x80292A50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80292A58u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292DDC; return;
            }
            0x80292A58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292DB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80292A60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292a60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292A60 => {
                cyc += 13;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292A94u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE4F0; return;
            }
            0x80292A94 => {
                cyc += 20;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3688)) as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292AE4u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x16A0)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDF94; return;
            }
            0x80292AE4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x6CD3)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292B00; return;
                } else {
                    cur_pc = 0x80292AF4;
                }
            }
            0x80292AF4 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x80292B00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292b00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292B00 => {
                cyc += 30;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[14] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u16);
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[11] = 0xCAu64;
                cur_pc = 0x80292B74;
            }
            0x80292B74 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[31] = 0xFFFFFFFF80292B84u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_sub(0x16A0)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE5BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292b84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292B84 => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r16((n.r[12] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292BDCu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x16A0)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDB70; return;
            }
            0x80292BDC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                let b_taken = n.r[10] != n.r[8];
                if b_taken {
                    cur_pc = 0x80292C04;
                } else {
                    cur_pc = 0x80292BF0;
                }
            }
            0x80292BF0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                let b_taken = n.r[25] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292C0C; return;
                } else {
                    cur_pc = 0x80292C04;
                }
            }
            0x80292C04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80292C0Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292DDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292c0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292C0C => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292C40u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            0x80292C40 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x369C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292C78; return;
                } else {
                    cur_pc = 0x80292C70;
                }
            }
            0x80292C70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80292C78u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x80292DDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292c78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292C78 => {
                cyc += 23;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[12] as u32).wrapping_add(0x5A9)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292CF0; return;
                } else {
                    cur_pc = 0x80292CD4;
                }
            }
            0x80292CD4 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[12] as u32).wrapping_add(0x5AC)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = n.r8((n.r[12] as u32).wrapping_add(0x5B0)) as u64;
                n.r[31] = 0xFFFFFFFF80292CF0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802AC61C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292cf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292CF0 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[12] as u32).wrapping_add(0x29)) as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFFFE7)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x29), n.r[8] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80292D70;
            }
            0x80292D70 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x29)) as u64;
                n.r[1] = if (n.r[15] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292D88; return;
                } else {
                    cur_pc = 0x80292D80;
                }
            }
            0x80292D80 => {
                cyc += 3;
                n.r[10] = 0xFFu64;
                n.w8((n.r[9] as u32).wrapping_add(0x29), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x80292D88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292d88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292D88 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x24), n.r[11] as u32);
                cur_pc = 0x80292DB8;
            }
            0x80292DB8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029287C; return;
                } else {
                    cur_pc = 0x80292DCC;
                }
            }
            0x80292DCC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292ddc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292DDC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x3678), 0u64 as u8);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80292E5C;
            }
            0x80292E5C => {
                cyc += 8;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x5A4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r8((n.r[13] as u32).wrapping_add(0x5A8)) as u64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80292E7Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802AC61C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292e7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292E7C => {
                cyc += 11;
                n.r[24] = 0xAu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[25] = 0x190u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[25] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x10u64;
                n.r[31] = 0xFFFFFFFF80292EA8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80292EA8 => {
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

pub fn f_80292eb8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292EB8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.r[25] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x31Du64;
                n.r[8] = 0x550000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x2078u64;
                n.r[12] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80292F38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292f38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292F38 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFE0000u64;
                n.r[14] = n.r[14] | 0x793Cu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = 0x205u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292FB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80292fb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80292FB8 => {
                cyc += 16;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                cur_pc = 0x80292FF4;
            }
            0x80292FF4 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293348; return;
                } else {
                    cur_pc = 0x80293024;
                }
            }
            0x80293024 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293348; return;
                } else {
                    cur_pc = 0x80293034;
                }
            }
            0x80293034 => {
                cyc += 6;
                n.r[7] = 0x3EB30000u64;
                n.r[7] = n.r[7] | 0x3333u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = 0x3F000000u64;
                n.r[31] = 0xFFFFFFFF8029304Cu64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x802D5A80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029304c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029304C => {
                cyc += 27;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x368A)) as i16 as i64 as u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x32F0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x32E8));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_w(33, 6, 4);
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.fpu_d(3, 10, 6, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802930B8u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802930B8 => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = n.r[13];
                n.r[31] = 0xFFFFFFFF802930CCu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802930cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802930CC => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x368C)) as i16 as i64 as u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x32E0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x32D8));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_w(33, 10, 8);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_d(3, 18, 10, 16);
                n.fpu_mtc1(10, 0u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                n.r[5] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80293138u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80293138 => {
                cyc += 5;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[6] = n.r[8];
                n.r[31] = 0xFFFFFFFF8029314Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029314c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029314C => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC960)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(3, 6, 18, 4);
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_s(3, 18, 10, 16);
                n.r[5] = n.fpu_mfc1(6);
                n.fpu_w(32, 6, 4);
                n.fpu_s(3, 10, 6, 8);
                n.r[6] = n.fpu_mfc1(18);
                n.r[7] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF802931C8u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x802931C8 => {
                cyc += 5;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[4] = n.r[24];
                n.r[6] = n.r[24];
                n.r[31] = 0xFFFFFFFF802931DCu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802931DC => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802931F8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xD00)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802931f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802931F8 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0x1040000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[14] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xD00)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80293278; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293278 => {
                cyc += 33;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.r[9] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3677)) as u64;
                n.r[12] = n.r[10] & 0xFFu64;
                n.r[13] = ((n.r[12] as u32) << 24) as i32 as i64 as u64;
                n.r[11] = n.r[13] | 0xFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE3C0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3688)) as u64;
                cur_pc = 0x802932F8;
            }
            0x802932F8 => {
                cyc += 9;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029331Cu64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029331c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029331C => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80293348;
            }
            0x80293348 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292FF4; return;
                } else {
                    cur_pc = 0x8029335C;
                }
            }
            0x8029335C => {
                cyc += 16;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802933a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802933A0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[7] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[4] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[6] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xBE), 0u64 as u16);
                n.w16((n.r[29] as u32).wrapping_add(0xBC), 0u64 as u16);
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBA), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029352C; return;
                } else {
                    cur_pc = 0x802933D4;
                }
            }
            0x802933D4 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x32D0)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802933EC => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0xBA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80293410u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80294C50; return;
            }
            0x80293410 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293540; return;
                } else {
                    cur_pc = 0x80293418;
                }
            }
            0x80293418 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0xBA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF8029343Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80294D24; return;
            }
            0x8029343C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293444; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293444 => {
                cyc += 17;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xBA)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[6] = n.r[11];
                n.r[5] = n.r[10];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF80293488u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80293F84; return;
            }
            0x80293488 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293540; return;
                } else {
                    cur_pc = 0x80293490;
                }
            }
            0x80293490 => {
                cyc += 24;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xBA)) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[25] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[7] = n.r[8];
                n.r[6] = n.r[25];
                n.r[5] = n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802934F0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802936AC; return;
            }
            0x802934F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802934F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802934f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802934F8 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0xBA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = 0x5Au64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80293524u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80294B64; return;
            }
            0x80293524 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80293540;
                } else {
                    cur_pc = 0x8029352C;
                }
            }
            0x8029352C => {
                cyc += 5;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80293540u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80293540 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029357C; return;
                } else {
                    cur_pc = 0x80293550;
                }
            }
            0x80293550 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x15FF)) as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029357C; return;
                } else {
                    cur_pc = 0x80293578;
                }
            }
            0x80293578 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), 0u32);
                n.cycles = cyc; n.pc = 0x8029357C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029357c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029357C => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(16, n.r[14] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_s(3, 6, 18, 4);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_w(32, 10, 8);
                n.fpu_s(3, 18, 10, 16);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF802935D4u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x802935D4 => {
                cyc += 5;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[4] = n.r[24];
                n.r[6] = n.r[24];
                n.r[31] = 0xFFFFFFFF802935E8u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802935E8 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802935F4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802935f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802935F4 => {
                cyc += 28;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xBC)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xBA)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7664), n.r[10] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7668), n.r[14] as u32);
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0x1040000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x766C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.r[11] = n.r[11] | 0x40u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF80293664u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80293664 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0x1040000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80293694u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293694(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293694 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802936AC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x1B38)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                let b_taken = n.r[14] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x53), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802936F4;
                } else {
                    cur_pc = 0x802936DC;
                }
            }
            0x802936DC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2328)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802936F4;
                } else {
                    cur_pc = 0x802936EC;
                }
            }
            0x802936EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802936F4u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802936F4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293E6C; return;
                } else {
                    cur_pc = 0x80293704;
                }
            }
            0x80293704 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1B36)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293790; return;
                } else {
                    cur_pc = 0x80293714;
                }
            }
            0x80293714 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0x1u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293754; return;
                } else {
                    cur_pc = 0x80293734;
                }
            }
            0x80293734 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293764; return;
                } else {
                    cur_pc = 0x8029373C;
                }
            }
            0x8029373C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293774; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293744; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293744(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293744 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x80293784;
                } else {
                    cur_pc = 0x8029374C;
                }
            }
            0x8029374C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80293790;
                } else {
                    cur_pc = 0x80293754;
                }
            }
            0x80293754 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80293790;
                } else {
                    cur_pc = 0x80293764;
                }
            }
            0x80293764 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80293790;
                } else {
                    cur_pc = 0x80293774;
                }
            }
            0x80293774 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80293790;
                } else {
                    cur_pc = 0x80293784;
                }
            }
            0x80293784 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = 0x4u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                cur_pc = 0x80293790;
            }
            0x80293790 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (102i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293868; return;
                } else {
                    cur_pc = 0x802937A0;
                }
            }
            0x802937A0 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293868; return;
                } else {
                    cur_pc = 0x802937AC;
                }
            }
            0x802937AC => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEDA0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                let b_taken = n.r[15] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293840; return;
                } else {
                    cur_pc = 0x802937D4;
                }
            }
            0x802937D4 => {
                cyc += 6;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293840; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802937EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802937ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802937EC => {
                cyc += 6;
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293840;
                } else {
                    cur_pc = 0x80293804;
                }
            }
            0x80293804 => {
                cyc += 4;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80293840;
                } else {
                    cur_pc = 0x80293814;
                }
            }
            0x80293814 => {
                cyc += 4;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80293840;
                } else {
                    cur_pc = 0x80293824;
                }
            }
            0x80293824 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[11];
                if b_taken {
                    cur_pc = 0x80293840;
                } else {
                    cur_pc = 0x80293834;
                }
            }
            0x80293834 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x53), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8029384C;
                } else {
                    cur_pc = 0x80293840;
                }
            }
            0x80293840 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                cur_pc = 0x8029384C;
            }
            0x8029384C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (102i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80293868;
                } else {
                    cur_pc = 0x8029385C;
                }
            }
            0x8029385C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802937AC; return;
                } else {
                    cur_pc = 0x80293868;
                }
            }
            0x80293868 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293C1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293874 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x1B38)) as i16 as i64 as u64;
                n.r[8] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4E), n.r[11] as u16);
                let b_taken = n.r[25] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x802938D8;
                } else {
                    cur_pc = 0x802938AC;
                }
            }
            0x802938AC => {
                cyc += 11;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[10] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x802938F8;
                } else {
                    cur_pc = 0x802938D8;
                }
            }
            0x802938D8 => {
                cyc += 9;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x4C)) as i16 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[10] as u16);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u16);
                cur_pc = 0x802938F8;
            }
            0x802938F8 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80293910;
                } else {
                    cur_pc = 0x80293904;
                }
            }
            0x80293904 => {
                cyc += 3;
                n.r[13] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293918; return;
                } else {
                    cur_pc = 0x80293910;
                }
            }
            0x80293910 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x80293918; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293918(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293918 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80293930;
                } else {
                    cur_pc = 0x80293924;
                }
            }
            0x80293924 => {
                cyc += 3;
                n.r[11] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x80293938;
                } else {
                    cur_pc = 0x80293930;
                }
            }
            0x80293930 => {
                cyc += 3;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u16);
                cur_pc = 0x80293938;
            }
            0x80293938 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[16] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8029396C;
                } else {
                    cur_pc = 0x8029394C;
                }
            }
            0x8029394C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80293978;
                } else {
                    cur_pc = 0x80293954;
                }
            }
            0x80293954 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293984; return;
                } else {
                    cur_pc = 0x8029395C;
                }
            }
            0x8029395C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293990; return;
                } else {
                    cur_pc = 0x80293964;
                }
            }
            0x80293964 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029399C; return;
                } else {
                    cur_pc = 0x8029396C;
                }
            }
            0x8029396C => {
                cyc += 3;
                n.r[15] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802939A0; return;
                } else {
                    cur_pc = 0x80293978;
                }
            }
            0x80293978 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802939A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293984; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293984(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293984 => {
                cyc += 3;
                n.r[8] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802939A0;
                } else {
                    cur_pc = 0x80293990;
                }
            }
            0x80293990 => {
                cyc += 3;
                n.r[14] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802939A0;
                } else {
                    cur_pc = 0x8029399C;
                }
            }
            0x8029399C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x802939A0;
            }
            0x802939A0 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x125A)) as u64;
                n.r[12] = n.r[25] & n.r[11];
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802939D4;
                } else {
                    cur_pc = 0x802939C4;
                }
            }
            0x802939C4 => {
                cyc += 4;
                n.r[10] = n.r[11] ^ 0xFFu64;
                n.r[15] = n.r[25] & n.r[10];
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802939EC;
                } else {
                    cur_pc = 0x802939D4;
                }
            }
            0x802939D4 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x125A)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[14] as u8);
                cur_pc = 0x802939EC;
            }
            0x802939EC => {
                cyc += 3;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80293A14;
                } else {
                    cur_pc = 0x802939F8;
                }
            }
            0x802939F8 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293A14;
                } else {
                    cur_pc = 0x80293A0C;
                }
            }
            0x80293A0C => {
                cyc += 3;
                n.r[11] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[11] as u8);
                cur_pc = 0x80293A14;
            }
            0x80293A14 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293A3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293A20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293a20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293A20 => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293A3C;
                } else {
                    cur_pc = 0x80293A34;
                }
            }
            0x80293A34 => {
                cyc += 3;
                n.r[24] = 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[24] as u8);
                cur_pc = 0x80293A3C;
            }
            0x80293A3C => {
                cyc += 3;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80293A64;
                } else {
                    cur_pc = 0x80293A48;
                }
            }
            0x80293A48 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293A64;
                } else {
                    cur_pc = 0x80293A5C;
                }
            }
            0x80293A5C => {
                cyc += 3;
                n.r[9] = 0x4u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[9] as u8);
                cur_pc = 0x80293A64;
            }
            0x80293A64 => {
                cyc += 3;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80293A8C;
                } else {
                    cur_pc = 0x80293A70;
                }
            }
            0x80293A70 => {
                cyc += 5;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293A8C;
                } else {
                    cur_pc = 0x80293A84;
                }
            }
            0x80293A84 => {
                cyc += 3;
                n.r[10] = 0x8u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[10] as u8);
                cur_pc = 0x80293A8C;
            }
            0x80293A8C => {
                cyc += 5;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                n.r[8] = n.r[15] & n.r[24];
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293AAC; return;
                } else {
                    cur_pc = 0x80293AA0;
                }
            }
            0x80293AA0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293C1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293AAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293aac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293AAC => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80293B08;
                } else {
                    cur_pc = 0x80293ABC;
                }
            }
            0x80293ABC => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[12] = n.r[9] & 0x4u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80293ADC;
                } else {
                    cur_pc = 0x80293ACC;
                }
            }
            0x80293ACC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80293B08;
                } else {
                    cur_pc = 0x80293ADC;
                }
            }
            0x80293ADC => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[15] = n.r[10] & 0x8u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80293AFC;
                } else {
                    cur_pc = 0x80293AEC;
                }
            }
            0x80293AEC => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[8] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80293B08;
                } else {
                    cur_pc = 0x80293AFC;
                }
            }
            0x80293AFC => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = 0x2u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                cur_pc = 0x80293B08;
            }
            0x80293B08 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293B64; return;
                } else {
                    cur_pc = 0x80293B18;
                }
            }
            0x80293B18 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[11] = n.r[12] & 0x8u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80293B38;
                } else {
                    cur_pc = 0x80293B28;
                }
            }
            0x80293B28 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293B64; return;
                } else {
                    cur_pc = 0x80293B38;
                }
            }
            0x80293B38 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[8] = n.r[15] & 0x4u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293B58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293B48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293b48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293B48 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80293B64;
                } else {
                    cur_pc = 0x80293B58;
                }
            }
            0x80293B58 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.w32(n.r[9] as u32, n.r[13] as u32);
                cur_pc = 0x80293B64;
            }
            0x80293B64 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80293BC0;
                } else {
                    cur_pc = 0x80293B74;
                }
            }
            0x80293B74 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[25] = n.r[11] & 0x1u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80293B94;
                } else {
                    cur_pc = 0x80293B84;
                }
            }
            0x80293B84 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80293BC0;
                } else {
                    cur_pc = 0x80293B94;
                }
            }
            0x80293B94 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[24] = n.r[8] & 0x2u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80293BB4;
                } else {
                    cur_pc = 0x80293BA4;
                }
            }
            0x80293BA4 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80293BC0;
                } else {
                    cur_pc = 0x80293BB4;
                }
            }
            0x80293BB4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = 0x8u64;
                n.w32(n.r[12] as u32, n.r[9] as u32);
                cur_pc = 0x80293BC0;
            }
            0x80293BC0 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293C1C; return;
                } else {
                    cur_pc = 0x80293BD0;
                }
            }
            0x80293BD0 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[10] = n.r[25] & 0x2u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293BF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293BE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293BE0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80293C1C;
                } else {
                    cur_pc = 0x80293BF0;
                }
            }
            0x80293BF0 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[14] = n.r[24] & 0x1u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80293C10;
                } else {
                    cur_pc = 0x80293C00;
                }
            }
            0x80293C00 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80293C1C;
                } else {
                    cur_pc = 0x80293C10;
                }
            }
            0x80293C10 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = 0x4u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                cur_pc = 0x80293C1C;
            }
            0x80293C1C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x1B38)) as i16 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80293C38;
                } else {
                    cur_pc = 0x80293C2C;
                }
            }
            0x80293C2C => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80293C58;
                } else {
                    cur_pc = 0x80293C38;
                }
            }
            0x80293C38 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[24] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80293C54;
                } else {
                    cur_pc = 0x80293C4C;
                }
            }
            0x80293C4C => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80293C54;
            }
            0x80293C54 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                cur_pc = 0x80293C58;
            }
            0x80293C58 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[16] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293C8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293C6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293c6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293C6C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80293CC8;
                } else {
                    cur_pc = 0x80293C74;
                }
            }
            0x80293C74 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D04; return;
                } else {
                    cur_pc = 0x80293C7C;
                }
            }
            0x80293C7C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D3C; return;
                } else {
                    cur_pc = 0x80293C84;
                }
            }
            0x80293C84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D74; return;
                } else {
                    cur_pc = 0x80293C8C;
                }
            }
            0x80293C8C => {
                cyc += 15;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16(n.r[11] as u32, n.r[12] as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x10Eu64;
                n.w16(n.r[14] as u32, n.r[24] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D74; return;
                } else {
                    cur_pc = 0x80293CC8;
                }
            }
            0x80293CC8 => {
                cyc += 15;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[11] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x5Au64;
                n.w16(n.r[13] as u32, n.r[14] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293D04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293d04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293D04 => {
                cyc += 14;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[15] as u16);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x50), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293D74; return;
                } else {
                    cur_pc = 0x80293D3C;
                }
            }
            0x80293D3C => {
                cyc += 15;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[15] as u16);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = 0xB4u64;
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[13] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x80293D74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293d74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293D74 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[1] = 0x168u64;
                n.w16(n.r[11] as u32, 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x50)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                n.r[11] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[13] = n.lo;
                n.r[9] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x80293DBC;
            }
            0x80293DBC => {
                cyc += 5;
                n.r[24] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3A), n.r[8] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u16);
                let b_taken = (n.r[24] as i64) <= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x36), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x80293DE0;
                } else {
                    cur_pc = 0x80293DD0;
                }
            }
            0x80293DD0 => {
                cyc += 4;
                n.r[16] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[16] as i32) >> 16) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    cur_pc = 0x80293DE8;
                } else {
                    cur_pc = 0x80293DE0;
                }
            }
            0x80293DE0 => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80293DE8;
            }
            0x80293DE8 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (2000i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80293E04;
                } else {
                    cur_pc = 0x80293DF4;
                }
            }
            0x80293DF4 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x50)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293E9C; return;
                } else {
                    cur_pc = 0x80293E04;
                }
            }
            0x80293E04 => {
                cyc += 3;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293E24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293E10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293e10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293E10 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80293E34;
                } else {
                    cur_pc = 0x80293E24;
                }
            }
            0x80293E24 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x80293E34;
            }
            0x80293E34 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (360i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80293E50;
                } else {
                    cur_pc = 0x80293E48;
                }
            }
            0x80293E48 => {
                cyc += 3;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xFFFFFE98)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x80293E50;
            }
            0x80293E50 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293E9C; return;
                } else {
                    cur_pc = 0x80293E60;
                }
            }
            0x80293E60 => {
                cyc += 3;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293E9C; return;
                } else {
                    cur_pc = 0x80293E6C;
                }
            }
            0x80293E6C => {
                cyc += 13;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, n.r[10] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, 0u64 as u16);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x80293E9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293e9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293E9C => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80293ECCu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80293ECC => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1B38)) as i16 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80293EF4;
                } else {
                    cur_pc = 0x80293EDC;
                }
            }
            0x80293EDC => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[15] = n.r[10] & 0xFu64;
                n.r[1] = if n.r[15] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293F44; return;
                } else {
                    cur_pc = 0x80293EF4;
                }
            }
            0x80293EF4 => {
                cyc += 18;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_w(32, 8, 8);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 10);
                n.r[5] = n.fpu_mfc1(8);
                n.fpu_w(32, 16, 16);
                n.r[6] = n.fpu_mfc1(10);
                n.r[7] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80293F3Cu64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80293F3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80293F5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293F44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293f44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293F44 => {
                cyc += 6;
                n.r[6] = 0x469C0000u64;
                n.r[6] = n.r[6] | 0x4000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80293F5Cu64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80293F5C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[31] = 0xFFFFFFFF80293F70u64;
                n.r[6] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x80293F70 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80293F84 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF80293FA8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802949B0; return;
            }
            0x80293FA8 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294044; return;
                } else {
                    cur_pc = 0x80293FB8;
                }
            }
            0x80293FB8 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1600)) as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (1000i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294044; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80293FF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80293ff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80293FF8 => {
                cyc += 18;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x1608)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294044; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80294040; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

