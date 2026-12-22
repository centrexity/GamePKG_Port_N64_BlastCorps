// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8028705C {
            if v_pc < 0x80286878 {
                if v_pc < 0x80286440 {
                    if v_pc < 0x802861B8 {
                        if v_pc >= 0x80286014 && v_pc <= 0x80286084 { f_80286014(n); }
                        else                         if v_pc >= 0x80286090 && v_pc <= 0x80286128 { f_80286090(n); }
                        else                         if v_pc >= 0x80286130 && v_pc <= 0x802861B0 { f_80286130(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802861B8 && v_pc <= 0x80286244 { f_802861b8(n); }
                        else                         if v_pc >= 0x80286250 && v_pc <= 0x802862E4 { f_80286250(n); }
                        else                         if v_pc >= 0x802862F4 && v_pc <= 0x80286394 { f_802862f4(n); }
                        else                         if v_pc >= 0x8028639C && v_pc <= 0x80286430 { f_8028639c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80286694 {
                        if v_pc >= 0x80286440 && v_pc <= 0x802864C0 { f_80286440(n); }
                        else                         if v_pc >= 0x802864DC && v_pc <= 0x80286544 { f_802864dc(n); }
                        else                         if v_pc >= 0x80286578 && v_pc <= 0x802865E4 { f_80286578(n); }
                        else                         if v_pc >= 0x802865F4 && v_pc <= 0x80286690 { f_802865f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80286694 && v_pc <= 0x8028670C { f_80286694(n); }
                        else                         if v_pc >= 0x80286714 && v_pc <= 0x80286788 { f_80286714(n); }
                        else                         if v_pc >= 0x80286790 && v_pc <= 0x802867F8 { f_80286790(n); }
                        else                         if v_pc >= 0x80286800 && v_pc <= 0x80286864 { f_80286800(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80286C30 {
                    if v_pc < 0x80286A30 {
                        if v_pc >= 0x80286878 && v_pc <= 0x8028691C { f_80286878(n); }
                        else                         if v_pc >= 0x80286928 && v_pc <= 0x80286994 { f_80286928(n); }
                        else                         if v_pc >= 0x802869A4 && v_pc <= 0x80286A10 { f_802869a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80286A30 && v_pc <= 0x80286A30 { f_80286a30(n); }
                        else                         if v_pc >= 0x80286AB0 && v_pc <= 0x80286AB0 { f_80286ab0(n); }
                        else                         if v_pc >= 0x80286B30 && v_pc <= 0x80286B30 { f_80286b30(n); }
                        else                         if v_pc >= 0x80286BB0 && v_pc <= 0x80286BB0 { f_80286bb0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80286E34 {
                        if v_pc >= 0x80286C30 && v_pc <= 0x80286CB4 { f_80286c30(n); }
                        else                         if v_pc >= 0x80286CC8 && v_pc <= 0x80286D2C { f_80286cc8(n); }
                        else                         if v_pc >= 0x80286D34 && v_pc <= 0x80286DAC { f_80286d34(n); }
                        else                         if v_pc >= 0x80286DB4 && v_pc <= 0x80286E2C { f_80286db4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80286E34 && v_pc <= 0x80286ECC { f_80286e34(n); }
                        else                         if v_pc >= 0x80286ED4 && v_pc <= 0x80286F54 { f_80286ed4(n); }
                        else                         if v_pc >= 0x80286F5C && v_pc <= 0x80286FD4 { f_80286f5c(n); }
                        else                         if v_pc >= 0x80286FDC && v_pc <= 0x80287054 { f_80286fdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80287830 {
                if v_pc < 0x802873DC {
                    if v_pc < 0x80287210 {
                        if v_pc >= 0x8028705C && v_pc <= 0x802870D4 { f_8028705c(n); }
                        else                         if v_pc >= 0x802870DC && v_pc <= 0x80287154 { f_802870dc(n); }
                        else                         if v_pc >= 0x8028715C && v_pc <= 0x802871A4 { f_8028715c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80287210 && v_pc <= 0x80287220 { f_80287210(n); }
                        else                         if v_pc >= 0x80287270 && v_pc <= 0x80287270 { f_80287270(n); }
                        else                         if v_pc >= 0x802872F0 && v_pc <= 0x802872F0 { f_802872f0(n); }
                        else                         if v_pc >= 0x80287370 && v_pc <= 0x802873BC { f_80287370(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80287608 {
                        if v_pc >= 0x802873DC && v_pc <= 0x802873DC { f_802873dc(n); }
                        else                         if v_pc >= 0x8028745C && v_pc <= 0x8028745C { f_8028745c(n); }
                        else                         if v_pc >= 0x802874DC && v_pc <= 0x80287578 { f_802874dc(n); }
                        else                         if v_pc >= 0x80287588 && v_pc <= 0x80287600 { f_80287588(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80287608 && v_pc <= 0x80287680 { f_80287608(n); }
                        else                         if v_pc >= 0x80287688 && v_pc <= 0x80287700 { f_80287688(n); }
                        else                         if v_pc >= 0x80287708 && v_pc <= 0x802877A0 { f_80287708(n); }
                        else                         if v_pc >= 0x802877A8 && v_pc <= 0x80287828 { f_802877a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80287C14 {
                    if v_pc < 0x80287A34 {
                        if v_pc >= 0x80287830 && v_pc <= 0x802878A8 { f_80287830(n); }
                        else                         if v_pc >= 0x802878B0 && v_pc <= 0x80287928 { f_802878b0(n); }
                        else                         if v_pc >= 0x80287930 && v_pc <= 0x802879A8 { f_80287930(n); }
                        else                         if v_pc >= 0x802879B0 && v_pc <= 0x80287A2C { f_802879b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80287A34 && v_pc <= 0x80287AA0 { f_80287a34(n); }
                        else                         if v_pc >= 0x80287AD0 && v_pc <= 0x80287AF4 { f_80287ad0(n); }
                        else                         if v_pc >= 0x80287B14 && v_pc <= 0x80287B14 { f_80287b14(n); }
                        else                         if v_pc >= 0x80287B94 && v_pc <= 0x80287B94 { f_80287b94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80287E40 {
                        if v_pc >= 0x80287C14 && v_pc <= 0x80287CB0 { f_80287c14(n); }
                        else                         if v_pc >= 0x80287CC0 && v_pc <= 0x80287D38 { f_80287cc0(n); }
                        else                         if v_pc >= 0x80287D40 && v_pc <= 0x80287DB8 { f_80287d40(n); }
                        else                         if v_pc >= 0x80287DC0 && v_pc <= 0x80287E38 { f_80287dc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80287E40 && v_pc <= 0x80287ED8 { f_80287e40(n); }
                        else                         if v_pc >= 0x80287EE0 && v_pc <= 0x80287F60 { f_80287ee0(n); }
                        else                         if v_pc >= 0x80287F68 && v_pc <= 0x80287FE0 { f_80287f68(n); }
                        else                         if v_pc >= 0x80287FE8 && v_pc <= 0x80287FE8 { f_80287fe8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80286014 || nxt > 0x80287FE8 { return; }
    }
}

pub fn f_80286014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286014 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0xB4), 0u64 as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[12] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80286038 => {
                cyc += 5;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.r[2] = ((n.r[4] as u32) << 2) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028604C => {
                cyc += 7;
                n.r[1] = 0x6u64;
                n.divu(n.r[4] as u32, n.r[1] as u32);
                n.r[14] = n.lo;
                n.r[1] = 0xEA60u64;
                n.r[1] = if n.r[14] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80286070;
                } else {
                    cur_pc = 0x80286068;
                }
            }
            0x80286064 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x80286068;
            }
            0x80286068 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0xEA5Fu64;
                if b_taken {
                    cur_pc = 0x80286084;
                } else {
                    cur_pc = 0x80286070;
                }
            }
            0x80286070 => {
                cyc += 6;
                n.r[1] = 0x6u64;
                n.divu(n.r[4] as u32, n.r[1] as u32);
                n.r[5] = n.lo;
                cur_pc = 0x80286084;
            }
            0x80286084 => {
                cyc += 3;
                n.r[2] = n.r[5] & 0xFFFFu64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286090(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286090 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                cur_pc = 0x802860B0;
            }
            0x802860B0 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802860DC;
                } else {
                    cur_pc = 0x802860BC;
                }
            }
            0x802860BC => {
                cyc += 6;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802860DC;
                } else {
                    cur_pc = 0x802860D4;
                }
            }
            0x802860D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802860E0;
                } else {
                    cur_pc = 0x802860DC;
                }
            }
            0x802860DC => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x802860E0;
            }
            0x802860E0 => {
                cyc += 3;
                n.r[2] = n.r[5] & 0xFFu64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802860F0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802860FC;
            }
            0x802860FC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = 0xDu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[24] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802862C8; return;
                } else {
                    cur_pc = 0x8028611C;
                }
            }
            0x8028611C => {
                cyc += 3;
                n.r[1] = 0x8u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802862C8; return;
                } else {
                    cur_pc = 0x80286128;
                }
            }
            0x80286128 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802862C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286130; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286130 => {
                cyc += 7;
                n.r[8] = 0x8000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8028614Cu64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x8028614C => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4B81)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80286174u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x25A0)) as u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80286174 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x4u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4B81)) as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    cur_pc = 0x802861A8;
                } else {
                    cur_pc = 0x80286198;
                }
            }
            0x80286198 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286298; return;
                } else {
                    cur_pc = 0x802861A0;
                }
            }
            0x802861A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802862A0; return;
                } else {
                    cur_pc = 0x802861A8;
                }
            }
            0x802861A8 => {
                cyc += 3;
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x802861B0;
            }
            0x802861B0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.cycles = cyc; n.pc = 0x802861B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802861b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802861B8 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x70C8)) as u64;
                let b_taken = n.r[24] != n.r[8];
                if b_taken {
                    cur_pc = 0x80286210;
                } else {
                    cur_pc = 0x802861D8;
                }
            }
            0x802861D8 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x1u64;
                n.r[10] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4B80)) as u64;
                n.r[13] = ((n.r[12] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[15] = n.r[11] & n.r[13];
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80286210;
                } else {
                    cur_pc = 0x80286208;
                }
            }
            0x80286208 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[24] as u8);
                cur_pc = 0x80286210;
            }
            0x80286210 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80286230;
                } else {
                    cur_pc = 0x80286224;
                }
            }
            0x80286224 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802861B8; return; }
                    cur_pc = 0x802861B8;
                } else {
                    cur_pc = 0x80286230;
                }
            }
            0x80286230 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286250; return;
                } else {
                    cur_pc = 0x80286244;
                }
            }
            0x80286244 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802861B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286250; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286250(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286250 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC9D0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x281C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80286280u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEBA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80286280 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEBA0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x904), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802862A0;
                } else {
                    cur_pc = 0x80286298;
                }
            }
            0x80286298 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802862A0u64;
                n.cycles = cyc; n.pc = 0x801ECC8C; return;
            }
            0x802862A0 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4B81)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                n.r[25] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF802862C8u64;
                n.r[4] = n.r[25];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802862C8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802862DC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                cur_pc = 0x802862E4;
            }
            0x802862E4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286320; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802862F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802862f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802862F4 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B81)) as u64;
                n.r[5] = 0x3F800000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80286320u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x2590)) as u64;
                n.cycles = cyc; n.pc = 0x80260C20; return;
            }
            0x80286320 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80286330 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8028633C;
            }
            0x8028633C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4B81)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    cur_pc = 0x80286360;
                }
            }
            0x80286360 => {
                cyc += 6;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x34CC)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80286378 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x4000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    cur_pc = 0x80286394;
                }
            }
            0x80286394 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028639Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028639c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028639C => {
                cyc += 7;
                n.r[10] = 0x1000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    cur_pc = 0x802863B8;
                }
            }
            0x802863B8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802863EC;
                } else {
                    cur_pc = 0x802863CC;
                }
            }
            0x802863CC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCA04)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9D8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802863ECu64;
                n.r[7] = 0x8Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802863EC => {
                cyc += 9;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x32u64;
                n.r[14] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AF8)) as u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80286430;
                } else {
                    cur_pc = 0x80286410;
                }
            }
            0x80286410 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCA6C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCA48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCA1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80286430u64;
                n.r[7] = 0x8Du64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80286430 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC50)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286460; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286440; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286440(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286440 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCAB4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCAA4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCA78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80286460u64;
                n.r[7] = 0x8Eu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80286460 => {
                cyc += 11;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x800u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8028648Cu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801F8354; return;
            }
            0x8028648C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    cur_pc = 0x80286494;
                }
            }
            0x80286494 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028649Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8028649C => {
                cyc += 7;
                n.r[10] = 0x1000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    cur_pc = 0x802864B8;
                }
            }
            0x802864B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802864C0u64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x802864C0 => {
                cyc += 7;
                n.r[12] = 0x1000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028652C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802864DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802864dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802864DC => {
                cyc += 7;
                n.r[14] = 0x40000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8028652C;
                } else {
                    cur_pc = 0x802864F8;
                }
            }
            0x802864F8 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x4000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8028652C;
                } else {
                    cur_pc = 0x80286514;
                }
            }
            0x80286514 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                cur_pc = 0x8028652C;
            }
            0x8028652C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028653C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                cur_pc = 0x80286544;
            }
            0x80286544 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[8] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x91)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x80286578; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286578 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1u64;
                n.r[12] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4B81)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[10] as u8);
                n.r[1] = if n.r[13] < 0xEu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868C4; return;
                } else {
                    cur_pc = 0x802865A4;
                }
            }
            0x802865A4 => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[1] as u32).wrapping_sub(0x34A0)) as i32 as i64 as u64;
                let j_tgt = n.r[13] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802865BC => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1000u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802865D4;
                }
            }
            0x802865D4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802865DC;
                }
            }
            0x802865DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802865E4;
                }
            }
            0x802865E4 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802865F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802865f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802865F4 => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x706B)) as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x91)) as u64;
                let b_taken = n.r[11] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286694; return;
                } else {
                    cur_pc = 0x80286634;
                }
            }
            0x80286634 => {
                cyc += 4;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8028665C;
                } else {
                    cur_pc = 0x80286644;
                }
            }
            0x80286644 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028665C;
                } else {
                    cur_pc = 0x80286654;
                }
            }
            0x80286654 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80286660;
                } else {
                    cur_pc = 0x8028665C;
                }
            }
            0x8028665C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80286660;
            }
            0x80286660 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286694; return;
                } else {
                    cur_pc = 0x80286668;
                }
            }
            0x80286668 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286694; return;
                } else {
                    cur_pc = 0x80286690;
                }
            }
            0x80286690 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80286694; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286694(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286694 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802866A8;
                }
            }
            0x802866A8 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802865F4; return;
                } else {
                    cur_pc = 0x802866B4;
                }
            }
            0x802866B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802866BC;
                }
            }
            0x802866BC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x3Fu64;
                n.r[24] = n.r8((n.r[12] as u32).wrapping_add(0x90)) as u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802866D0;
                }
            }
            0x802866D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802866D8;
                }
            }
            0x802866D8 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B39)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80286708;
                } else {
                    cur_pc = 0x802866F8;
                }
            }
            0x802866F8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80286708;
                } else {
                    cur_pc = 0x80286700;
                }
            }
            0x80286700 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8028670C;
                } else {
                    cur_pc = 0x80286708;
                }
            }
            0x80286708 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8028670C;
            }
            0x8028670C => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286714; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286714 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x8028671C;
                }
            }
            0x8028671C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4B3A)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028674C;
                } else {
                    cur_pc = 0x8028673C;
                }
            }
            0x8028673C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028674C;
                } else {
                    cur_pc = 0x80286744;
                }
            }
            0x80286744 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80286750;
                } else {
                    cur_pc = 0x8028674C;
                }
            }
            0x8028674C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80286750;
            }
            0x80286750 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x80286758;
                }
            }
            0x80286758 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x80286760;
                }
            }
            0x80286760 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B30)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286790; return;
                } else {
                    cur_pc = 0x80286780;
                }
            }
            0x80286780 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286790; return;
                } else {
                    cur_pc = 0x80286788;
                }
            }
            0x80286788 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286790; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286790(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286790 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80286794;
            }
            0x80286794 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x8028679C;
                }
            }
            0x8028679C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802867A4;
                }
            }
            0x802867A4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = if (n.r[15] as i64) < (222i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802867B8;
                }
            }
            0x802867B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x802867C0;
                }
            }
            0x802867C0 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = if (n.r[25] as i64) < (234i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802867E4;
                } else {
                    cur_pc = 0x802867D4;
                }
            }
            0x802867D4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x5D94)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028680C; return;
                } else {
                    cur_pc = 0x802867E4;
                }
            }
            0x802867E4 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF802867F0u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x802867F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802867F8u64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x802867F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80286800u64;
                n.cycles = cyc; n.pc = 0x801ECF5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286800(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286800 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x8028680C;
                }
            }
            0x8028680C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x80286814;
                }
            }
            0x80286814 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = if (n.r[14] as i64) < (297i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80286838;
                } else {
                    cur_pc = 0x80286828;
                }
            }
            0x80286828 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x5D94)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80286840;
                } else {
                    cur_pc = 0x80286838;
                }
            }
            0x80286838 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x80286840;
                }
            }
            0x80286840 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8028684Cu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8028684C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80286854u64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x80286854 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028685Cu64;
                n.cycles = cyc; n.pc = 0x801ED4B8; return;
            }
            0x8028685C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802868D0; return;
                } else {
                    cur_pc = 0x80286864;
                }
            }
            0x80286864 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = if (n.r[24] as i64) < (354i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286888; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286878; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286878 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x5D94)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802868B4;
                } else {
                    cur_pc = 0x80286888;
                }
            }
            0x80286888 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0x168u64;
                n.r[9] = 0x1Eu64;
                n.w16((n.r[25] as u32).wrapping_add(0xA), n.r[8] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCAC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802868ACu64;
                n.w8((n.r[13] as u32).wrapping_add(0xC), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802868AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802868D0;
                } else {
                    cur_pc = 0x802868B4;
                }
            }
            0x802868B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802868D0;
                } else {
                    cur_pc = 0x802868BC;
                }
            }
            0x802868BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802868D0;
                } else {
                    cur_pc = 0x802868C4;
                }
            }
            0x802868C4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802868D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCAE4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802868D0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x5D94)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286928; return;
                } else {
                    cur_pc = 0x802868E0;
                }
            }
            0x802868E0 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0x91)) as u64;
                n.r[1] = 0xDu64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286928; return;
                } else {
                    cur_pc = 0x80286908;
                }
            }
            0x80286908 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3AC4)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028697C; return;
                } else {
                    cur_pc = 0x8028691C;
                }
            }
            0x8028691C => {
                cyc += 3;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[24] as u32).wrapping_add(0x91), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028697C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286928; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286928(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286928 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80286958;
                } else {
                    cur_pc = 0x80286934;
                }
            }
            0x80286934 => {
                cyc += 10;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x91)) as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x91), n.r[8] as u8);
                cur_pc = 0x80286958;
            }
            0x80286958 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x4B81)) as u64;
                n.r[31] = 0xFFFFFFFF8028697Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCB04)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8028697C => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802869A4; return;
                } else {
                    cur_pc = 0x80286988;
                }
            }
            0x80286988 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802869A4; return;
                } else {
                    cur_pc = 0x80286994;
                }
            }
            0x80286994 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x5D94)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286578; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802869A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802869a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802869A4 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x91)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2D)) as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCB1C)) as i32 as i64 as u64;
                n.r[25] = n.r[12] ^ n.r[15];
                n.r[25] = if 0u64 < n.r[25] { 1 } else { 0 };
                n.w8((n.r[29] as u32).wrapping_add(0x2B), n.r[25] as u8);
                n.r[6] = n.r8((n.r[8] as u32).wrapping_add(0x91)) as u64;
                n.r[31] = 0xFFFFFFFF802869E4u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802869E4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80286A00 => {
                cyc += 5;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x80286A10;
            }
            0x80286A10 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A68), n.r[14] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0x760u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80286A30u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1400), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286a30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286A30 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13F8), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13F4), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13FC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                n.r[10] = 0x26u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[12] = 0x7Bu64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80286AB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286ab0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286AB0 => {
                cyc += 33;
                n.r[25] = 0x4E0u64;
                n.w16((n.r[24] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x4Du64;
                n.w16((n.r[8] as u32).wrapping_add(0xA), n.r[25] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0x7Bu64;
                n.w16((n.r[10] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[12] as u32).wrapping_add(0x12), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x4E0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x14), n.r[13] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x18), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xADu64;
                n.w16((n.r[8] as u32).wrapping_add(0x1A), n.r[25] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x20), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80286B30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286b30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286B30 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x22), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[8] = 0x26u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x24), n.r[13] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[10] = 0xADu64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x28), n.r[15] as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2A), 0u64 as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x30), n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x32), n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[13] as u32).wrapping_add(0x34), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0x1u64;
                n.w16((n.r[14] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80286BB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286bb0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286BB0 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[15] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x40), n.r[24] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x42), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFEFu64;
                n.w16((n.r[10] as u32).wrapping_add(0x44), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[12] as u32).wrapping_add(0x50), n.r[11] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0x1u64;
                n.w16((n.r[13] as u32).wrapping_add(0x52), 0u64 as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x54), n.r[14] as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFEFu64;
                n.w16((n.r[25] as u32).wrapping_add(0x60), n.r[24] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[9] as u32).wrapping_add(0x62), n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80286C30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286c30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286C30 => {
                cyc += 12;
                n.w16((n.r[11] as u32).wrapping_add(0x64), n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x70), n.r[12] as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x72), n.r[14] as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x74), n.r[24] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13F0), 0u64 as u16);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80286C60 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[7] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[24] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80286CA4;
                } else {
                    cur_pc = 0x80286C94;
                }
            }
            0x80286C94 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13F0)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287398; return;
                } else {
                    cur_pc = 0x80286CA4;
                }
            }
            0x80286CA4 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286CF4; return;
                } else {
                    cur_pc = 0x80286CB4;
                }
            }
            0x80286CB4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x13F0)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286CF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286CC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286cc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286CC8 => {
                cyc += 8;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13F0), n.r[10] as u16);
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80286CF4;
                } else {
                    cur_pc = 0x80286CE8;
                }
            }
            0x80286CE8 => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13F0), n.r[13] as u16);
                cur_pc = 0x80286CF4;
            }
            0x80286CF4 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286D34; return;
                } else {
                    cur_pc = 0x80286D04;
                }
            }
            0x80286D04 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x13F0)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286D34; return;
                } else {
                    cur_pc = 0x80286D14;
                }
            }
            0x80286D14 => {
                cyc += 6;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_sub(0x13F0), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286D34; return;
                } else {
                    cur_pc = 0x80286D2C;
                }
            }
            0x80286D2C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13F0), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80286D34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286d34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286D34 => {
                cyc += 31;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = 0x1030000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0x1020000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                cur_pc = 0x80286DAC;
            }
            0x80286DAC => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80286DB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286db4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286DB4 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[25] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[9] as u32);
                cur_pc = 0x80286E2C;
            }
            0x80286E2C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80286E34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286e34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286E34 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = 0x204u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBB000000u64;
                n.r[13] = n.r[13] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                cur_pc = 0x80286EAC;
            }
            0x80286EAC => {
                cyc += 3;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                cur_pc = 0x80286EB4;
            }
            0x80286EB4 => {
                cyc += 6;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x13F0)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286ED4; return;
                } else {
                    cur_pc = 0x80286ECC;
                }
            }
            0x80286ECC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80286EDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80286ED4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286ed4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286ED4 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                cur_pc = 0x80286EDC;
            }
            0x80286EDC => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[14] = n.r[13] | n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC110000u64;
                n.r[8] = n.r[8] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF2F0000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1400)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80286F54;
            }
            0x80286F54 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80286F5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286f5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286F5C => {
                cyc += 31;
                n.r[13] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.r[14] = 0x7630000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xF0CDu64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[5] = 0x42600000u64;
                n.r[6] = 0x43170000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                cur_pc = 0x80286FD4;
            }
            0x80286FD4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80286FDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80286fdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80286FDC => {
                cyc += 31;
                n.r[13] = n.r[13] | 0x1400u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.r[7] = 0x0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = 0x90000u64;
                n.r[12] = n.r[12] | 0xC09Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0x4300000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80287054;
            }
            0x80287054 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8028705C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028705c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028705C => {
                cyc += 31;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xA14u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0x141Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802870D4;
            }
            0x802870D4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802870DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802870dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802870DC => {
                cyc += 31;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x41C8u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFCFF0000u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80287154;
            }
            0x80287154 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8028715C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028715c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028715C => {
                cyc += 18;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFD0000u64;
                n.r[13] = n.r[13] | 0xF6FBu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13F4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802871A4u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x802871A4 => {
                cyc += 27;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0x1040000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13F4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1C4F)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13F8)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 6, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287220; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80287210; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287210 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 8);
                cur_pc = 0x80287220;
            }
            0x80287220 => {
                cyc += 20;
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3460));
                n.fpu_s(3, 16, 6, 10);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x3458));
                n.r[1] = 0x3F800000u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 8, 18, 4);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(0, 10, 8, 6);
                n.fpu_d(32, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80287270u64;
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287270(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287270 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0x1000000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13F8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13FC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802872F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802872f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802872F0 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.r[9] = 0xA0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x141Eu64;
                n.r[13] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287370; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287370(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287370 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                cur_pc = 0x80287398;
            }
            0x80287398 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802873AC => {
                cyc += 5;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x802873BC;
            }
            0x802873BC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6A), n.r[14] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0x996u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802873DCu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13EC), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802873dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802873DC => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13E8), n.r[24] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.r[8] = 0x22u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[10] = 0x87u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x3E0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x40u64;
                n.w16((n.r[24] as u32).wrapping_add(0xA), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x87u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x8028745C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028745c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028745C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[10] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x3E0u64;
                n.w16((n.r[12] as u32).wrapping_add(0x14), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18), n.r[13] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xA5u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1A), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x22), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[24] = 0x22u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x24), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[8] = 0xA5u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x28), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x802874DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802874dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802874DC => {
                cyc += 21;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2A), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x32), n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x34), n.r[10] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13E4), 0u64 as u16);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80287530 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[7] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[24] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80287578;
                } else {
                    cur_pc = 0x80287568;
                }
            }
            0x80287568 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287AD0; return;
                } else {
                    cur_pc = 0x80287578;
                }
            }
            0x80287578 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802875C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80287588; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287588 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802875C8;
                } else {
                    cur_pc = 0x8028759C;
                }
            }
            0x8028759C => {
                cyc += 8;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13E4), n.r[10] as u16);
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802875C8;
                } else {
                    cur_pc = 0x802875BC;
                }
            }
            0x802875BC => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13E4), n.r[13] as u16);
                cur_pc = 0x802875C8;
            }
            0x802875C8 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287608; return;
                } else {
                    cur_pc = 0x802875D8;
                }
            }
            0x802875D8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287608; return;
                } else {
                    cur_pc = 0x802875E8;
                }
            }
            0x802875E8 => {
                cyc += 6;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_sub(0x13E4), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287608; return;
                } else {
                    cur_pc = 0x80287600;
                }
            }
            0x80287600 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13E4), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80287608; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287608 => {
                cyc += 31;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0x1030000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0x1020000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                cur_pc = 0x80287680;
            }
            0x80287680 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287688; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287688(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287688 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[25] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[9] as u32);
                cur_pc = 0x80287700;
            }
            0x80287700 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287708; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287708(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287708 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = 0x204u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBB000000u64;
                n.r[13] = n.r[13] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                cur_pc = 0x80287780;
            }
            0x80287780 => {
                cyc += 3;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                cur_pc = 0x80287788;
            }
            0x80287788 => {
                cyc += 6;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802877A8; return;
                } else {
                    cur_pc = 0x802877A0;
                }
            }
            0x802877A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802877B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802877A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802877a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802877A8 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                cur_pc = 0x802877B0;
            }
            0x802877B0 => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[14] = n.r[13] | n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC110000u64;
                n.r[8] = n.r[8] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF2F0000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13EC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80287828;
            }
            0x80287828 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80287830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287830(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287830 => {
                cyc += 31;
                n.r[13] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.r[14] = 0x73F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xF100u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                cur_pc = 0x802878A8;
            }
            0x802878A8 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x802878B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802878b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802878B0 => {
                cyc += 31;
                n.r[13] = n.r[13] | 0x1000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0x70000u64;
                n.r[12] = n.r[12] | 0xC07Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0x4300000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                cur_pc = 0x80287928;
            }
            0x80287928 => {
                cyc += 3;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287930; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287930(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287930 => {
                cyc += 31;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13E8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = 0xA14u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0x141Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                cur_pc = 0x802879A8;
            }
            0x802879A8 => {
                cyc += 3;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802879B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802879b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802879B0 => {
                cyc += 11;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = 0xFFFFFFFF802879DCu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x748E)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A378; return;
            }
            0x802879DC => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80287A00;
                } else {
                    cur_pc = 0x802879F8;
                }
            }
            0x802879F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[25];
                if b_taken {
                    cur_pc = 0x80287A08;
                } else {
                    cur_pc = 0x80287A00;
                }
            }
            0x80287A00 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80360000u64;
                n.r[17] = n.r16((n.r[17] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                cur_pc = 0x80287A08;
            }
            0x80287A08 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x13E4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80287A2C;
                } else {
                    cur_pc = 0x80287A24;
                }
            }
            0x80287A24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287A34; return;
                } else {
                    cur_pc = 0x80287A2C;
                }
            }
            0x80287A2C => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287a34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287A34 => {
                cyc += 27;
                n.r[12] = 0x40u64;
                n.r[11] = 0x91u64;
                n.r[13] = 0xFu64;
                n.r[14] = 0xFu64;
                n.r[15] = 0x1u64;
                n.r[24] = 0xFFu64;
                n.r[8] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[31] = 0xFFFFFFFF80287AA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x80287AA0 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80287AD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287ad0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287AD0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80287AE4 => {
                cyc += 5;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x80287AF4;
            }
            0x80287AF4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6C), n.r[14] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0x998u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80287B14u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13E0), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287b14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287B14 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13DC), n.r[24] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.r[8] = 0x22u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[10] = 0x91u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x3E0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x40u64;
                n.w16((n.r[24] as u32).wrapping_add(0xA), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x91u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x80287B94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287b94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287B94 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFBu64;
                n.w16((n.r[10] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x3E0u64;
                n.w16((n.r[12] as u32).wrapping_add(0x14), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18), n.r[13] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xAFu64;
                n.w16((n.r[24] as u32).wrapping_add(0x1A), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x22), n.r[9] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[24] = 0x22u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x24), n.r[11] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[8] = 0xAFu64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x28), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80287C14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287c14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287C14 => {
                cyc += 21;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2A), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x32), n.r[8] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x34), n.r[10] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13D8), 0u64 as u16);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80287C68 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[7] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80287CB0;
                } else {
                    cur_pc = 0x80287CA0;
                }
            }
            0x80287CA0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288208; return;
                } else {
                    cur_pc = 0x80287CB0;
                }
            }
            0x80287CB0 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287D00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80287CC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287cc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287CC0 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80287D00;
                } else {
                    cur_pc = 0x80287CD4;
                }
            }
            0x80287CD4 => {
                cyc += 8;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13D8), n.r[10] as u16);
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80287D00;
                } else {
                    cur_pc = 0x80287CF4;
                }
            }
            0x80287CF4 => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13D8), n.r[13] as u16);
                cur_pc = 0x80287D00;
            }
            0x80287D00 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xDF)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287D40; return;
                } else {
                    cur_pc = 0x80287D10;
                }
            }
            0x80287D10 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287D40; return;
                } else {
                    cur_pc = 0x80287D20;
                }
            }
            0x80287D20 => {
                cyc += 6;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_sub(0x13D8), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287D40; return;
                } else {
                    cur_pc = 0x80287D38;
                }
            }
            0x80287D38 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13D8), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80287D40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287d40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287D40 => {
                cyc += 31;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0x1030000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0x1020000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                cur_pc = 0x80287DB8;
            }
            0x80287DB8 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287DC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287dc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287DC0 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[25] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[9] as u32);
                cur_pc = 0x80287E38;
            }
            0x80287E38 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287E40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287e40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287E40 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = 0x204u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBB000000u64;
                n.r[13] = n.r[13] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                cur_pc = 0x80287EB8;
            }
            0x80287EB8 => {
                cyc += 3;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                cur_pc = 0x80287EC0;
            }
            0x80287EC0 => {
                cyc += 6;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287EE0; return;
                } else {
                    cur_pc = 0x80287ED8;
                }
            }
            0x80287ED8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80287EE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80287EE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287ee0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287EE0 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                cur_pc = 0x80287EE8;
            }
            0x80287EE8 => {
                cyc += 31;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[14] = n.r[13] | n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC110000u64;
                n.r[8] = n.r[8] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF2F0000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13E0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80287F60;
            }
            0x80287F60 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80287F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287f68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287F68 => {
                cyc += 31;
                n.r[13] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.r[14] = 0x73F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xF100u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                cur_pc = 0x80287FE0;
            }
            0x80287FE0 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80287FE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80287fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80287FE8 => {
                cyc += 31;
                n.r[13] = n.r[13] | 0x1000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0x70000u64;
                n.r[12] = n.r[12] | 0xC07Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0x4300000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80288060; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

