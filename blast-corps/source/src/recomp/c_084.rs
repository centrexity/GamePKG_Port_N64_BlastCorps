// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8028F008 {
            if v_pc < 0x8028E814 {
                if v_pc < 0x8028E408 {
                    if v_pc < 0x8028E1A8 {
                        if v_pc >= 0x8028E008 && v_pc <= 0x8028E064 { f_8028e008(n); }
                        else                         if v_pc >= 0x8028E070 && v_pc <= 0x8028E0D0 { f_8028e070(n); }
                        else                         if v_pc >= 0x8028E118 && v_pc <= 0x8028E140 { f_8028e118(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028E1A8 && v_pc <= 0x8028E228 { f_8028e1a8(n); }
                        else                         if v_pc >= 0x8028E230 && v_pc <= 0x8028E260 { f_8028e230(n); }
                        else                         if v_pc >= 0x8028E2D4 && v_pc <= 0x8028E340 { f_8028e2d4(n); }
                        else                         if v_pc >= 0x8028E378 && v_pc <= 0x8028E400 { f_8028e378(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028E598 {
                        if v_pc >= 0x8028E408 && v_pc <= 0x8028E45C { f_8028e408(n); }
                        else                         if v_pc >= 0x8028E470 && v_pc <= 0x8028E470 { f_8028e470(n); }
                        else                         if v_pc >= 0x8028E4F0 && v_pc <= 0x8028E57C { f_8028e4f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028E598 && v_pc <= 0x8028E63C { f_8028e598(n); }
                        else                         if v_pc >= 0x8028E644 && v_pc <= 0x8028E6E4 { f_8028e644(n); }
                        else                         if v_pc >= 0x8028E6E8 && v_pc <= 0x8028E77C { f_8028e6e8(n); }
                        else                         if v_pc >= 0x8028E784 && v_pc <= 0x8028E7E0 { f_8028e784(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028EBE4 {
                    if v_pc < 0x8028E9E4 {
                        if v_pc >= 0x8028E814 && v_pc <= 0x8028E884 { f_8028e814(n); }
                        else                         if v_pc >= 0x8028E8B0 && v_pc <= 0x8028E934 { f_8028e8b0(n); }
                        else                         if v_pc >= 0x8028E93C && v_pc <= 0x8028E998 { f_8028e93c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028E9E4 && v_pc <= 0x8028EA0C { f_8028e9e4(n); }
                        else                         if v_pc >= 0x8028EA8C && v_pc <= 0x8028EA8C { f_8028ea8c(n); }
                        else                         if v_pc >= 0x8028EB0C && v_pc <= 0x8028EB6C { f_8028eb0c(n); }
                        else                         if v_pc >= 0x8028EB94 && v_pc <= 0x8028EB94 { f_8028eb94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028EE08 {
                        if v_pc >= 0x8028EBE4 && v_pc <= 0x8028EC6C { f_8028ebe4(n); }
                        else                         if v_pc >= 0x8028EC88 && v_pc <= 0x8028EC88 { f_8028ec88(n); }
                        else                         if v_pc >= 0x8028ED08 && v_pc <= 0x8028ED08 { f_8028ed08(n); }
                        else                         if v_pc >= 0x8028ED88 && v_pc <= 0x8028ED88 { f_8028ed88(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028EE08 && v_pc <= 0x8028EE08 { f_8028ee08(n); }
                        else                         if v_pc >= 0x8028EE88 && v_pc <= 0x8028EE88 { f_8028ee88(n); }
                        else                         if v_pc >= 0x8028EF08 && v_pc <= 0x8028EF08 { f_8028ef08(n); }
                        else                         if v_pc >= 0x8028EF88 && v_pc <= 0x8028EF88 { f_8028ef88(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8028F784 {
                if v_pc < 0x8028F388 {
                    if v_pc < 0x8028F188 {
                        if v_pc >= 0x8028F008 && v_pc <= 0x8028F008 { f_8028f008(n); }
                        else                         if v_pc >= 0x8028F088 && v_pc <= 0x8028F088 { f_8028f088(n); }
                        else                         if v_pc >= 0x8028F108 && v_pc <= 0x8028F108 { f_8028f108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028F188 && v_pc <= 0x8028F188 { f_8028f188(n); }
                        else                         if v_pc >= 0x8028F208 && v_pc <= 0x8028F208 { f_8028f208(n); }
                        else                         if v_pc >= 0x8028F288 && v_pc <= 0x8028F288 { f_8028f288(n); }
                        else                         if v_pc >= 0x8028F308 && v_pc <= 0x8028F308 { f_8028f308(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028F508 {
                        if v_pc >= 0x8028F388 && v_pc <= 0x8028F388 { f_8028f388(n); }
                        else                         if v_pc >= 0x8028F408 && v_pc <= 0x8028F408 { f_8028f408(n); }
                        else                         if v_pc >= 0x8028F488 && v_pc <= 0x8028F488 { f_8028f488(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028F508 && v_pc <= 0x8028F508 { f_8028f508(n); }
                        else                         if v_pc >= 0x8028F588 && v_pc <= 0x8028F608 { f_8028f588(n); }
                        else                         if v_pc >= 0x8028F628 && v_pc <= 0x8028F6BC { f_8028f628(n); }
                        else                         if v_pc >= 0x8028F6D0 && v_pc <= 0x8028F764 { f_8028f6d0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028FBE0 {
                    if v_pc < 0x8028F954 {
                        if v_pc >= 0x8028F784 && v_pc <= 0x8028F800 { f_8028f784(n); }
                        else                         if v_pc >= 0x8028F82C && v_pc <= 0x8028F894 { f_8028f82c(n); }
                        else                         if v_pc >= 0x8028F8C0 && v_pc <= 0x8028F944 { f_8028f8c0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028F954 && v_pc <= 0x8028F9DC { f_8028f954(n); }
                        else                         if v_pc >= 0x8028FA04 && v_pc <= 0x8028FA90 { f_8028fa04(n); }
                        else                         if v_pc >= 0x8028FAB0 && v_pc <= 0x8028FB40 { f_8028fab0(n); }
                        else                         if v_pc >= 0x8028FB4C && v_pc <= 0x8028FBD4 { f_8028fb4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028FE40 {
                        if v_pc >= 0x8028FBE0 && v_pc <= 0x8028FC7C { f_8028fbe0(n); }
                        else                         if v_pc >= 0x8028FC8C && v_pc <= 0x8028FD24 { f_8028fc8c(n); }
                        else                         if v_pc >= 0x8028FD2C && v_pc <= 0x8028FD88 { f_8028fd2c(n); }
                        else                         if v_pc >= 0x8028FDA0 && v_pc <= 0x8028FE1C { f_8028fda0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028FE40 && v_pc <= 0x8028FE40 { f_8028fe40(n); }
                        else                         if v_pc >= 0x8028FEC0 && v_pc <= 0x8028FEC0 { f_8028fec0(n); }
                        else                         if v_pc >= 0x8028FF14 && v_pc <= 0x8028FF14 { f_8028ff14(n); }
                        else                         if v_pc >= 0x8028FF94 && v_pc <= 0x8028FF94 { f_8028ff94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8028E008 || nxt > 0x8028FF94 { return; }
    }
}

pub fn f_8028e008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E008 => {
                cyc += 11;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x4F80)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    cur_pc = 0x8028E03C;
                } else {
                    cur_pc = 0x8028E034;
                }
            }
            0x8028E034 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E03Cu64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x8028DD64; return;
            }
            0x8028E03C => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E1D4; return;
                } else {
                    cur_pc = 0x8028E064;
                }
            }
            0x8028E064 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E1D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E070; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e070(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E070 => {
                cyc += 24;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0x40490000u64;
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(3, 16, 6, 10);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_d(1, 8, 4, 18);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 6, 8, 0);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_d(2, 4, 10, 16);
                n.fpu_d(32, 18, 4, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x22)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E140; return;
                } else {
                    cur_pc = 0x8028E0D0;
                }
            }
            0x8028E0D0 => {
                cyc += 18;
                n.fpu_s(13, 8, 18, 0);
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(8);
                n.r[11] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E1D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E118; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E118 => {
                cyc += 10;
                n.r[11] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E1D4; return;
                } else {
                    cur_pc = 0x8028E140;
                }
            }
            0x8028E140 => {
                cyc += 26;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x30));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(13, 10, 6, 0);
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(10);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x20), n.r[12] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[14] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E1D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E1A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e1a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E1A8 => {
                cyc += 12;
                n.r[8] = 0x1FEu64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x20), n.r[10] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0x1u64;
                n.r[9] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6E), n.r[15] as u8);
                cur_pc = 0x8028E1D4;
            }
            0x8028E1D4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8028E1FC;
                } else {
                    cur_pc = 0x8028E1E0;
                }
            }
            0x8028E1E0 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), 0u64 as u16);
                cur_pc = 0x8028E1FC;
            }
            0x8028E1FC => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x4F72)) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E314; return;
                } else {
                    cur_pc = 0x8028E220;
                }
            }
            0x8028E220 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E228u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE958; return;
            }
            0x8028E228 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E314; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E230; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e230(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E230 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[9] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E260u64;
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE65C; return;
            }
            0x8028E260 => {
                cyc += 29;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x6CE0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x6CDC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F90), n.r[25] as u32);
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F88), n.r[11] as u32);
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E2D4u64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e2d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E2D4 => {
                cyc += 17;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x6CD4)) as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F8C), n.r[2] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6D), n.r[13] as u8);
                cur_pc = 0x8028E314;
            }
            0x8028E314 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E340u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE4F0; return;
            }
            0x8028E340 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E378u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDF94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e378(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E378 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x4B), n.r[2] as u8);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E598; return;
                } else {
                    cur_pc = 0x8028E388;
                }
            }
            0x8028E388 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x6CD3)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E3AC;
                } else {
                    cur_pc = 0x8028E398;
                }
            }
            0x8028E398 => {
                cyc += 5;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[8] as u8);
                n.r[31] = 0xFFFFFFFF8028E3ACu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DD64; return;
            }
            0x8028E3AC => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x6CD2)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E3C8;
                } else {
                    cur_pc = 0x8028E3BC;
                }
            }
            0x8028E3BC => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF4), n.r[12] as u8);
                cur_pc = 0x8028E3C8;
            }
            0x8028E3C8 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F7C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E45C; return;
                } else {
                    cur_pc = 0x8028E3EC;
                }
            }
            0x8028E3EC => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E45C; return;
                } else {
                    cur_pc = 0x8028E3F8;
                }
            }
            0x8028E3F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E400u64;
                n.cycles = cyc; n.pc = 0x8028DE94; return;
            }
            0x8028E400 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E438; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E408; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E408 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E438u64;
                n.r[5] = 0x73u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8028E438 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F7C), n.r[14] as u32);
                cur_pc = 0x8028E45C;
            }
            0x8028E45C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x49E0)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[9] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E57C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E470; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e470(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E470 => {
                cyc += 32;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.multu(n.r[13] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49E8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x49E4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[24] = n.lo;
                n.r[9] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.multu(n.r[12] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[8] as u32);
                n.r[14] = n.lo;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF8028E4F0u64;
                n.fpu_w(32, 12, 16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e4f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E4F0 => {
                cyc += 28;
                n.r[1] = 0x41000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 0, 4);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 18, 0);
                n.r[11] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.fpu_mfc1(8);
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), n.r[13] as u16);
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2490)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E598; return;
                } else {
                    cur_pc = 0x8028E560;
                }
            }
            0x8028E560 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x22u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E598; return;
                } else {
                    cur_pc = 0x8028E574;
                }
            }
            0x8028E574 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1E), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E598; return;
                } else {
                    cur_pc = 0x8028E57C;
                }
            }
            0x8028E57C => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x8028E598; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E598 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E6E4; return;
                } else {
                    cur_pc = 0x8028E5C0;
                }
            }
            0x8028E5C0 => {
                cyc += 21;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x3A), n.r[13] as u16);
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[25] = 0xC9u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[31] = 0xFFFFFFFF8028E614u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE5BC; return;
            }
            0x8028E614 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x3A)) as i16 as i64 as u64;
                let b_taken = n.r[11] != n.r[8];
                if b_taken {
                    cur_pc = 0x8028E63C;
                } else {
                    cur_pc = 0x8028E628;
                }
            }
            0x8028E628 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x38)) as i16 as i64 as u64;
                let b_taken = n.r[15] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E644; return;
                } else {
                    cur_pc = 0x8028E63C;
                }
            }
            0x8028E63C => {
                cyc += 3;
                n.r[13] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x8028E644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E644 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x4F76)) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E670;
                } else {
                    cur_pc = 0x8028E668;
                }
            }
            0x8028E668 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x8028E690;
                } else {
                    cur_pc = 0x8028E670;
                }
            }
            0x8028E670 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x4F74)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[11] as u16);
                cur_pc = 0x8028E690;
            }
            0x8028E690 => {
                cyc += 15;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E6CCu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2452)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDB70; return;
            }
            0x8028E6CC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E6E8; return;
                } else {
                    cur_pc = 0x8028E6D4;
                }
            }
            0x8028E6D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E6DCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DD64; return;
            }
            0x8028E6DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E6E8; return;
                } else {
                    cur_pc = 0x8028E6E4;
                }
            }
            0x8028E6E4 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8028E6E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e6e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E6E8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), 0u64 as u8);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8028E710;
                } else {
                    cur_pc = 0x8028E6FC;
                }
            }
            0x8028E6FC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E7A0; return;
                } else {
                    cur_pc = 0x8028E710;
                }
            }
            0x8028E710 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E718u64;
                n.cycles = cyc; n.pc = 0x8029B930; return;
            }
            0x8028E718 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E730;
                } else {
                    cur_pc = 0x8028E724;
                }
            }
            0x8028E724 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E7A0; return;
                } else {
                    cur_pc = 0x8028E730;
                }
            }
            0x8028E730 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E77C;
                } else {
                    cur_pc = 0x8028E73C;
                }
            }
            0x8028E73C => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E75Cu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x4F84)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE3B8; return;
            }
            0x8028E75C => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F84), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E7A0; return;
                } else {
                    cur_pc = 0x8028E77C;
                }
            }
            0x8028E77C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E784u64;
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E784 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F84), n.r[2] as u16);
                cur_pc = 0x8028E7A0;
            }
            0x8028E7A0 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2D)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8028E7B8;
                } else {
                    cur_pc = 0x8028E7AC;
                }
            }
            0x8028E7AC => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E834; return;
                } else {
                    cur_pc = 0x8028E7B8;
                }
            }
            0x8028E7B8 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E834; return;
                } else {
                    cur_pc = 0x8028E7E0;
                }
            }
            0x8028E7E0 => {
                cyc += 13;
                n.r[15] = n.r8((n.r[11] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E814u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802CE880; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E814 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x8028E840;
                } else {
                    cur_pc = 0x8028E834;
                }
            }
            0x8028E834 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028E840u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE90C; return;
            }
            0x8028E840 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x4F72)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E8B0; return;
                } else {
                    cur_pc = 0x8028E864;
                }
            }
            0x8028E864 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Bu64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x8028E880;
                } else {
                    cur_pc = 0x8028E878;
                }
            }
            0x8028E878 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x8u64;
                if b_taken {
                    cur_pc = 0x8028E884;
                } else {
                    cur_pc = 0x8028E880;
                }
            }
            0x8028E880 => {
                cyc += 2;
                n.r[16] = 0x4u64;
                cur_pc = 0x8028E884;
            }
            0x8028E884 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[13] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1E), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E8CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028E8B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e8b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E8B0 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4F72), 0u64 as u16);
                cur_pc = 0x8028E8CC;
            }
            0x8028E8CC => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[15] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E93C; return;
                } else {
                    cur_pc = 0x8028E8F4;
                }
            }
            0x8028E8F4 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E93C; return;
                } else {
                    cur_pc = 0x8028E900;
                }
            }
            0x8028E900 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E93C; return;
                } else {
                    cur_pc = 0x8028E90C;
                }
            }
            0x8028E90C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8028E920u64;
                n.r[6] = ((n.r[15] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8028E920 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028E93C; return;
                } else {
                    cur_pc = 0x8028E934;
                }
            }
            0x8028E934 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E93Cu64;
                n.r[4] = 0x54u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e93c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E93C => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028E978;
                } else {
                    cur_pc = 0x8028E964;
                }
            }
            0x8028E964 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8028E978;
                } else {
                    cur_pc = 0x8028E970;
                }
            }
            0x8028E970 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028E978u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x8028E978 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028DF34; return;
                } else {
                    cur_pc = 0x8028E998;
                }
            }
            0x8028E998 => {
                cyc += 19;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49EC), n.r[13] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49E8), n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x49E4), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x49E0), n.r[8] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028e9e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028E9E4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFE58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1AC), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028EB58; return;
                } else {
                    cur_pc = 0x8028EA0C;
                }
            }
            0x8028EA0C => {
                cyc += 33;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[14] = 0x100000u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[10] = 0xC190000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x2078u64;
                n.r[14] = 0xFFFFFFFFFC270000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x2DFFu64;
                n.r[25] = 0x1FFC0000u64;
                n.cycles = cyc; n.pc = 0x8028EA8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ea8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EA8C => {
                cyc += 33;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x923Cu64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[15] = 0x2205u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.r[12] = n.r[12] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x8028EB0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028eb0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EB0C => {
                cyc += 20;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1001u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8028EB58;
            }
            0x8028EB58 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A0), 0u32);
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F648; return;
                } else {
                    cur_pc = 0x8028EB6C;
                }
            }
            0x8028EB6C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F628; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028EB94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028eb94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EB94 => {
                cyc += 20;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3320));
                n.fpu_mtc1(4, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3318));
                n.fpu_w(32, 6, 4);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8028EBE4u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ebe4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EBE4 => {
                cyc += 29;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[12] as u32);
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(6, n.r[13] as u32);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(3, 4, 16, 18);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_s(3, 16, 8, 10);
                n.r[5] = n.fpu_mfc1(4);
                n.fpu_w(32, 4, 18);
                n.fpu_s(3, 8, 4, 6);
                n.r[6] = n.fpu_mfc1(16);
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF8028EC58u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x8028EC58 => {
                cyc += 5;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF8028EC6Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8028EC6C => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1AC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028EC88u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x600)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ec88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EC88 => {
                cyc += 32;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0x1040000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[14] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x600)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0x4700000u64;
                n.r[12] = n.r[12] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028ED08u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x4F54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ed08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028ED08 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F64)) as i32 as i64 as u64;
                n.r[14] = 0x7000000u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028ED88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ed88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028ED88 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0x73F0000u64;
                n.r[25] = n.r[25] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028EE08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ee08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EE08 => {
                cyc += 33;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE8000000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4F60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF5100000u64;
                n.r[11] = n.r[11] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = 0x7000000u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028EE88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ee88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EE88 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0x73F0000u64;
                n.r[8] = n.r[8] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5100000u64;
                n.r[10] = n.r[10] | 0x1000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = 0x10000u64;
                n.r[13] = n.r[13] | 0x4050u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.r[8] = n.r[8] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8028EF08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ef08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EF08 => {
                cyc += 33;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[15] = 0x70000u64;
                n.r[15] = n.r[15] | 0xE07Eu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.r[13] = n.r[13] | 0x1100u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[14] = 0x1010000u64;
                n.r[14] = n.r[14] | 0x4050u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.r[15] = n.r[15] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0x1070000u64;
                n.r[10] = n.r[10] | 0xE07Eu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028EF88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ef88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028EF88 => {
                cyc += 33;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x4F70)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[8] & 0xFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[25] = 0x3C0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x1E14u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028F008; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f008(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F008 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = 0x3C0000u64;
                n.r[12] = n.r[12] | 0x461Eu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[24] = 0x280000u64;
                n.r[24] = n.r[24] | 0xA00u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[11] = 0xA0000u64;
                n.r[11] = n.r[11] | 0x2832u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x140Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F088; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f088(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F088 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0x3E00000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0x3C0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = 0x3E00000u64;
                n.r[25] = n.r[25] | 0x3E0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x640Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = 0x3E0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBC000000u64;
                n.r[25] = n.r[25] | 0x8C0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8028F108; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f108(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F108 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F188; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f188(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F188 => {
                cyc += 33;
                n.r[15] = 0x141Eu64;
                n.r[13] = 0xFFFFFFFFBC010000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x2C0Cu64;
                n.r[14] = 0x3E00000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC010000u64;
                n.r[15] = n.r[15] | 0x40Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x3E00000u64;
                n.r[10] = n.r[10] | 0x3E0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0xDC0Cu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0x3E0u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F208; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f208(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F208 => {
                cyc += 33;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0xB40Cu64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0x460000u64;
                n.r[24] = n.r[24] | 0x3228u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = 0x460000u64;
                n.r[11] = n.r[11] | 0x3C32u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8028F288; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f288(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F288 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4F5C)) as i32 as i64 as u64;
                n.r[15] = 0x7000000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F308; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f308(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F308 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = 0x73F0000u64;
                n.r[9] = n.r[9] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE8000000u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f388(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F388 => {
                cyc += 33;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4F58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5100000u64;
                n.r[24] = n.r[24] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0x7000000u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x73F0000u64;
                n.r[10] = n.r[10] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028F408; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f408(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F408 => {
                cyc += 33;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5100000u64;
                n.r[14] = n.r[14] | 0x1000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = 0x10000u64;
                n.r[8] = n.r[8] | 0x4050u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF2000000u64;
                n.r[10] = n.r[10] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = 0x70000u64;
                n.r[13] = n.r[13] | 0xE07Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[8] = n.r[8] | 0x1100u64;
                n.cycles = cyc; n.pc = 0x8028F488; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f488(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F488 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = 0x1010000u64;
                n.r[15] = n.r[15] | 0x4050u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF2000000u64;
                n.r[13] = n.r[13] | 0x2002u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0x1070000u64;
                n.r[14] = n.r[14] | 0xE07Eu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x640Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0x3C0Cu64;
                n.cycles = cyc; n.pc = 0x8028F508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f508(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F508 => {
                cyc += 33;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0x3E00000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0xDC0Cu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0x3E00000u64;
                n.r[12] = n.r[12] | 0x3E0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBC010000u64;
                n.r[25] = n.r[25] | 0x40Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = 0x3E0u64;
                n.cycles = cyc; n.pc = 0x8028F588; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F588 => {
                cyc += 33;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0x320000u64;
                n.r[11] = n.r[11] | 0x140Au64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.r[9] = 0x140000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x323Cu64;
                n.r[11] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x8028F608;
            }
            0x8028F608 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8028F628; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F628 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A0), n.r[24] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028EB6C; return;
                } else {
                    cur_pc = 0x8028F648;
                }
            }
            0x8028F648 => {
                cyc += 27;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1001u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = 0x10000u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028F6B4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                cur_pc = 0x8028F6BC;
            }
            0x8028F6BC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F784; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028F6D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f6d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F6D0 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8028F764;
                } else {
                    cur_pc = 0x8028F6F8;
                }
            }
            0x8028F6F8 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x23)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    cur_pc = 0x8028F764;
                } else {
                    cur_pc = 0x8028F708;
                }
            }
            0x8028F708 => {
                cyc += 23;
                n.w16((n.r[8] as u32).wrapping_add(0x1E), 0u64 as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6C), n.r[12] as u8);
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[7] = ((n.r[9] as u32).wrapping_add(0x26)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028F764u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.cycles = cyc; n.pc = 0x802AACD4; return;
            }
            0x8028F764 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[1] = if (n.r[8] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028F6D0; return; }
                    cur_pc = 0x8028F6D0;
                } else {
                    n.cycles = cyc; n.pc = 0x8028F784; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F784 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028F794 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                cur_pc = 0x8028F79C;
            }
            0x8028F79C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F92C; return;
                } else {
                    cur_pc = 0x8028F7B0;
                }
            }
            0x8028F7B0 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F90C; return;
                } else {
                    cur_pc = 0x8028F7D8;
                }
            }
            0x8028F7D8 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x24)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F90C; return;
                } else {
                    cur_pc = 0x8028F7E4;
                }
            }
            0x8028F7E4 => {
                cyc += 7;
                n.r[5] = n.r16((n.r[8] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[8] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[31] = 0xFFFFFFFF8028F800u64;
                n.r[7] = n.r[8];
                n.cycles = cyc; n.pc = 0x802AAE1C; return;
            }
            0x8028F800 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028F82Cu64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f82c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F82C => {
                cyc += 16;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4F8C), n.r[2] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x4F76)) as i16 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8028F874;
                } else {
                    cur_pc = 0x8028F86C;
                }
            }
            0x8028F86C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x22), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x8028F894;
                } else {
                    cur_pc = 0x8028F874;
                }
            }
            0x8028F874 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x4F74)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x22), n.r[13] as u16);
                cur_pc = 0x8028F894;
            }
            0x8028F894 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028F8C0u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE4F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f8c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F8C0 => {
                cyc += 15;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028F8FCu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDB70; return;
            }
            0x8028F8FC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8028F90C;
                } else {
                    cur_pc = 0x8028F904;
                }
            }
            0x8028F904 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028F90Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028DD64; return;
            }
            0x8028F90C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F7B0; return;
                } else {
                    cur_pc = 0x8028F92C;
                }
            }
            0x8028F92C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028F93C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                cur_pc = 0x8028F944;
            }
            0x8028F944 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F98C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028F954; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028f954(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028F954 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4F6C), 0u64 as u8);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028F954; return; }
                    cur_pc = 0x8028F954;
                } else {
                    cur_pc = 0x8028F98C;
                }
            }
            0x8028F98C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028F994 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                let b_taken = (n.r[10] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FAB0; return;
                } else {
                    cur_pc = 0x8028F9DC;
                }
            }
            0x8028F9DC => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FA90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028FA04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fa04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FA04 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[9] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[7] = n.r[24];
                n.r[10] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028FA38u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x8028FA38 => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x4F82)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028FA90;
                } else {
                    cur_pc = 0x8028FA84;
                }
            }
            0x8028FA84 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[14] as u8);
                cur_pc = 0x8028FA90;
            }
            0x8028FA90 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028F9DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028FAB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fab0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FAB0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028FAC0 => {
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
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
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
                    n.cycles = cyc; n.pc = 0x8028FC00; return;
                } else {
                    cur_pc = 0x8028FB18;
                }
            }
            0x8028FB18 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB070)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FBE0; return;
                } else {
                    cur_pc = 0x8028FB40;
                }
            }
            0x8028FB40 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[24] as u32).wrapping_add(0x24)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FBE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028FB4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fb4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FB4C => {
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
                n.r[31] = 0xFFFFFFFF8028FB80u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x8028FB80 => {
                cyc += 21;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x4F82)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2454)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FBE0; return;
                } else {
                    cur_pc = 0x8028FBD4;
                }
            }
            0x8028FBD4 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x8028FBE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fbe0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FBE0 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x49F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FB18; return;
                } else {
                    cur_pc = 0x8028FC00;
                }
            }
            0x8028FC00 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028FC10 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x3E), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8028FC2Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB4D0; return;
            }
            0x8028FC2C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028FC40u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8028FC40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028FC48u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB594; return;
            }
            0x8028FC48 => {
                cyc += 5;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[24] = n.r[15] & 0x1000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8028FC64;
                } else {
                    cur_pc = 0x8028FC5C;
                }
            }
            0x8028FC5C => {
                cyc += 3;
                n.r[25] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u8);
                cur_pc = 0x8028FC64;
            }
            0x8028FC64 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028FC74u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FCD4; return;
            }
            0x8028FC74 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FC98; return;
                } else {
                    cur_pc = 0x8028FC7C;
                }
            }
            0x8028FC7C => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[9] = n.r[8] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FC98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028FC8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fc8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FC8C => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3E)) as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2430), n.r[10] as u8);
                cur_pc = 0x8028FC98;
            }
            0x8028FC98 => {
                cyc += 5;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x3E)) as u64;
                n.r[11] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[11];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8028FCBC;
                } else {
                    cur_pc = 0x8028FCAC;
                }
            }
            0x8028FCAC => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x2430)) as u64;
                n.r[12] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[12];
                cur_pc = 0x8028FCBC;
            }
            0x8028FCBC => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x242C), n.r[16] as u8);
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028FCD4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w8(n.r[14] as u32, 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8028FCF4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB850; return;
            }
            0x8028FCF4 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8028FD14;
                } else {
                    cur_pc = 0x8028FD04;
                }
            }
            0x8028FD04 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028FD04; return; }
                    cur_pc = 0x8028FD04;
                } else {
                    cur_pc = 0x8028FD14;
                }
            }
            0x8028FD14 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028FD24u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8028FD24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028FD2Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB8D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fd2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FD2C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x8028FD30;
            }
            0x8028FD30 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = n.r[13] & 0x1u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8028FD74;
                } else {
                    cur_pc = 0x8028FD50;
                }
            }
            0x8028FD50 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8028FD74;
                } else {
                    cur_pc = 0x8028FD5C;
                }
            }
            0x8028FD5C => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[10] = ((n.r[8] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.r[11] = n.r[25] | n.r[10];
                n.w8(n.r[24] as u32, n.r[11] as u8);
                cur_pc = 0x8028FD74;
            }
            0x8028FD74 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028FD30; return; }
                    cur_pc = 0x8028FD30;
                } else {
                    cur_pc = 0x8028FD88;
                }
            }
            0x8028FD88 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FDA0 => {
                cyc += 20;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38F0), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3808), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x36C0), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36BC), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36B8), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36B4), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36AC), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36A8), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36A4), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                cur_pc = 0x8028FDEC;
            }
            0x8028FDEC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x36B0), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF8028FE0Cu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF4), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802CE9A4; return;
            }
            0x8028FE0C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802906B0; return;
                } else {
                    cur_pc = 0x8028FE1C;
                }
            }
            0x8028FE1C => {
                cyc += 9;
                n.r[24] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38F0), n.r[24] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                let b_taken = (n.r[8] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029008C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028FE40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fe40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FE40 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AB0), n.r[11] as u32);
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AAC), n.r[14] as u32);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FEC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028fec0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FEC0 => {
                cyc += 21;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AA8), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AA0), n.r[24] as u8);
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028FF14u64;
                n.r[4] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ff14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FF14 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AAC), n.r[2] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA2), 0u64 as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA4), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9F), 0u64 as u8);
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FF94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ff94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028FF94 => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9E), 0u64 as u8);
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A90), 0u64 as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A9C), 0u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A98), 0u32);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290014; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

