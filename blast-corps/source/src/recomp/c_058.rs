// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8025AFA4 {
            if v_pc < 0x8025A818 {
                if v_pc < 0x8025A454 {
                    if v_pc < 0x8025A1F4 {
                        if v_pc >= 0x8025A008 && v_pc <= 0x8025A078 { f_8025a008(n); }
                        else                         if v_pc >= 0x8025A09C && v_pc <= 0x8025A128 { f_8025a09c(n); }
                        else                         if v_pc >= 0x8025A140 && v_pc <= 0x8025A1E8 { f_8025a140(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025A1F4 && v_pc <= 0x8025A278 { f_8025a1f4(n); }
                        else                         if v_pc >= 0x8025A284 && v_pc <= 0x8025A2FC { f_8025a284(n); }
                        else                         if v_pc >= 0x8025A308 && v_pc <= 0x8025A398 { f_8025a308(n); }
                        else                         if v_pc >= 0x8025A3B0 && v_pc <= 0x8025A444 { f_8025a3b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025A618 {
                        if v_pc >= 0x8025A454 && v_pc <= 0x8025A4E0 { f_8025a454(n); }
                        else                         if v_pc >= 0x8025A4F8 && v_pc <= 0x8025A58C { f_8025a4f8(n); }
                        else                         if v_pc >= 0x8025A598 && v_pc <= 0x8025A598 { f_8025a598(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025A618 && v_pc <= 0x8025A618 { f_8025a618(n); }
                        else                         if v_pc >= 0x8025A698 && v_pc <= 0x8025A698 { f_8025a698(n); }
                        else                         if v_pc >= 0x8025A718 && v_pc <= 0x8025A718 { f_8025a718(n); }
                        else                         if v_pc >= 0x8025A798 && v_pc <= 0x8025A798 { f_8025a798(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025AB98 {
                    if v_pc < 0x8025A998 {
                        if v_pc >= 0x8025A818 && v_pc <= 0x8025A818 { f_8025a818(n); }
                        else                         if v_pc >= 0x8025A898 && v_pc <= 0x8025A898 { f_8025a898(n); }
                        else                         if v_pc >= 0x8025A918 && v_pc <= 0x8025A918 { f_8025a918(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025A998 && v_pc <= 0x8025A998 { f_8025a998(n); }
                        else                         if v_pc >= 0x8025AA18 && v_pc <= 0x8025AA18 { f_8025aa18(n); }
                        else                         if v_pc >= 0x8025AA98 && v_pc <= 0x8025AA98 { f_8025aa98(n); }
                        else                         if v_pc >= 0x8025AB18 && v_pc <= 0x8025AB18 { f_8025ab18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025AD18 {
                        if v_pc >= 0x8025AB98 && v_pc <= 0x8025AB98 { f_8025ab98(n); }
                        else                         if v_pc >= 0x8025AC18 && v_pc <= 0x8025AC18 { f_8025ac18(n); }
                        else                         if v_pc >= 0x8025AC98 && v_pc <= 0x8025AC98 { f_8025ac98(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025AD18 && v_pc <= 0x8025ADA8 { f_8025ad18(n); }
                        else                         if v_pc >= 0x8025ADB4 && v_pc <= 0x8025AE10 { f_8025adb4(n); }
                        else                         if v_pc >= 0x8025AE5C && v_pc <= 0x8025AEE8 { f_8025ae5c(n); }
                        else                         if v_pc >= 0x8025AF08 && v_pc <= 0x8025AF98 { f_8025af08(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8025B7F4 {
                if v_pc < 0x8025B3B8 {
                    if v_pc < 0x8025B16C {
                        if v_pc >= 0x8025AFA4 && v_pc <= 0x8025B034 { f_8025afa4(n); }
                        else                         if v_pc >= 0x8025B03C && v_pc <= 0x8025B0B8 { f_8025b03c(n); }
                        else                         if v_pc >= 0x8025B0CC && v_pc <= 0x8025B150 { f_8025b0cc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025B16C && v_pc <= 0x8025B1E4 { f_8025b16c(n); }
                        else                         if v_pc >= 0x8025B200 && v_pc <= 0x8025B284 { f_8025b200(n); }
                        else                         if v_pc >= 0x8025B298 && v_pc <= 0x8025B31C { f_8025b298(n); }
                        else                         if v_pc >= 0x8025B334 && v_pc <= 0x8025B3AC { f_8025b334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025B5B4 {
                        if v_pc >= 0x8025B3B8 && v_pc <= 0x8025B460 { f_8025b3b8(n); }
                        else                         if v_pc >= 0x8025B468 && v_pc <= 0x8025B4FC { f_8025b468(n); }
                        else                         if v_pc >= 0x8025B50C && v_pc <= 0x8025B5AC { f_8025b50c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025B5B4 && v_pc <= 0x8025B628 { f_8025b5b4(n); }
                        else                         if v_pc >= 0x8025B640 && v_pc <= 0x8025B6B8 { f_8025b640(n); }
                        else                         if v_pc >= 0x8025B6CC && v_pc <= 0x8025B720 { f_8025b6cc(n); }
                        else                         if v_pc >= 0x8025B754 && v_pc <= 0x8025B7D4 { f_8025b754(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025BC28 {
                    if v_pc < 0x8025B9D0 {
                        if v_pc >= 0x8025B7F4 && v_pc <= 0x8025B86C { f_8025b7f4(n); }
                        else                         if v_pc >= 0x8025B894 && v_pc <= 0x8025B934 { f_8025b894(n); }
                        else                         if v_pc >= 0x8025B940 && v_pc <= 0x8025B9A8 { f_8025b940(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025B9D0 && v_pc <= 0x8025BA50 { f_8025b9d0(n); }
                        else                         if v_pc >= 0x8025BA60 && v_pc <= 0x8025BA90 { f_8025ba60(n); }
                        else                         if v_pc >= 0x8025BAF8 && v_pc <= 0x8025BB50 { f_8025baf8(n); }
                        else                         if v_pc >= 0x8025BB80 && v_pc <= 0x8025BC18 { f_8025bb80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025BE18 {
                        if v_pc >= 0x8025BC28 && v_pc <= 0x8025BC6C { f_8025bc28(n); }
                        else                         if v_pc >= 0x8025BC80 && v_pc <= 0x8025BC80 { f_8025bc80(n); }
                        else                         if v_pc >= 0x8025BD00 && v_pc <= 0x8025BD98 { f_8025bd00(n); }
                        else                         if v_pc >= 0x8025BDA0 && v_pc <= 0x8025BE10 { f_8025bda0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025BE18 && v_pc <= 0x8025BE6C { f_8025be18(n); }
                        else                         if v_pc >= 0x8025BE78 && v_pc <= 0x8025BED4 { f_8025be78(n); }
                        else                         if v_pc >= 0x8025BEF8 && v_pc <= 0x8025BF90 { f_8025bef8(n); }
                        else                         if v_pc >= 0x8025BF98 && v_pc <= 0x8025BFF4 { f_8025bf98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8025A008 || nxt > 0x8025BFF4 { return; }
    }
}

pub fn f_8025a008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A008 => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r[5] | n.r[1];
                if b_taken {
                    cur_pc = 0x8025A030;
                } else {
                    cur_pc = 0x8025A018;
                }
            }
            0x8025A018 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8025A030;
                } else {
                    cur_pc = 0x8025A020;
                }
            }
            0x8025A020 => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(6);
                let b_taken = (n.r[5] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025A018; return; }
                    cur_pc = 0x8025A018;
                } else {
                    cur_pc = 0x8025A030;
                }
            }
            0x8025A030 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[24] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025A040u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B498; return;
            }
            0x8025A040 => {
                cyc += 5;
                n.fpu_mtc1(8, n.r[2] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                cur_pc = 0x8025A050;
            }
            0x8025A050 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B054; return;
                } else {
                    cur_pc = 0x8025A05C;
                }
            }
            0x8025A05C => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8025A078;
                } else {
                    cur_pc = 0x8025A068;
                }
            }
            0x8025A068 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A454; return;
                } else {
                    cur_pc = 0x8025A070;
                }
            }
            0x8025A070 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A4A8; return;
                } else {
                    cur_pc = 0x8025A078;
                }
            }
            0x8025A078 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x72CC));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[25] = n.r8(n.r[9] as u32) as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x60u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A438; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A09C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a09c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A09C => {
                cyc += 6;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_sub(0x72C8)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025A0B4 => {
                cyc += 5;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x3E), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A0C8;
                }
            }
            0x8025A0C8 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = 0x1u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A0E0;
                }
            }
            0x8025A0E0 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[12] = 0x2u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A0F8;
                }
            }
            0x8025A0F8 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[13] = 0x3u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A110;
                }
            }
            0x8025A110 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[14] = 0x4u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A128;
                }
            }
            0x8025A128 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[15] = 0x5u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A140; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A140 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[24] = 0x6u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A158;
                }
            }
            0x8025A158 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[8] = 0x7u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A170;
                }
            }
            0x8025A170 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[9] = 0x8u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A188;
                }
            }
            0x8025A188 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[25] = 0x9u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1A0;
                }
            }
            0x8025A1A0 => {
                cyc += 3;
                n.r[10] = 0xAu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1AC;
                }
            }
            0x8025A1AC => {
                cyc += 3;
                n.r[11] = 0xBu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1B8;
                }
            }
            0x8025A1B8 => {
                cyc += 3;
                n.r[12] = 0xCu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1C4;
                }
            }
            0x8025A1C4 => {
                cyc += 3;
                n.r[13] = 0xDu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1D0;
                }
            }
            0x8025A1D0 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7148));
                n.r[14] = 0xEu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A1E8;
                }
            }
            0x8025A1E8 => {
                cyc += 3;
                n.r[15] = 0xFu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A1F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a1f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A1F4 => {
                cyc += 3;
                n.r[24] = 0x10u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A200;
                }
            }
            0x8025A200 => {
                cyc += 3;
                n.r[8] = 0x11u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A20C;
                }
            }
            0x8025A20C => {
                cyc += 3;
                n.r[9] = 0x12u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A218;
                }
            }
            0x8025A218 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x7144));
                n.r[25] = 0x13u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A230;
                }
            }
            0x8025A230 => {
                cyc += 3;
                n.r[10] = 0x14u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A23C;
                }
            }
            0x8025A23C => {
                cyc += 3;
                n.r[11] = 0x15u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A248;
                }
            }
            0x8025A248 => {
                cyc += 3;
                n.r[12] = 0x16u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A254;
                }
            }
            0x8025A254 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x7140));
                n.r[13] = 0x17u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A26C;
                }
            }
            0x8025A26C => {
                cyc += 3;
                n.r[14] = 0x18u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A278;
                }
            }
            0x8025A278 => {
                cyc += 3;
                n.r[15] = 0x19u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A284; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A284 => {
                cyc += 3;
                n.r[24] = 0x1Au64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A290;
                }
            }
            0x8025A290 => {
                cyc += 3;
                n.r[8] = 0x1Bu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A29C;
                }
            }
            0x8025A29C => {
                cyc += 3;
                n.r[9] = 0x1Cu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2A8;
                }
            }
            0x8025A2A8 => {
                cyc += 3;
                n.r[25] = 0x1Du64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2B4;
                }
            }
            0x8025A2B4 => {
                cyc += 3;
                n.r[10] = 0x1Eu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2C0;
                }
            }
            0x8025A2C0 => {
                cyc += 3;
                n.r[11] = 0x1Fu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2CC;
                }
            }
            0x8025A2CC => {
                cyc += 3;
                n.r[12] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2D8;
                }
            }
            0x8025A2D8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x713C));
                n.r[13] = 0x21u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2F0;
                }
            }
            0x8025A2F0 => {
                cyc += 3;
                n.r[14] = 0x22u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A2FC;
                }
            }
            0x8025A2FC => {
                cyc += 3;
                n.r[15] = 0x23u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A308; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a308(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A308 => {
                cyc += 3;
                n.r[24] = 0x24u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A314;
                }
            }
            0x8025A314 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[8] = 0x26u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A32C;
                }
            }
            0x8025A32C => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[9] = 0x27u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A344;
                }
            }
            0x8025A344 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7138));
                n.r[25] = 0x28u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A35C;
                }
            }
            0x8025A35C => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[10] = 0x29u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A374;
                }
            }
            0x8025A374 => {
                cyc += 3;
                n.r[11] = 0x2Au64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A380;
                }
            }
            0x8025A380 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[12] = 0x2Bu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    cur_pc = 0x8025A398;
                }
            }
            0x8025A398 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x7134));
                n.r[13] = 0x2Cu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A3B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a3b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A3B0 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[14] = 0x2Du64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A3C8;
                }
            }
            0x8025A3C8 => {
                cyc += 6;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = 0x2Eu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A3E0;
                }
            }
            0x8025A3E0 => {
                cyc += 3;
                n.r[24] = 0x2Fu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A3EC;
                }
            }
            0x8025A3EC => {
                cyc += 3;
                n.r[8] = 0x30u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A3F8;
                }
            }
            0x8025A3F8 => {
                cyc += 3;
                n.r[9] = 0x31u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A404;
                }
            }
            0x8025A404 => {
                cyc += 3;
                n.r[25] = 0x32u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A410;
                }
            }
            0x8025A410 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7130));
                n.w16((n.r[29] as u32).wrapping_add(0x3E), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A424;
                }
            }
            0x8025A424 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFDD4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x8025A444;
                } else {
                    cur_pc = 0x8025A438;
                }
            }
            0x8025A438 => {
                cyc += 4;
                n.fpu_mtc1(16, 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x3E), 0u64 as u16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                cur_pc = 0x8025A444;
            }
            0x8025A444 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xF4C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A4A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A454; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A454 => {
                cyc += 8;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[1] = if (n.r[24] as i64) < (512i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025A480;
                } else {
                    cur_pc = 0x8025A474;
                }
            }
            0x8025A474 => {
                cyc += 3;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xD4C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x8025A4A8;
                } else {
                    cur_pc = 0x8025A480;
                }
            }
            0x8025A480 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0x1001u64;
                n.r[25] = n.r16(n.r[9] as u32) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025A4A0;
                } else {
                    cur_pc = 0x8025A494;
                }
            }
            0x8025A494 => {
                cyc += 3;
                n.r[10] = 0xF7Du64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x8025A4A8;
                } else {
                    cur_pc = 0x8025A4A0;
                }
            }
            0x8025A4A0 => {
                cyc += 3;
                n.r[11] = 0xD4Cu64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[11] as u16);
                cur_pc = 0x8025A4A8;
            }
            0x8025A4A8 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A4F8; return;
                } else {
                    cur_pc = 0x8025A4B8;
                }
            }
            0x8025A4B8 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8025A4E0;
                } else {
                    cur_pc = 0x8025A4C4;
                }
            }
            0x8025A4C4 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 8, 4, 6);
                n.fpu_s(1, 16, 10, 8);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x54));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A4F8; return;
                } else {
                    cur_pc = 0x8025A4E0;
                }
            }
            0x8025A4E0 => {
                cyc += 7;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 6, 18, 4);
                n.fpu_s(0, 8, 10, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.cycles = cyc; n.pc = 0x8025A4F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a4f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A4F8 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8025A514;
                } else {
                    cur_pc = 0x8025A504;
                }
            }
            0x8025A504 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x8025A520;
                } else {
                    cur_pc = 0x8025A514;
                }
            }
            0x8025A514 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                cur_pc = 0x8025A520;
            }
            0x8025A520 => {
                cyc += 8;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x736C)) as u64;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AEAC; return;
                } else {
                    cur_pc = 0x8025A540;
                }
            }
            0x8025A540 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x7370)) as u64;
                let b_taken = n.r[13] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AEAC; return;
                } else {
                    cur_pc = 0x8025A554;
                }
            }
            0x8025A554 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x7374)) as u64;
                let b_taken = n.r[14] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AEAC; return;
                } else {
                    cur_pc = 0x8025A568;
                }
            }
            0x8025A568 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A598; return;
                } else {
                    cur_pc = 0x8025A574;
                }
            }
            0x8025A574 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A598; return;
                } else {
                    cur_pc = 0x8025A580;
                }
            }
            0x8025A580 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A598; return;
                } else {
                    cur_pc = 0x8025A58C;
                }
            }
            0x8025A58C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AEAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025A598; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a598(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A598 => {
                cyc += 33;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(18);
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[24] as u32, n.r[11] as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025A618; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a618(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A618 => {
                cyc += 33;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u16);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x6), 0u64 as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025A698; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a698(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A698 => {
                cyc += 33;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = 0x3E0u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0xA), n.r[11] as u16);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x6B)) as u64;
                n.r[9] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[25] as u32).wrapping_add(0xC), n.r[15] as u8);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                n.r[24] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025A718; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a718(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A718 => {
                cyc += 33;
                n.w8((n.r[14] as u32).wrapping_add(0xD), n.r[10] as u8);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[12] as u32).wrapping_add(0xE), n.r[9] as u8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[13] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xF), n.r[24] as u8);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(0, 6, 4, 10);
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025A798; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a798(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A798 => {
                cyc += 33;
                n.fpu_s(13, 8, 6, 0);
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = n.fpu_mfc1(8);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7388), n.r[9] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[24] as u32, n.r[10] as u16);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[11] as u16);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025A818; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a818(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A818 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u16);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x6), 0u64 as u16);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = 0x3E0u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x8), n.r[8] as u16);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025A898; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a898(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A898 => {
                cyc += 33;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = 0x3E0u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0xA), n.r[15] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[25] as u32).wrapping_add(0xC), n.r[11] as u8);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x7F)) as u64;
                n.r[12] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[24] as u32).wrapping_add(0xD), n.r[9] as u8);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.cycles = cyc; n.pc = 0x8025A918; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a918(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A918 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x83)) as u64;
                n.r[10] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[8] as u32).wrapping_add(0xE), n.r[13] as u8);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                n.r[14] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0xF), n.r[12] as u8);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(0, 4, 16, 18);
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.fpu_s(13, 10, 4, 0);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025A998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025a998(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025A998 => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[9] = n.fpu_mfc1(10);
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7388), n.r[13] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[12] as u32, n.r[9] as u16);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025AA18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025aa18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AA18 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x6), 0u64 as u16);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = 0x3E0u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x8), n.r[24] as u16);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025AA98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025aa98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AA98 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x8B)) as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC), n.r[13] as u8);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x8F)) as u64;
                n.r[9] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[15] as u32).wrapping_add(0xD), n.r[25] as u8);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025AB18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ab18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AB18 => {
                cyc += 33;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[8] as u32).wrapping_add(0xE), n.r[10] as u8);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0xF), n.r[9] as u8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[25] = n.fpu_mfc1(8);
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025AB98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ab98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AB98 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7388), n.r[10] as u32);
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[9] as u32, n.r[25] as u16);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u16);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025AC18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ac18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AC18 => {
                cyc += 33;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x6), 0u64 as u16);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025AC98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ac98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AC98 => {
                cyc += 33;
                n.w16((n.r[13] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC), n.r[10] as u8);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[12] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[8] as u32).wrapping_add(0xD), n.r[24] as u8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025AD18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ad18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AD18 => {
                cyc += 33;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xA3)) as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[9] as u32).wrapping_add(0xE), n.r[25] as u8);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5348)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xA7)) as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[15] as u32).wrapping_add(0xF), n.r[12] as u8);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7388)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7388), n.r[25] as u32);
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x6B)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025ADB4; return;
                } else {
                    cur_pc = 0x8025AD9C;
                }
            }
            0x8025AD9C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025ADB4; return;
                } else {
                    cur_pc = 0x8025ADA8;
                }
            }
            0x8025ADA8 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025ADE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025ADB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025adb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025ADB4 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[24] as u32) as u64;
                n.r[1] = 0x8000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w16(n.r[24] as u32, n.r[9] as u16);
                cur_pc = 0x8025ADE4;
            }
            0x8025ADE4 => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8025AE10u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as u64;
                n.cycles = cyc; n.pc = 0x8025B0B8; return;
            }
            0x8025AE10 => {
                cyc += 19;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5340)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[2] as u32);
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x5350)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x738C), n.r[24] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AE7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025AE5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ae5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AE5C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8D20)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8D0C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8CE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025AE7Cu64;
                n.r[7] = 0x1B3u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025AE7C => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x5350)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x738C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8025AEAC;
                } else {
                    cur_pc = 0x8025AE98;
                }
            }
            0x8025AE98 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D2C)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[31] = 0xFFFFFFFF8025AEACu64;
                n.r[6] = n.r[10];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025AEAC => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AF08; return;
                } else {
                    cur_pc = 0x8025AEBC;
                }
            }
            0x8025AEBC => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8025AEE8;
                } else {
                    cur_pc = 0x8025AEC8;
                }
            }
            0x8025AEC8 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 4, 16, 18);
                n.fpu_s(1, 10, 18, 4);
                n.fpu_s(0, 8, 6, 10);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x54));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AF8C; return;
                } else {
                    cur_pc = 0x8025AEE8;
                }
            }
            0x8025AEE8 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 4, 16, 18);
                n.fpu_s(1, 6, 18, 4);
                n.fpu_s(1, 8, 10, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x54));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AF8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025AF08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025af08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AF08 => {
                cyc += 8;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x7374)) as u64;
                let b_taken = n.r[11] == n.r[9];
                if b_taken {
                    cur_pc = 0x8025AF8C;
                } else {
                    cur_pc = 0x8025AF28;
                }
            }
            0x8025AF28 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8025AF58;
                } else {
                    cur_pc = 0x8025AF34;
                }
            }
            0x8025AF34 => {
                cyc += 10;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x737C));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 4, 16, 18);
                n.fpu_s(0, 6, 10, 4);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x54));
                cur_pc = 0x8025AF58;
            }
            0x8025AF58 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8025AF8C;
                } else {
                    cur_pc = 0x8025AF64;
                }
            }
            0x8025AF64 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x737C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(1, 4, 10, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x54));
                cur_pc = 0x8025AF8C;
            }
            0x8025AF8C => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x67)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AFF0; return;
                } else {
                    cur_pc = 0x8025AF98;
                }
            }
            0x8025AF98 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025AFCC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025AFA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025afa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025AFA4 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFEu64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[24] = n.r16(n.r[9] as u32) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B048; return;
                } else {
                    cur_pc = 0x8025AFC0;
                }
            }
            0x8025AFC0 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B048; return;
                } else {
                    cur_pc = 0x8025AFCC;
                }
            }
            0x8025AFCC => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                n.r[10] = n.r8(n.r[12] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B048; return;
                } else {
                    cur_pc = 0x8025AFE4;
                }
            }
            0x8025AFE4 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B048; return;
                } else {
                    cur_pc = 0x8025AFF0;
                }
            }
            0x8025AFF0 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B024;
                } else {
                    cur_pc = 0x8025AFFC;
                }
            }
            0x8025AFFC => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[11];
                if b_taken {
                    cur_pc = 0x8025B014;
                } else {
                    cur_pc = 0x8025B00C;
                }
            }
            0x8025B00C => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[9] as u8);
                cur_pc = 0x8025B014;
            }
            0x8025B014 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B048; return;
                } else {
                    cur_pc = 0x8025B024;
                }
            }
            0x8025B024 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B03C; return;
                } else {
                    cur_pc = 0x8025B034;
                }
            }
            0x8025B034 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x8025B03C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b03c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B03C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                cur_pc = 0x8025B048;
            }
            0x8025B048 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025A05C; return;
                } else {
                    cur_pc = 0x8025B054;
                }
            }
            0x8025B054 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B070 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8025B078;
            }
            0x8025B078 => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5360), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53B0), 0u64 as u16);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B078; return; }
                    cur_pc = 0x8025B078;
                } else {
                    cur_pc = 0x8025B0B0;
                }
            }
            0x8025B0B0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B0B8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1B), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x8025B0CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b0cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B0CC => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x53B0)) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x8025B0F8;
                } else {
                    cur_pc = 0x8025B0EC;
                }
            }
            0x8025B0EC => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1B), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8025B104;
                } else {
                    cur_pc = 0x8025B0F8;
                }
            }
            0x8025B0F8 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                cur_pc = 0x8025B104;
            }
            0x8025B104 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B120;
                } else {
                    cur_pc = 0x8025B114;
                }
            }
            0x8025B114 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B0CC; return; }
                    cur_pc = 0x8025B0CC;
                } else {
                    cur_pc = 0x8025B120;
                }
            }
            0x8025B120 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B1B8; return;
                } else {
                    cur_pc = 0x8025B12C;
                }
            }
            0x8025B12C => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B1B8; return;
                } else {
                    cur_pc = 0x8025B134;
                }
            }
            0x8025B134 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x53B0)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B190; return;
                } else {
                    cur_pc = 0x8025B150;
                }
            }
            0x8025B150 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCAF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[31] = 0xFFFFFFFF8025B16Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802A1040; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b16c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B16C => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1B), n.r[12] as u8);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53B0), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x8025B19C;
                } else {
                    cur_pc = 0x8025B190;
                }
            }
            0x8025B190 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                cur_pc = 0x8025B19C;
            }
            0x8025B19C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B1B8;
                } else {
                    cur_pc = 0x8025B1AC;
                }
            }
            0x8025B1AC => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B134; return;
                } else {
                    cur_pc = 0x8025B1B8;
                }
            }
            0x8025B1B8 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B24C; return;
                } else {
                    cur_pc = 0x8025B1C4;
                }
            }
            0x8025B1C4 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B24C; return;
                } else {
                    cur_pc = 0x8025B1CC;
                }
            }
            0x8025B1CC => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x5360)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B224; return;
                } else {
                    cur_pc = 0x8025B1E4;
                }
            }
            0x8025B1E4 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCAF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 9) as i32 as i64 as u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[31] = 0xFFFFFFFF8025B200u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802A1040; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B200 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1B), n.r[24] as u8);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x53B0), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x8025B230;
                } else {
                    cur_pc = 0x8025B224;
                }
            }
            0x8025B224 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                cur_pc = 0x8025B230;
            }
            0x8025B230 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B24C;
                } else {
                    cur_pc = 0x8025B240;
                }
            }
            0x8025B240 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B1CC; return;
                } else {
                    cur_pc = 0x8025B24C;
                }
            }
            0x8025B24C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8025B278;
                } else {
                    cur_pc = 0x8025B258;
                }
            }
            0x8025B258 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8F14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8F0C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8EE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025B278u64;
                n.r[7] = 0x51u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025B278 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B298; return;
                } else {
                    cur_pc = 0x8025B284;
                }
            }
            0x8025B284 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x3u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5360), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x8025B298; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b298(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B298 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCAF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 9) as i32 as i64 as u64;
                n.r[2] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B2B8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8025B2C0;
            }
            0x8025B2C0 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5360)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B2E4;
                } else {
                    cur_pc = 0x8025B2DC;
                }
            }
            0x8025B2DC => {
                cyc += 3;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[8] as u8);
                cur_pc = 0x8025B2E4;
            }
            0x8025B2E4 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (80i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B2C0; return; }
                    cur_pc = 0x8025B2C0;
                } else {
                    cur_pc = 0x8025B2F8;
                }
            }
            0x8025B2F8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B300 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                let b_taken = n.r[4] == 0u64;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B35C; return;
                } else {
                    cur_pc = 0x8025B310;
                }
            }
            0x8025B310 => {
                cyc += 3;
                n.r[14] = n.r8(n.r[4] as u32) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B35C; return;
                } else {
                    cur_pc = 0x8025B31C;
                }
            }
            0x8025B31C => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x2Au64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B340; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B334 => {
                cyc += 4;
                n.r[8] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[9] as u32);
                cur_pc = 0x8025B340;
            }
            0x8025B340 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B31C; return;
                } else {
                    cur_pc = 0x8025B35C;
                }
            }
            0x8025B35C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B370 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                let b_taken = n.r[4] == 0u64;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B3DC; return;
                } else {
                    cur_pc = 0x8025B380;
                }
            }
            0x8025B380 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[1] = 0xFFEu64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B3DC; return;
                } else {
                    cur_pc = 0x8025B390;
                }
            }
            0x8025B390 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x1000u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B3B8; return;
                } else {
                    cur_pc = 0x8025B3AC;
                }
            }
            0x8025B3AC => {
                cyc += 4;
                n.r[9] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8025B3B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b3b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B3B8 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFEu64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B390; return;
                } else {
                    cur_pc = 0x8025B3DC;
                }
            }
            0x8025B3DC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B3F0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF8025B40Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x8025B40C => {
                cyc += 4;
                n.r[16] = n.r[2];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF8025B41Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x8025B41C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[16];
                if b_taken {
                    cur_pc = 0x8025B42C;
                } else {
                    cur_pc = 0x8025B424;
                }
            }
            0x8025B424 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B484; return;
                } else {
                    cur_pc = 0x8025B42C;
                }
            }
            0x8025B42C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B480; return;
                } else {
                    cur_pc = 0x8025B43C;
                }
            }
            0x8025B43C => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                let b_taken = n.r[8] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B468; return;
                } else {
                    cur_pc = 0x8025B460;
                }
            }
            0x8025B460 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B484; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B468; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b468(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B468 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B43C; return;
                } else {
                    cur_pc = 0x8025B480;
                }
            }
            0x8025B480 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8025B484;
            }
            0x8025B484 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B498 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[31] = 0xFFFFFFFF8025B4C0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x8025B4C0 => {
                cyc += 15;
                n.r[16] = n.r[2];
                n.r[15] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8C84)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.fpu_lwc1(4, n.r[14] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_s(2, 10, 4, 8);
                n.fpu_w(32, 4, 6);
                let b_taken = (n.r[24] as i64) >= 0;
                n.fpu_s(0, 18, 10, 16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B50C; return;
                } else {
                    cur_pc = 0x8025B4FC;
                }
            }
            0x8025B4FC => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 8);
                n.cycles = cyc; n.pc = 0x8025B50C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b50c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B50C => {
                cyc += 19;
                n.fpu_s(2, 10, 18, 4);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 10, 0);
                n.fpu_mtc1(18, n.r[25] as u32);
                n.fpu_d(3, 8, 16, 6);
                n.fpu_w(33, 4, 18);
                n.fpu_d(1, 10, 4, 8);
                n.fpu_d(13, 16, 10, 0);
                n.r[9] = n.fpu_mfc1(16);
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[9] as u16);
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B558 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B5B4; return;
                } else {
                    cur_pc = 0x8025B56C;
                }
            }
            0x8025B56C => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[25] as u32) as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5458), n.r[8] as u8);
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[13] as u32) as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = if (n.r[11] as i64) < (255i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B5B4; return;
                } else {
                    cur_pc = 0x8025B5AC;
                }
            }
            0x8025B5AC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B56C; return; }
                    cur_pc = 0x8025B56C;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B5B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b5b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B5B4 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5458), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5458)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B5D4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x8025B5F8;
            }
            0x8025B5F8 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0x1003u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r16(n.r[25] as u32) as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x1004u64;
                if b_taken {
                    cur_pc = 0x8025B628;
                } else {
                    cur_pc = 0x8025B618;
                }
            }
            0x8025B618 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B6A4; return;
                } else {
                    cur_pc = 0x8025B620;
                }
            }
            0x8025B620 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B720; return;
                } else {
                    cur_pc = 0x8025B628;
                }
            }
            0x8025B628 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.r[1] = 0xFFEu64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B640; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B640 => {
                cyc += 23;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[13] as u32) as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[15] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[14] as u32) as u64;
                n.r[1] = 0xFFEu64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B640; return; }
                    cur_pc = 0x8025B640;
                } else {
                    cur_pc = 0x8025B69C;
                }
            }
            0x8025B69C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B754; return;
                } else {
                    cur_pc = 0x8025B6A4;
                }
            }
            0x8025B6A4 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8F1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025B6B8u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x8025B6B8 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B6CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b6cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B6CC => {
                cyc += 19;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x34)) as u64;
                n.r[24] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[12] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B6CC; return; }
                    cur_pc = 0x8025B6CC;
                } else {
                    cur_pc = 0x8025B718;
                }
            }
            0x8025B718 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B754; return;
                } else {
                    cur_pc = 0x8025B720;
                }
            }
            0x8025B720 => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[12] as u32) as u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, n.r[14] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8025B754; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b754(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B754 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFEu64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[9] as u32) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B5F8; return;
                } else {
                    cur_pc = 0x8025B780;
                }
            }
            0x8025B780 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = 0xFFEu64;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B7AC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025B7C4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x8025B7C4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B8EC; return;
                } else {
                    cur_pc = 0x8025B7D4;
                }
            }
            0x8025B7D4 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x1Bu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B86C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B7F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b7f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B7F4 => {
                cyc += 6;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[1] as u32).wrapping_sub(0x70E0)) as i32 as i64 as u64;
                let j_tgt = n.r[9] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B80C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1002u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B8C8; return;
                } else {
                    cur_pc = 0x8025B828;
                }
            }
            0x8025B828 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x3Cu64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B8C8; return;
                } else {
                    cur_pc = 0x8025B844;
                }
            }
            0x8025B844 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[10] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B8C8; return;
                } else {
                    cur_pc = 0x8025B86C;
                }
            }
            0x8025B86C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[13] as u32) as u64;
                n.r[8] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFD9)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B8C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025B894; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B894 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x3Du64;
                n.r[11] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x8025B8C8;
                } else {
                    cur_pc = 0x8025B8B0;
                }
            }
            0x8025B8B0 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x3Eu64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[10] as u16);
                cur_pc = 0x8025B8C8;
            }
            0x8025B8C8 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025B8DCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x8025B8DC => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025B7D4; return;
                } else {
                    cur_pc = 0x8025B8EC;
                }
            }
            0x8025B8EC => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFEu64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5558), n.r[8] as u16);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5558)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025B918 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025B934u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x8025B370; return;
            }
            0x8025B934 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF8025B940u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B370; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b940(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B940 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025B9A8;
                } else {
                    cur_pc = 0x8025B950;
                }
            }
            0x8025B950 => {
                cyc += 18;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, n.r[9] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF8025B998u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8025B370; return;
            }
            0x8025B998 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025B950; return; }
                    cur_pc = 0x8025B950;
                } else {
                    cur_pc = 0x8025B9A8;
                }
            }
            0x8025B9A8 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFEu64;
                n.r[9] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, n.r[11] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025b9d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025B9D0 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = 0x6B0000u64;
                n.r[15] = 0x6B0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF9F10)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = n.r[14];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = 0x9u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8025BA28u64;
                n.r[5] = n.r[25];
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x8025BA28 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025BA50u64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            0x8025BA50 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BA90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025BA60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ba60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BA60 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x140C)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x140E)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025BA60; return; }
                    cur_pc = 0x8025BA60;
                } else {
                    cur_pc = 0x8025BA90;
                }
            }
            0x8025BA90 => {
                cyc += 26;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A04), n.r[11] as u16);
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[12] as u16);
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6998), n.r[13] as u32);
                n.r[15] = n.r8((n.r[10] as u32).wrapping_add(0xA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0xB)) as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x140E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x698C), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69AC), n.r[8] as u32);
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x140C)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF8025BAF8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025baf8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BAF8 => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69AC)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69B0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6994), 0u32);
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69A0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69B4), n.r[15] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025BB38 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6990), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0x69A8), n.r[14] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025BB50 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6998), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6994), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5588)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69AC), n.r[15] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x8025BB80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bb80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BB80 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8CB0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8025BBACu64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x8025BBAC => {
                cyc += 15;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6994)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69AC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5580), n.r[2] as u8);
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x69A0), n.r[11] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025BBE8 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x69A8)) as u64;
                n.r[5] = ((n.r[5] as u32) << 24) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 24) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 24) as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 24) as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[4] = n.r[4] & 0xFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BD6C; return;
                } else {
                    cur_pc = 0x8025BC08;
                }
            }
            0x8025BC08 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x69A4)) as u64;
                let b_taken = n.r[4] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BC6C; return;
                } else {
                    cur_pc = 0x8025BC18;
                }
            }
            0x8025BC18 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x69A6)) as i8 as i64 as u64;
                let b_taken = n.r[5] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BC6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025BC28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bc28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BC28 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x69A7)) as i8 as i64 as u64;
                let b_taken = n.r[6] != n.r[25];
                if b_taken {
                    cur_pc = 0x8025BC6C;
                } else {
                    cur_pc = 0x8025BC38;
                }
            }
            0x8025BC38 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x699C)) as i32 as i64 as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025BC6C;
                } else {
                    cur_pc = 0x8025BC4C;
                }
            }
            0x8025BC4C => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8025BC6C;
                } else {
                    cur_pc = 0x8025BC64;
                }
            }
            0x8025BC64 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BD54; return;
                } else {
                    cur_pc = 0x8025BC6C;
                }
            }
            0x8025BC6C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (1024i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BD74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025BC80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bc80(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BC80 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x69A4)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x69A4)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as i32) >> 8) as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5588), n.r[13] as u8);
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x69A6)) as i8 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5589), n.r[24] as u8);
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x69A7)) as i8 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025BD00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bd00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BD00 => {
                cyc += 21;
                n.w8((n.r[1] as u32).wrapping_add(0x558B), n.r[10] as u8);
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x699C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x558C), n.r[9] as u8);
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6990)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x558A), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6990), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x699C), 0u32);
                if b_taken {
                    cur_pc = 0x8025BD74;
                } else {
                    cur_pc = 0x8025BD54;
                }
            }
            0x8025BD54 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x699C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x699C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8025BD74;
                } else {
                    cur_pc = 0x8025BD6C;
                }
            }
            0x8025BD6C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x699C), 0u32);
                cur_pc = 0x8025BD74;
            }
            0x8025BD74 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x69A4), n.r[4] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x69A6), n.r[5] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x69A7), n.r[6] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0x69A8), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025BD98 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x698C)) as u64;
                n.cycles = cyc; n.pc = 0x8025BDA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BDA0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BDB4;
                }
            }
            0x8025BDB4 => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x7018)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025BDCC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BDD8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B40D4; return;
            }
            0x8025BDD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BDE0u64;
                n.cycles = cyc; n.pc = 0x802B2D7C; return;
            }
            0x8025BDE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BDE8;
                }
            }
            0x8025BDE8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BDF4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AFC28; return;
            }
            0x8025BDF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BDFC;
                }
            }
            0x8025BDFC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE08u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B0D70; return;
            }
            0x8025BE08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE10u64;
                n.cycles = cyc; n.pc = 0x802AFFD4; return;
            }
            0x8025BE10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025BE18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025be18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BE18 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE24u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B2988; return;
            }
            0x8025BE24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE2Cu64;
                n.cycles = cyc; n.pc = 0x802B1228; return;
            }
            0x8025BE2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BE34;
                }
            }
            0x8025BE34 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE40u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D2524; return;
            }
            0x8025BE40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE48u64;
                n.cycles = cyc; n.pc = 0x802D0C68; return;
            }
            0x8025BE48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BE50;
                }
            }
            0x8025BE50 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE5Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B58C8; return;
            }
            0x8025BE5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE64u64;
                n.cycles = cyc; n.pc = 0x802B448C; return;
            }
            0x8025BE64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BEB8; return;
                } else {
                    cur_pc = 0x8025BE6C;
                }
            }
            0x8025BE6C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE78u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B7308; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025be78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BE78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE80u64;
                n.cycles = cyc; n.pc = 0x802B5CD8; return;
            }
            0x8025BE80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025BEB8;
                } else {
                    cur_pc = 0x8025BE88;
                }
            }
            0x8025BE88 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BE94u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C80A0; return;
            }
            0x8025BE94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BE9Cu64;
                n.cycles = cyc; n.pc = 0x802C5714; return;
            }
            0x8025BE9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025BEB8;
                } else {
                    cur_pc = 0x8025BEA4;
                }
            }
            0x8025BEA4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025BEB0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x69B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CB660; return;
            }
            0x8025BEB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BEB8u64;
                n.cycles = cyc; n.pc = 0x802C9F54; return;
            }
            0x8025BEB8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x698C)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8025BED4;
                } else {
                    cur_pc = 0x8025BEC8;
                }
            }
            0x8025BEC8 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49E8), n.r[24] as u32);
                cur_pc = 0x8025BED4;
            }
            0x8025BED4 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x698C)) as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4456), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69B4), 0u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BEF8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6998)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6994)) as i32 as i64 as u64;
                cur_pc = 0x8025BF08;
            }
            0x8025BF08 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if (n.r[15] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8025BF60;
                } else {
                    cur_pc = 0x8025BF1C;
                }
            }
            0x8025BF1C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C0F4; return;
                } else {
                    cur_pc = 0x8025BF2C;
                }
            }
            0x8025BF2C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C0F4; return;
                } else {
                    cur_pc = 0x8025BF3C;
                }
            }
            0x8025BF3C => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x440u64;
                if b_taken {
                    cur_pc = 0x8025BF60;
                } else {
                    cur_pc = 0x8025BF58;
                }
            }
            0x8025BF58 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C0F4; return;
                } else {
                    cur_pc = 0x8025BF60;
                }
            }
            0x8025BF60 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BFA8; return;
                } else {
                    cur_pc = 0x8025BF74;
                }
            }
            0x8025BF74 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x440u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BF98; return;
                } else {
                    cur_pc = 0x8025BF90;
                }
            }
            0x8025BF90 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025BFC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025BF98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025bf98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025BF98 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A50)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8025BFC8;
                } else {
                    cur_pc = 0x8025BFA8;
                }
            }
            0x8025BFA8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025BFB8;
                }
            }
            0x8025BFB8 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025BFC8;
                }
            }
            0x8025BFC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025BFD0u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8025BFD0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025BFD8;
                }
            }
            0x8025BFD8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C000; return;
                } else {
                    cur_pc = 0x8025BFF4;
                }
            }
            0x8025BFF4 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C038; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

