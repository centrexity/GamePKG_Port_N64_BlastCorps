// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8027F008 {
            if v_pc < 0x8027E7A8 {
                if v_pc < 0x8027E3F0 {
                    if v_pc < 0x8027E1C8 {
                        if v_pc >= 0x8027E014 && v_pc <= 0x8027E0A4 { f_8027e014(n); }
                        else                         if v_pc >= 0x8027E0B0 && v_pc <= 0x8027E124 { f_8027e0b0(n); }
                        else                         if v_pc >= 0x8027E130 && v_pc <= 0x8027E1C0 { f_8027e130(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027E1C8 && v_pc <= 0x8027E258 { f_8027e1c8(n); }
                        else                         if v_pc >= 0x8027E264 && v_pc <= 0x8027E2DC { f_8027e264(n); }
                        else                         if v_pc >= 0x8027E2E8 && v_pc <= 0x8027E344 { f_8027e2e8(n); }
                        else                         if v_pc >= 0x8027E368 && v_pc <= 0x8027E3E8 { f_8027e368(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027E560 {
                        if v_pc >= 0x8027E3F0 && v_pc <= 0x8027E3F0 { f_8027e3f0(n); }
                        else                         if v_pc >= 0x8027E470 && v_pc <= 0x8027E470 { f_8027e470(n); }
                        else                         if v_pc >= 0x8027E4F0 && v_pc <= 0x8027E558 { f_8027e4f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027E560 && v_pc <= 0x8027E5E0 { f_8027e560(n); }
                        else                         if v_pc >= 0x8027E604 && v_pc <= 0x8027E684 { f_8027e604(n); }
                        else                         if v_pc >= 0x8027E698 && v_pc <= 0x8027E738 { f_8027e698(n); }
                        else                         if v_pc >= 0x8027E73C && v_pc <= 0x8027E770 { f_8027e73c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027EB78 {
                    if v_pc < 0x8027E91C {
                        if v_pc >= 0x8027E7A8 && v_pc <= 0x8027E7A8 { f_8027e7a8(n); }
                        else                         if v_pc >= 0x8027E828 && v_pc <= 0x8027E828 { f_8027e828(n); }
                        else                         if v_pc >= 0x8027E8A8 && v_pc <= 0x8027E8A8 { f_8027e8a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027E91C && v_pc <= 0x8027E9B8 { f_8027e91c(n); }
                        else                         if v_pc >= 0x8027E9C0 && v_pc <= 0x8027EA50 { f_8027e9c0(n); }
                        else                         if v_pc >= 0x8027EA60 && v_pc <= 0x8027EAD8 { f_8027ea60(n); }
                        else                         if v_pc >= 0x8027EB0C && v_pc <= 0x8027EB0C { f_8027eb0c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027EDA4 {
                        if v_pc >= 0x8027EB78 && v_pc <= 0x8027EB78 { f_8027eb78(n); }
                        else                         if v_pc >= 0x8027EBF8 && v_pc <= 0x8027EC4C { f_8027ebf8(n); }
                        else                         if v_pc >= 0x8027EC8C && v_pc <= 0x8027ED04 { f_8027ec8c(n); }
                        else                         if v_pc >= 0x8027ED38 && v_pc <= 0x8027ED38 { f_8027ed38(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027EDA4 && v_pc <= 0x8027EDA4 { f_8027eda4(n); }
                        else                         if v_pc >= 0x8027EE24 && v_pc <= 0x8027EEC4 { f_8027ee24(n); }
                        else                         if v_pc >= 0x8027EED8 && v_pc <= 0x8027EF64 { f_8027eed8(n); }
                        else                         if v_pc >= 0x8027EF74 && v_pc <= 0x8027EFF8 { f_8027ef74(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027F768 {
                if v_pc < 0x8027F398 {
                    if v_pc < 0x8027F184 {
                        if v_pc >= 0x8027F008 && v_pc <= 0x8027F008 { f_8027f008(n); }
                        else                         if v_pc >= 0x8027F068 && v_pc <= 0x8027F0E8 { f_8027f068(n); }
                        else                         if v_pc >= 0x8027F114 && v_pc <= 0x8027F124 { f_8027f114(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027F184 && v_pc <= 0x8027F1E4 { f_8027f184(n); }
                        else                         if v_pc >= 0x8027F1F8 && v_pc <= 0x8027F264 { f_8027f1f8(n); }
                        else                         if v_pc >= 0x8027F298 && v_pc <= 0x8027F298 { f_8027f298(n); }
                        else                         if v_pc >= 0x8027F318 && v_pc <= 0x8027F318 { f_8027f318(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027F584 {
                        if v_pc >= 0x8027F398 && v_pc <= 0x8027F398 { f_8027f398(n); }
                        else                         if v_pc >= 0x8027F418 && v_pc <= 0x8027F418 { f_8027f418(n); }
                        else                         if v_pc >= 0x8027F498 && v_pc <= 0x8027F498 { f_8027f498(n); }
                        else                         if v_pc >= 0x8027F504 && v_pc <= 0x8027F504 { f_8027f504(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027F584 && v_pc <= 0x8027F5E4 { f_8027f584(n); }
                        else                         if v_pc >= 0x8027F610 && v_pc <= 0x8027F638 { f_8027f610(n); }
                        else                         if v_pc >= 0x8027F690 && v_pc <= 0x8027F6D8 { f_8027f690(n); }
                        else                         if v_pc >= 0x8027F6E8 && v_pc <= 0x8027F758 { f_8027f6e8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027FB40 {
                    if v_pc < 0x8027F8E8 {
                        if v_pc >= 0x8027F768 && v_pc <= 0x8027F7D8 { f_8027f768(n); }
                        else                         if v_pc >= 0x8027F7E8 && v_pc <= 0x8027F858 { f_8027f7e8(n); }
                        else                         if v_pc >= 0x8027F868 && v_pc <= 0x8027F8D8 { f_8027f868(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027F8E8 && v_pc <= 0x8027F968 { f_8027f8e8(n); }
                        else                         if v_pc >= 0x8027F978 && v_pc <= 0x8027FA1C { f_8027f978(n); }
                        else                         if v_pc >= 0x8027FA28 && v_pc <= 0x8027FA90 { f_8027fa28(n); }
                        else                         if v_pc >= 0x8027FAC0 && v_pc <= 0x8027FB20 { f_8027fac0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027FDA4 {
                        if v_pc >= 0x8027FB40 && v_pc <= 0x8027FB84 { f_8027fb40(n); }
                        else                         if v_pc >= 0x8027FBF4 && v_pc <= 0x8027FC88 { f_8027fbf4(n); }
                        else                         if v_pc >= 0x8027FC8C && v_pc <= 0x8027FD08 { f_8027fc8c(n); }
                        else                         if v_pc >= 0x8027FD0C && v_pc <= 0x8027FD8C { f_8027fd0c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027FDA4 && v_pc <= 0x8027FE30 { f_8027fda4(n); }
                        else                         if v_pc >= 0x8027FE34 && v_pc <= 0x8027FEB0 { f_8027fe34(n); }
                        else                         if v_pc >= 0x8027FEB4 && v_pc <= 0x8027FF34 { f_8027feb4(n); }
                        else                         if v_pc >= 0x8027FF4C && v_pc <= 0x8027FFCC { f_8027ff4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8027E014 || nxt > 0x8027FFCC { return; }
    }
}

pub fn f_8027e014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E014 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 14, 4, 0);
                if b_taken {
                    cur_pc = 0x8027E02C;
                } else {
                    cur_pc = 0x8027E01C;
                }
            }
            0x8027E01C => {
                cyc += 5;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(1, 14, 6, 8);
                n.fpu_s(7, 14, 14, 0);
                cur_pc = 0x8027E02C;
            }
            0x8027E02C => {
                cyc += 8;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(1, 18, 10, 16);
                n.fpu_s(62, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027E054;
                } else {
                    cur_pc = 0x8027E04C;
                }
            }
            0x8027E04C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 12, 18, 0);
                if b_taken {
                    cur_pc = 0x8027E064;
                } else {
                    cur_pc = 0x8027E054;
                }
            }
            0x8027E054 => {
                cyc += 5;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_s(1, 12, 6, 8);
                n.fpu_s(7, 12, 12, 0);
                cur_pc = 0x8027E064;
            }
            0x8027E064 => {
                cyc += 4;
                n.fpu_s(60, 0, 12, 14);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E0E8; return;
                } else {
                    cur_pc = 0x8027E074;
                }
            }
            0x8027E074 => {
                cyc += 12;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(2, 4, 10, 16);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(2, 8, 18, 6);
                n.fpu_s(1, 10, 4, 8);
                n.fpu_s(60, 0, 10, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4C));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E0B0; return;
                } else {
                    cur_pc = 0x8027E0A4;
                }
            }
            0x8027E0A4 => {
                cyc += 3;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x50));
                let b_taken = 0u64 == 0u64;
                n.fpu_s(1, 12, 10, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E0BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E0B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E0B0 => {
                cyc += 4;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_s(0, 12, 6, 4);
                cur_pc = 0x8027E0BC;
            }
            0x8027E0BC => {
                cyc += 11;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_s(3, 16, 12, 8);
                n.fpu_s(1, 8, 4, 18);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(1, 6, 10, 18);
                n.fpu_s(3, 16, 6, 8);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x44));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E158; return;
                } else {
                    cur_pc = 0x8027E0E8;
                }
            }
            0x8027E0E8 => {
                cyc += 12;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(2, 18, 10, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(2, 16, 6, 8);
                n.fpu_s(1, 10, 18, 16);
                n.fpu_s(60, 0, 10, 4);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4C));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027E124;
                } else {
                    cur_pc = 0x8027E118;
                }
            }
            0x8027E118 => {
                cyc += 3;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x50));
                let b_taken = 0u64 == 0u64;
                n.fpu_s(1, 12, 10, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E130; return;
                } else {
                    cur_pc = 0x8027E124;
                }
            }
            0x8027E124 => {
                cyc += 4;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_s(0, 12, 8, 18);
                n.cycles = cyc; n.pc = 0x8027E130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E130 => {
                cyc += 11;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_s(3, 4, 12, 16);
                n.fpu_s(1, 16, 18, 6);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(1, 8, 10, 6);
                n.fpu_s(3, 4, 8, 16);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x44));
                cur_pc = 0x8027E158;
            }
            0x8027E158 => {
                cyc += 3;
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x44));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027E164 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027E1B8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x8027E1B8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E1C8; return;
                } else {
                    cur_pc = 0x8027E1C0;
                }
            }
            0x8027E1C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E218; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E1C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e1c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E1C8 => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[24] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027E204u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x8027E204 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8027E214;
                } else {
                    cur_pc = 0x8027E20C;
                }
            }
            0x8027E20C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8027E218;
                } else {
                    cur_pc = 0x8027E214;
                }
            }
            0x8027E214 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8027E218;
            }
            0x8027E218 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027E228 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[1] = if (n.r[16] as i64) < (17i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFu64;
                if b_taken {
                    cur_pc = 0x8027E258;
                } else {
                    cur_pc = 0x8027E248;
                }
            }
            0x8027E248 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E318; return;
                } else {
                    cur_pc = 0x8027E250;
                }
            }
            0x8027E250 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E324; return;
                } else {
                    cur_pc = 0x8027E258;
                }
            }
            0x8027E258 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E324; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E264; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e264(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E264 => {
                cyc += 6;
                n.r[14] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x38A0)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027E27C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x385C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E288;
                }
            }
            0x8027E288 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3858));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E294;
                }
            }
            0x8027E294 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3854));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2A0;
                }
            }
            0x8027E2A0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3850));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2AC;
                }
            }
            0x8027E2AC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x384C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2B8;
                }
            }
            0x8027E2B8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3848));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2C4;
                }
            }
            0x8027E2C4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3844));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2D0;
                }
            }
            0x8027E2D0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3840));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    cur_pc = 0x8027E2DC;
                }
            }
            0x8027E2DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x383C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E330; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E2E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e2e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E2E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3838));
                if b_taken {
                    cur_pc = 0x8027E330;
                } else {
                    cur_pc = 0x8027E2F4;
                }
            }
            0x8027E2F4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3834));
                if b_taken {
                    cur_pc = 0x8027E330;
                } else {
                    cur_pc = 0x8027E300;
                }
            }
            0x8027E300 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x3830));
                if b_taken {
                    cur_pc = 0x8027E330;
                } else {
                    cur_pc = 0x8027E30C;
                }
            }
            0x8027E30C => {
                cyc += 3;
                n.fpu_mtc1(0, 0u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8027E330;
                } else {
                    cur_pc = 0x8027E318;
                }
            }
            0x8027E318 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x382C));
                if b_taken {
                    cur_pc = 0x8027E330;
                } else {
                    cur_pc = 0x8027E324;
                }
            }
            0x8027E324 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8027E330u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC6E0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027E330 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027E344 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x232A), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8027E368; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e368(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E368 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x232A)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3C10)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x8027E3A8;
                } else {
                    cur_pc = 0x8027E39C;
                }
            }
            0x8027E39C => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8027E3BC;
                } else {
                    cur_pc = 0x8027E3A8;
                }
            }
            0x8027E3A8 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x232A)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x232A), n.r[10] as u8);
                cur_pc = 0x8027E3BC;
            }
            0x8027E3BC => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8027E3DC;
                } else {
                    cur_pc = 0x8027E3C8;
                }
            }
            0x8027E3C8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232A)) as u64;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027E368; return; }
                    cur_pc = 0x8027E368;
                } else {
                    cur_pc = 0x8027E3DC;
                }
            }
            0x8027E3DC => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[13] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E3F0; return;
                } else {
                    cur_pc = 0x8027E3E8;
                }
            }
            0x8027E3E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x232C), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E9A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E3F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e3f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E3F0 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x232C), n.r[14] as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x232A)) as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.cycles = cyc; n.pc = 0x8027E470; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e470(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E470 => {
                cyc += 33;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x232A)) as u64;
                n.r[10] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDCA8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDCA8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.lo;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x8027E4F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e4f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E4F0 => {
                cyc += 26;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[12] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232A)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[24] as u32);
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.multu(n.r[13] as u32, n.r[14] as u32);
                n.r[12] = n.lo;
                n.r[25] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[11] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E560; return;
                } else {
                    cur_pc = 0x8027E558;
                }
            }
            0x8027E558 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027E560; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E560 => {
                cyc += 31;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[13] as u32);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDCC8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.lo;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1C20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDCC8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[13] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232A)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x8027E5D8;
            }
            0x8027E5D8 => {
                cyc += 3;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027E5E0;
            }
            0x8027E5E0 => {
                cyc += 9;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[10] as u32).wrapping_add(0x31)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2329), n.r[9] as u8);
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = n.r[13] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x232B), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E648; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E604; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e604(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E604 => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDCB8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x232A)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027E640u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x3BEA)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            0x8027E640 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E698; return;
                } else {
                    cur_pc = 0x8027E648;
                }
            }
            0x8027E648 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                cur_pc = 0x8027E64C;
            }
            0x8027E64C => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x3B74)) as i16 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8027E684u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2348), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            0x8027E684 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027E64C; return; }
                    cur_pc = 0x8027E64C;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E698; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E698 => {
                cyc += 26;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x232A)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2330), 0u64 as u8);
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x232E), 0u64 as u16);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.div(n.r[9] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8027E704;
                } else {
                    cur_pc = 0x8027E700;
                }
            }
            0x8027E700 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027E700); return;
            }
            0x8027E704 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8027E71C;
                } else {
                    cur_pc = 0x8027E710;
                }
            }
            0x8027E710 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027E71C;
                } else {
                    cur_pc = 0x8027E718;
                }
            }
            0x8027E718 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027E718); return;
            }
            0x8027E71C => {
                cyc += 7;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[12] as i32);
                n.r[8] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E73C; return;
                } else {
                    cur_pc = 0x8027E738;
                }
            }
            0x8027E738 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027E738); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e73c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E73C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8027E754;
                } else {
                    cur_pc = 0x8027E748;
                }
            }
            0x8027E748 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027E754;
                } else {
                    cur_pc = 0x8027E750;
                }
            }
            0x8027E750 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027E750); return;
            }
            0x8027E754 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x2)) as u64;
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E9A0; return;
                } else {
                    cur_pc = 0x8027E770;
                }
            }
            0x8027E770 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x232A)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3C0F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E91C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E7A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e7a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E7A8 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[14] as u32, n.r[8] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x8027E828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e828(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E828 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x8), n.r[13] as u16);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0xA), n.r[25] as u16);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x8), n.r[13] as u16);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDCA0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027E8A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e8a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E8A8 => {
                cyc += 29;
                n.r[24] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[25] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x232A)) as u64;
                n.r[13] = n.r[8] ^ 0x1Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E7A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E91C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e91c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E91C => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x232A)) as u64;
                n.r[12] = n.r[15] ^ 0x1Fu64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x232A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3C0E)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x3C0C)) as i16 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E770; return;
                } else {
                    cur_pc = 0x8027E9A0;
                }
            }
            0x8027E9A0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2350), 0u32);
                cur_pc = 0x8027E9A8;
            }
            0x8027E9A8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027E9B8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x232C)) as u64;
                n.cycles = cyc; n.pc = 0x8027E9C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027e9c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027E9C0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                let b_taken = n.r[14] == 0u64;
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                if b_taken {
                    cur_pc = 0x8027EA50;
                } else {
                    cur_pc = 0x8027E9D4;
                }
            }
            0x8027E9D4 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8027EA50;
                } else {
                    cur_pc = 0x8027E9E4;
                }
            }
            0x8027E9E4 => {
                cyc += 15;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2350)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x232E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2350), n.r[25] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x232E), n.r[9] as u16);
                n.r[11] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (255i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8027EA50;
                } else {
                    cur_pc = 0x8027EA20;
                }
            }
            0x8027EA20 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x2330)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x232E), 0u64 as u16);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2330), n.r[13] as u8);
                n.r[14] = n.r[13] & 0xFFu64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027EA50;
                } else {
                    cur_pc = 0x8027EA4C;
                }
            }
            0x8027EA4C => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x2330), 0u64 as u8);
                cur_pc = 0x8027EA50;
            }
            0x8027EA50 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x232C)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EEC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027EA60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ea60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EA60 => {
                cyc += 21;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[13] as i32);
                n.r[14] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8027EAB8;
                } else {
                    cur_pc = 0x8027EAB4;
                }
            }
            0x8027EAB4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027EAB4); return;
            }
            0x8027EAB8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8027EAD0;
                } else {
                    cur_pc = 0x8027EAC4;
                }
            }
            0x8027EAC4 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027EAD0;
                } else {
                    cur_pc = 0x8027EACC;
                }
            }
            0x8027EACC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027EACC); return;
            }
            0x8027EAD0 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EC8C; return;
                } else {
                    cur_pc = 0x8027EAD8;
                }
            }
            0x8027EAD8 => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3C0E)) as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EC4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027EB0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027eb0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EB0C => {
                cyc += 27;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[24] as u32);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x232A)) as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x2350)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[25] = n.lo;
                n.fpu_mtc1(16, n.r[25] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x14));
                n.fpu_lwc1(4, (n.r[14] as u32).wrapping_add(0x1C));
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(3, 6, 18, 4);
                n.r[31] = 0xFFFFFFFF8027EB78u64;
                n.fpu_s(0, 12, 10, 6);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027eb78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EB78 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232A)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.fpu_w(32, 4, 18);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.multu(n.r[25] as u32, n.r[8] as u32);
                n.fpu_w(32, 16, 8);
                n.fpu_s(2, 10, 4, 20);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.fpu_s(0, 6, 16, 10);
                n.r[10] = n.lo;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027EBF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ebf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EBF8 => {
                cyc += 21;
                n.r[9] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.fpu_mfc1(8);
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[24] as u16);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3C0E)) as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EB0C; return;
                } else {
                    cur_pc = 0x8027EC4C;
                }
            }
            0x8027EC4C => {
                cyc += 16;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x232A)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EAD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027EC8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ec8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EC8C => {
                cyc += 21;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232A)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[9] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.div(n.r[9] as i32, n.r[24] as i32);
                n.r[14] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8027ECE4;
                } else {
                    cur_pc = 0x8027ECE0;
                }
            }
            0x8027ECE0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027ECE0); return;
            }
            0x8027ECE4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8027ECFC;
                } else {
                    cur_pc = 0x8027ECF0;
                }
            }
            0x8027ECF0 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027ECFC;
                } else {
                    cur_pc = 0x8027ECF8;
                }
            }
            0x8027ECF8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027ECF8); return;
            }
            0x8027ECFC => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EEC4; return;
                } else {
                    cur_pc = 0x8027ED04;
                }
            }
            0x8027ED04 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x232A)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3C0F)) as u64;
                let b_taken = (n.r[13] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EE84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027ED38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ed38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027ED38 => {
                cyc += 27;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[8] as u32);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232A)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2350)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                n.r[10] = n.lo;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x18));
                n.fpu_lwc1(18, (n.r[14] as u32).wrapping_add(0x20));
                n.fpu_s(3, 10, 4, 16);
                n.fpu_s(3, 4, 8, 18);
                n.r[31] = 0xFFFFFFFF8027EDA4u64;
                n.fpu_s(0, 12, 10, 4);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027eda4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EDA4 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x232A)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[25] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.fpu_s(6, 20, 0, 0);
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.lo;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[14] as u32);
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[25] as u32);
                n.fpu_w(32, 18, 8);
                n.cycles = cyc; n.pc = 0x8027EE24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ee24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EE24 => {
                cyc += 24;
                n.r[11] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.fpu_w(32, 6, 16);
                n.fpu_s(2, 10, 18, 20);
                n.fpu_s(0, 4, 6, 10);
                n.fpu_s(13, 16, 4, 0);
                n.r[12] = n.fpu_mfc1(16);
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x232A)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[1] = if (n.r[10] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027ED38; return;
                } else {
                    cur_pc = 0x8027EE84;
                }
            }
            0x8027EE84 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x232A)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3C0E)) as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027ED04; return;
                } else {
                    cur_pc = 0x8027EEC4;
                }
            }
            0x8027EEC4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027eed8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EED8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x232C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                if b_taken {
                    cur_pc = 0x8027EF04;
                } else {
                    cur_pc = 0x8027EEFC;
                }
            }
            0x8027EEFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F1E4; return;
                } else {
                    cur_pc = 0x8027EF04;
                }
            }
            0x8027EF04 => {
                cyc += 15;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EF74; return;
                } else {
                    cur_pc = 0x8027EF40;
                }
            }
            0x8027EF40 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EF74; return;
                } else {
                    cur_pc = 0x8027EF50;
                }
            }
            0x8027EF50 => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EF74; return;
                } else {
                    cur_pc = 0x8027EF64;
                }
            }
            0x8027EF64 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027EFAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027EF74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ef74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027EF74 => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x3C04)) as i16 as i64 as u64;
                n.r[2] = 0u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[10] as u32, n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F1E4; return;
                } else {
                    cur_pc = 0x8027EFAC;
                }
            }
            0x8027EFAC => {
                cyc += 19;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x232A)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_w(32, 6, 4);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 10, 8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F008; return;
                } else {
                    cur_pc = 0x8027EFF8;
                }
            }
            0x8027EFF8 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                n.cycles = cyc; n.pc = 0x8027F008; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f008(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F008 => {
                cyc += 24;
                n.fpu_s(3, 18, 6, 10);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x2350)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x28));
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 8, 4);
                n.fpu_s(3, 16, 8, 18);
                n.fpu_s(0, 10, 16, 6);
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(8, (n.r[9] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 4, 10, 18);
                n.fpu_lwc1(18, (n.r[9] as u32).wrapping_add(0x14));
                n.fpu_w(32, 10, 6);
                n.fpu_s(3, 16, 4, 8);
                n.fpu_s(3, 4, 10, 18);
                n.r[31] = 0xFFFFFFFF8027F068u64;
                n.fpu_s(0, 12, 4, 16);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f068(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F068 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x232A)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 10);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 8);
                n.fpu_s(2, 4, 18, 20);
                n.fpu_s(0, 16, 6, 4);
                n.fpu_s(13, 8, 16, 0);
                n.r[15] = n.fpu_mfc1(8);
                n.w16(n.r[11] as u32, n.r[15] as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x232A)) as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027F0E8;
            }
            0x8027F0E8 => {
                cyc += 11;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[10] = n.r8((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 18, 10);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 4, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F124; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027F114; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f114(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F114 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 16);
                cur_pc = 0x8027F124;
            }
            0x8027F124 => {
                cyc += 24;
                n.fpu_s(3, 8, 18, 4);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as i16 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2350)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[9] as u32);
                n.fpu_w(32, 6, 10);
                n.fpu_s(3, 16, 6, 8);
                n.fpu_s(0, 4, 16, 18);
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x20));
                n.fpu_s(2, 10, 4, 8);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x18));
                n.fpu_w(32, 4, 18);
                n.fpu_s(3, 16, 10, 6);
                n.fpu_s(3, 10, 4, 8);
                n.r[31] = 0xFFFFFFFF8027F184u64;
                n.fpu_s(0, 12, 10, 16);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f184(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F184 => {
                cyc += 25;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3C00)) as i16 as i64 as u64;
                n.r[25] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.r[2] = 0x1u64;
                n.fpu_w(32, 8, 4);
                n.fpu_w(32, 18, 6);
                n.fpu_s(2, 10, 8, 20);
                n.fpu_s(0, 16, 18, 10);
                n.fpu_s(13, 6, 16, 0);
                n.r[11] = n.fpu_mfc1(6);
                n.w16(n.r[12] as u32, n.r[11] as u16);
                cur_pc = 0x8027F1E4;
            }
            0x8027F1E4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F1F8 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[5] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[6] as u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x232C)) as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x2338)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x2358)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x117), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[8] as u32);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802802C4; return;
                } else {
                    cur_pc = 0x8027F250;
                }
            }
            0x8027F250 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x2329)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x143)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802802C4; return;
                } else {
                    cur_pc = 0x8027F264;
                }
            }
            0x8027F264 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x232B)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F504; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027F298; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f298(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F298 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB9000000u64;
                n.r[24] = n.r[24] | 0x31Du64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4A50u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8027F318; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f318(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F318 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[10] = 0x60000u64;
                n.r[10] = n.r[10] | 0x2205u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0x7C00000u64;
                n.r[24] = n.r[24] | 0x7C0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFCFF0000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFC0000u64;
                n.r[12] = n.r[12] | 0xF67Bu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027F398; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f398(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F398 => {
                cyc += 33;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = 0xAAu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDCB8)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5100000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0x7080000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8027F418; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f418(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F418 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0x73F0000u64;
                n.r[13] = n.r[13] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.r[12] = n.r[12] | 0x1000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0x80000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.cycles = cyc; n.pc = 0x8027F498; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f498(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F498 => {
                cyc += 27;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = 0x70000u64;
                n.r[10] = n.r[10] | 0xC07Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F978; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027F504; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f504(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F504 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[24] = 0x100000u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232A)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027F584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F584 => {
                cyc += 24;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.r[25] = n.r[24] | n.r[8];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x232A)) as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3BE0)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F610; return;
                } else {
                    cur_pc = 0x8027F5E4;
                }
            }
            0x8027F5E4 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB7000000u64;
                n.r[13] = 0x2205u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F638; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027F610; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f610(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F610 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.r[9] = 0x2204u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x8027F638;
            }
            0x8027F638 => {
                cyc += 23;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBB000000u64;
                n.r[13] = n.r[13] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = 0xFFFFFFFFFC270000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x7FFFu64;
                n.r[11] = 0x1FFC0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0xFE3Bu64;
                n.cycles = cyc; n.pc = 0x8027F690; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f690(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F690 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x1001u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                cur_pc = 0x8027F6B8;
            }
            0x8027F6B8 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x2330)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027F6D8;
                } else {
                    cur_pc = 0x8027F6D0;
                }
            }
            0x8027F6D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x10B), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027F6E8; return;
                } else {
                    cur_pc = 0x8027F6D8;
                }
            }
            0x8027F6D8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x2330)) as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x10B), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x8027F6E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f6e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F6E8 => {
                cyc += 29;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFD100000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x2330)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x2348)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0x7000000u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                cur_pc = 0x8027F758;
            }
            0x8027F758 => {
                cyc += 5;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = 0x73F0000u64;
                n.r[15] = n.r[15] | 0xF100u64;
                n.cycles = cyc; n.pc = 0x8027F768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f768(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F768 => {
                cyc += 29;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x10B)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE8000000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027F7D8;
            }
            0x8027F7D8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2348)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027F7E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f7e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F7E8 => {
                cyc += 29;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.r[13] = n.r[13] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0x7000000u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0x73F0000u64;
                n.r[24] = n.r[24] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                cur_pc = 0x8027F858;
            }
            0x8027F858 => {
                cyc += 5;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5100000u64;
                n.r[10] = n.r[10] | 0x1000u64;
                n.cycles = cyc; n.pc = 0x8027F868; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f868(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F868 => {
                cyc += 29;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0x90000u64;
                n.r[12] = n.r[12] | 0x4250u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF2000000u64;
                n.r[24] = n.r[24] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = 0x70000u64;
                n.r[25] = n.r[25] | 0xE07Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.r[12] = n.r[12] | 0x1100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                cur_pc = 0x8027F8D8;
            }
            0x8027F8D8 => {
                cyc += 5;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027F8E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f8e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F8E8 => {
                cyc += 29;
                n.r[14] = 0x1090000u64;
                n.r[14] = n.r[14] | 0x4250u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.r[25] = n.r[25] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0x1070000u64;
                n.r[10] = n.r[10] | 0xE07Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = 0xAAu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x232E)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                cur_pc = 0x8027F958;
            }
            0x8027F958 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[24] = n.r[15] | n.r[1];
                cur_pc = 0x8027F968;
            }
            0x8027F968 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[13] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8027F978; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027f978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027F978 => {
                cyc += 25;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x232A)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC3F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[24] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x130), 0u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[8] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x117)) as u64;
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[25] as u32);
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF0), 0u32);
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802801DC; return;
                } else {
                    cur_pc = 0x8027F9DC;
                }
            }
            0x8027F9DC => {
                cyc += 16;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232A)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (9i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FA28; return;
                } else {
                    cur_pc = 0x8027FA1C;
                }
            }
            0x8027FA1C => {
                cyc += 3;
                n.r[13] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FA60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027FA28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fa28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FA28 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x232A)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3C0F)) as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[24] as u32);
                cur_pc = 0x8027FA60;
            }
            0x8027FA60 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FB20; return;
                } else {
                    cur_pc = 0x8027FA6C;
                }
            }
            0x8027FA6C => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF8027FA90u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8027FA90 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = 0x4700000u64;
                n.r[14] = n.r[14] | 0x80u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF8027FAC0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FAC0 => {
                cyc += 25;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBE000000u64;
                n.r[10] = 0x140u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[12] = 0x7FFFu64;
                n.r[14] = 0x7FFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = 0x7FFFu64;
                n.r[25] = 0xFFFFFFFFFFFF8000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = 0xFFFFFFFFFFFF8000u64;
                n.r[15] = 0xFFFFFFFFFFFF8000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x104), n.r[14] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x108), n.r[12] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x106), n.r[15] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x102), n.r[8] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0xFE), n.r[25] as u16);
                cur_pc = 0x8027FB20;
            }
            0x8027FB20 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[9] as u32);
                n.r[14] = n.r[12] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x8027FB40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fb40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FB40 => {
                cyc += 17;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = n.r[8] & 0xFFFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[13] = n.r[15] | n.r[25];
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027FB84u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8027FB84 => {
                cyc += 28;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r[11] | 0x8u64;
                n.r[24] = n.r[12] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = n.r[8] & 0xFFFFu64;
                n.r[10] = n.r[14] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[25] as u32);
                n.r[25] = n.r[10] | n.r[15];
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027FBF4u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fbf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FBF4 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FDA4; return;
                } else {
                    cur_pc = 0x8027FC0C;
                }
            }
            0x8027FC0C => {
                cyc += 15;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x108)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FC4C;
                } else {
                    cur_pc = 0x8027FC48;
                }
            }
            0x8027FC48 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x108), n.r[8] as u16);
                cur_pc = 0x8027FC4C;
            }
            0x8027FC4C => {
                cyc += 15;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x104)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FC8C; return;
                } else {
                    cur_pc = 0x8027FC88;
                }
            }
            0x8027FC88 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x104), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x8027FC8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fc8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FC8C => {
                cyc += 15;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x100)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FCCC;
                } else {
                    cur_pc = 0x8027FCC8;
                }
            }
            0x8027FCC8 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x100), n.r[8] as u16);
                cur_pc = 0x8027FCCC;
            }
            0x8027FCCC => {
                cyc += 15;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x106)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FD0C; return;
                } else {
                    cur_pc = 0x8027FD08;
                }
            }
            0x8027FD08 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x106), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x8027FD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fd0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FD0C => {
                cyc += 15;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x102)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FD4C;
                } else {
                    cur_pc = 0x8027FD48;
                }
            }
            0x8027FD48 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x102), n.r[8] as u16);
                cur_pc = 0x8027FD4C;
            }
            0x8027FD4C => {
                cyc += 15;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xFE)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FD8C;
                } else {
                    cur_pc = 0x8027FD88;
                }
            }
            0x8027FD88 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0xFE), n.r[10] as u16);
                cur_pc = 0x8027FD8C;
            }
            0x8027FD8C => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FC0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027FDA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fda4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FDA4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FF4C; return;
                } else {
                    cur_pc = 0x8027FDB4;
                }
            }
            0x8027FDB4 => {
                cyc += 15;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x108)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FDF4;
                } else {
                    cur_pc = 0x8027FDF0;
                }
            }
            0x8027FDF0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x108), n.r[9] as u16);
                cur_pc = 0x8027FDF4;
            }
            0x8027FDF4 => {
                cyc += 15;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x104)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FE34; return;
                } else {
                    cur_pc = 0x8027FE30;
                }
            }
            0x8027FE30 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x104), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x8027FE34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027fe34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FE34 => {
                cyc += 15;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x100)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FE74;
                } else {
                    cur_pc = 0x8027FE70;
                }
            }
            0x8027FE70 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x100), n.r[9] as u16);
                cur_pc = 0x8027FE74;
            }
            0x8027FE74 => {
                cyc += 15;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x106)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FEB4; return;
                } else {
                    cur_pc = 0x8027FEB0;
                }
            }
            0x8027FEB0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x106), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x8027FEB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027feb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FEB4 => {
                cyc += 15;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x102)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FEF4;
                } else {
                    cur_pc = 0x8027FEF0;
                }
            }
            0x8027FEF0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x102), n.r[9] as u16);
                cur_pc = 0x8027FEF4;
            }
            0x8027FEF4 => {
                cyc += 15;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xFE)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027FF34;
                } else {
                    cur_pc = 0x8027FF30;
                }
            }
            0x8027FF30 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0xFE), n.r[14] as u16);
                cur_pc = 0x8027FF34;
            }
            0x8027FF34 => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027FDB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027FF4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ff4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027FF4C => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x110), 0u32);
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802800CC; return;
                } else {
                    cur_pc = 0x8027FF64;
                }
            }
            0x8027FF64 => {
                cyc += 26;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[15] = n.r[24] & 0xFFu64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r[25] & 0xFFu64;
                n.r[8] = n.r[10] | n.r[13];
                n.r[14] = n.r[8] | n.r[9];
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x232B)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80280000; return;
                } else {
                    cur_pc = 0x8027FFCC;
                }
            }
            0x8027FFCC => {
                cyc += 13;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[6] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2360)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80280000u64;
                n.r[7] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802802D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

