// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8026B098 {
            if v_pc < 0x8026A828 {
                if v_pc < 0x8026A448 {
                    if v_pc < 0x8026A204 {
                        if v_pc >= 0x8026A02C && v_pc <= 0x8026A0A0 { f_8026a02c(n); }
                        else                         if v_pc >= 0x8026A0A8 && v_pc <= 0x8026A10C { f_8026a0a8(n); }
                        else                         if v_pc >= 0x8026A158 && v_pc <= 0x8026A184 { f_8026a158(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026A204 && v_pc <= 0x8026A204 { f_8026a204(n); }
                        else                         if v_pc >= 0x8026A284 && v_pc <= 0x8026A2F8 { f_8026a284(n); }
                        else                         if v_pc >= 0x8026A314 && v_pc <= 0x8026A3AC { f_8026a314(n); }
                        else                         if v_pc >= 0x8026A3B0 && v_pc <= 0x8026A43C { f_8026a3b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026A610 {
                        if v_pc >= 0x8026A448 && v_pc <= 0x8026A4B4 { f_8026a448(n); }
                        else                         if v_pc >= 0x8026A4F8 && v_pc <= 0x8026A560 { f_8026a4f8(n); }
                        else                         if v_pc >= 0x8026A59C && v_pc <= 0x8026A608 { f_8026a59c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026A610 && v_pc <= 0x8026A678 { f_8026a610(n); }
                        else                         if v_pc >= 0x8026A69C && v_pc <= 0x8026A6D4 { f_8026a69c(n); }
                        else                         if v_pc >= 0x8026A6F0 && v_pc <= 0x8026A774 { f_8026a6f0(n); }
                        else                         if v_pc >= 0x8026A798 && v_pc <= 0x8026A80C { f_8026a798(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026AC70 {
                    if v_pc < 0x8026A9F8 {
                        if v_pc >= 0x8026A828 && v_pc <= 0x8026A8BC { f_8026a828(n); }
                        else                         if v_pc >= 0x8026A8CC && v_pc <= 0x8026A900 { f_8026a8cc(n); }
                        else                         if v_pc >= 0x8026A960 && v_pc <= 0x8026A9E4 { f_8026a960(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026A9F8 && v_pc <= 0x8026AA74 { f_8026a9f8(n); }
                        else                         if v_pc >= 0x8026AA90 && v_pc <= 0x8026AAE8 { f_8026aa90(n); }
                        else                         if v_pc >= 0x8026AB40 && v_pc <= 0x8026ABBC { f_8026ab40(n); }
                        else                         if v_pc >= 0x8026ABD0 && v_pc <= 0x8026AC58 { f_8026abd0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026AE1C {
                        if v_pc >= 0x8026AC70 && v_pc <= 0x8026ACFC { f_8026ac70(n); }
                        else                         if v_pc >= 0x8026AD04 && v_pc <= 0x8026AD98 { f_8026ad04(n); }
                        else                         if v_pc >= 0x8026ADA8 && v_pc <= 0x8026ADFC { f_8026ada8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026AE1C && v_pc <= 0x8026AE94 { f_8026ae1c(n); }
                        else                         if v_pc >= 0x8026AEC8 && v_pc <= 0x8026AF5C { f_8026aec8(n); }
                        else                         if v_pc >= 0x8026AF6C && v_pc <= 0x8026B010 { f_8026af6c(n); }
                        else                         if v_pc >= 0x8026B020 && v_pc <= 0x8026B08C { f_8026b020(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8026B80C {
                if v_pc < 0x8026B400 {
                    if v_pc < 0x8026B23C {
                        if v_pc >= 0x8026B098 && v_pc <= 0x8026B10C { f_8026b098(n); }
                        else                         if v_pc >= 0x8026B118 && v_pc <= 0x8026B180 { f_8026b118(n); }
                        else                         if v_pc >= 0x8026B1B0 && v_pc <= 0x8026B208 { f_8026b1b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026B23C && v_pc <= 0x8026B29C { f_8026b23c(n); }
                        else                         if v_pc >= 0x8026B2A0 && v_pc <= 0x8026B2D4 { f_8026b2a0(n); }
                        else                         if v_pc >= 0x8026B2DC && v_pc <= 0x8026B34C { f_8026b2dc(n); }
                        else                         if v_pc >= 0x8026B374 && v_pc <= 0x8026B3D4 { f_8026b374(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026B59C {
                        if v_pc >= 0x8026B400 && v_pc <= 0x8026B448 { f_8026b400(n); }
                        else                         if v_pc >= 0x8026B474 && v_pc <= 0x8026B508 { f_8026b474(n); }
                        else                         if v_pc >= 0x8026B51C && v_pc <= 0x8026B548 { f_8026b51c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026B59C && v_pc <= 0x8026B5EC { f_8026b59c(n); }
                        else                         if v_pc >= 0x8026B618 && v_pc <= 0x8026B698 { f_8026b618(n); }
                        else                         if v_pc >= 0x8026B6C8 && v_pc <= 0x8026B754 { f_8026b6c8(n); }
                        else                         if v_pc >= 0x8026B76C && v_pc <= 0x8026B7F0 { f_8026b76c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026BC40 {
                    if v_pc < 0x8026B9D0 {
                        if v_pc >= 0x8026B80C && v_pc <= 0x8026B894 { f_8026b80c(n); }
                        else                         if v_pc >= 0x8026B8A8 && v_pc <= 0x8026B900 { f_8026b8a8(n); }
                        else                         if v_pc >= 0x8026B920 && v_pc <= 0x8026B97C { f_8026b920(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026B9D0 && v_pc <= 0x8026BA60 { f_8026b9d0(n); }
                        else                         if v_pc >= 0x8026BA7C && v_pc <= 0x8026BAD8 { f_8026ba7c(n); }
                        else                         if v_pc >= 0x8026BB08 && v_pc <= 0x8026BB88 { f_8026bb08(n); }
                        else                         if v_pc >= 0x8026BB98 && v_pc <= 0x8026BC30 { f_8026bb98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026BDC0 {
                        if v_pc >= 0x8026BC40 && v_pc <= 0x8026BC8C { f_8026bc40(n); }
                        else                         if v_pc >= 0x8026BCE0 && v_pc <= 0x8026BD70 { f_8026bce0(n); }
                        else                         if v_pc >= 0x8026BD7C && v_pc <= 0x8026BDA4 { f_8026bd7c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026BDC0 && v_pc <= 0x8026BE24 { f_8026bdc0(n); }
                        else                         if v_pc >= 0x8026BE40 && v_pc <= 0x8026BEA4 { f_8026be40(n); }
                        else                         if v_pc >= 0x8026BEC0 && v_pc <= 0x8026BF68 { f_8026bec0(n); }
                        else                         if v_pc >= 0x8026BF70 && v_pc <= 0x8026BFEC { f_8026bf70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8026A02C || nxt > 0x8026BFEC { return; }
    }
}

pub fn f_8026a02c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A02C => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x8026A034;
                }
            }
            0x8026A034 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A03Cu64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026A03C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x8026A044;
                }
            }
            0x8026A044 => {
                cyc += 19;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF9900)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A4), n.r[9] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4A8), 0u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[13] = 0xD5u64;
                n.w16((n.r[24] as u32).wrapping_add(0x296), n.r[13] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8026A098;
                } else {
                    cur_pc = 0x8026A090;
                }
            }
            0x8026A090 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x8026A098;
                }
            }
            0x8026A098 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A0A0u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026A0A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026A0A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a0a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A0A8 => {
                cyc += 19;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF990C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4A4), n.r[25] as u32);
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4A8), 0u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = 0xD3u64;
                n.w16((n.r[13] as u32).wrapping_add(0x296), n.r[12] as u16);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8026A0FC;
                } else {
                    cur_pc = 0x8026A0F4;
                }
            }
            0x8026A0F4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x8026A0FC;
                }
            }
            0x8026A0FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A104u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026A104 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A170; return;
                } else {
                    cur_pc = 0x8026A10C;
                }
            }
            0x8026A10C => {
                cyc += 19;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF9918)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4A4), n.r[10] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4A8), 0u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = 0xD1u64;
                n.w16((n.r[12] as u32).wrapping_add(0x296), n.r[8] as u16);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A160; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026A158; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a158(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A158 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026A170;
                } else {
                    cur_pc = 0x8026A160;
                }
            }
            0x8026A160 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A168u64;
                n.r[4] = 0x8017u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026A168 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A170u64;
                n.cycles = cyc; n.pc = 0x80260DFC; return;
            }
            0x8026A170 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A184 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFB910)) as i32 as i64 as u64;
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
                n.cycles = cyc; n.pc = 0x8026A204; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a204(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A204 => {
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
                n.cycles = cyc; n.pc = 0x8026A284; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A284 => {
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
            0x8026A2E8 => {
                cyc += 5;
                n.fpu_lwc1(4, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x6660));
                n.fpu_s(1, 6, 4, 12);
                cur_pc = 0x8026A2F8;
            }
            0x8026A2F8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_d(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A334; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026A314; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a314(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A314 => {
                cyc += 8;
                n.fpu_lwc1(16, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x6658));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(1, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x8026A370;
                } else {
                    cur_pc = 0x8026A334;
                }
            }
            0x8026A334 => {
                cyc += 8;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x6650));
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8026A370;
                } else {
                    cur_pc = 0x8026A354;
                }
            }
            0x8026A354 => {
                cyc += 8;
                n.fpu_lwc1(4, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x6648));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(0, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, n.r[5] as u32);
                cur_pc = 0x8026A370;
            }
            0x8026A370 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A378 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = 0x5F50000u64;
                n.r[14] = n.r[14] | 0xE100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1), 0u64 as u8);
                cur_pc = 0x8026A390;
            }
            0x8026A390 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1)) as u64;
                n.div(n.r[4] as i32, n.r[15] as i32);
                n.r[24] = n.lo;
                n.w8((n.r[29] as u32).wrapping_add(0x3), n.r[24] as u8);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A3B0; return;
                } else {
                    cur_pc = 0x8026A3AC;
                }
            }
            0x8026A3AC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026A3AC); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a3b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A3B0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026A3C8;
                } else {
                    cur_pc = 0x8026A3BC;
                }
            }
            0x8026A3BC => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026A3C8;
                } else {
                    cur_pc = 0x8026A3C4;
                }
            }
            0x8026A3C4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026A3C4); return;
            }
            0x8026A3C8 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8026A3DC;
                } else {
                    cur_pc = 0x8026A3D0;
                }
            }
            0x8026A3D0 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026A3FC;
                } else {
                    cur_pc = 0x8026A3DC;
                }
            }
            0x8026A3DC => {
                cyc += 9;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[11] = 0x1u64;
                n.r[12] = 0x1u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[10] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2), n.r[11] as u8);
                cur_pc = 0x8026A3FC;
            }
            0x8026A3FC => {
                cyc += 13;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.multu(n.r[13] as u32, n.r[14] as u32);
                n.r[15] = n.lo;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A390; return;
                } else {
                    cur_pc = 0x8026A430;
                }
            }
            0x8026A430 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026A448; return;
                } else {
                    cur_pc = 0x8026A43C;
                }
            }
            0x8026A43C => {
                cyc += 4;
                n.r[9] = 0x30u64;
                n.w8(n.r[5] as u32, n.r[9] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A448; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a448(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A448 => {
                cyc += 3;
                n.w8(n.r[5] as u32, 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A454 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[6] as u32);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[9] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_w(32, 4, 4);
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.fpu_w(32, 8, 8);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF8026A4B4u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x8026A4B4 => {
                cyc += 17;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xAE)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x6640));
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[1] = 0x3F800000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(3, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                n.r[5] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF8026A4F8u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a4f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A4F8 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF8026A50Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8026A50C => {
                cyc += 16;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xB2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x6638));
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.r[7] = 0x3F800000u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(3, 8, 4, 6);
                n.fpu_d(32, 10, 8, 0);
                n.r[5] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8026A54Cu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8026A54C => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = n.r[13];
                n.r[31] = 0xFFFFFFFF8026A560u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8026A560 => {
                cyc += 15;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xAA)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_w(32, 18, 18);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(18);
                n.fpu_w(32, 6, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8026A59Cu64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a59c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A59C => {
                cyc += 5;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = n.r[25];
                n.r[6] = n.r[25];
                n.r[31] = 0xFFFFFFFF8026A5B0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8026A5B0 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026A5BCu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x8026A5BC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A5CC => {
                cyc += 4;
                n.r[14] = ((n.r[6] as i32) >> 3) as i64 as u64;
                n.r[6] = n.r[14];
                n.r[7] = n.r[6];
                cur_pc = 0x8026A5D8;
            }
            0x8026A5D8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026A608;
                } else {
                    cur_pc = 0x8026A5E4;
                }
            }
            0x8026A5E4 => {
                cyc += 9;
                n.r[24] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r[6];
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x8), n.r[24] as u32);
                let b_taken = n.r[7] != 0u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026A5E4; return; }
                    cur_pc = 0x8026A5E4;
                } else {
                    cur_pc = 0x8026A608;
                }
            }
            0x8026A608 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a610(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A610 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[24];
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[13] = n.r[11];
                n.r[12] = ((n.r[11] as i32) >> 31) as i64 as u64;
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[4] = n.r[8];
                n.r[6] = n.r[8];
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF8026A678u64;
                n.r[7] = n.r[9];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x8026A678 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[4] = n.r[14];
                n.r[6] = n.r[14];
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8026A69Cu64;
                n.r[7] = n.r[15];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a69c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A69C => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if n.r[5] < n.r[11] { 1 } else { 0 };
                n.r[4] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026A6C8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DA58C; return;
            }
            0x8026A6C8 => {
                cyc += 3;
                n.fpu_s(6, 20, 0, 0);
                n.r[31] = 0xFFFFFFFF8026A6D4u64;
                n.fpu_s(6, 12, 20, 0);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x8026A6D4 => {
                cyc += 7;
                n.fpu_s(13, 4, 0, 0);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[2] = n.fpu_mfc1(4);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a6f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A6F0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[24];
                n.r[8] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[11];
                n.r[12] = ((n.r[11] as i32) >> 31) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[11] = n.r[24];
                n.r[10] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[4] = n.r[8];
                n.r[6] = n.r[8];
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF8026A774u64;
                n.r[7] = n.r[9];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x8026A774 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[4] = n.r[12];
                n.r[6] = n.r[12];
                n.r[5] = n.r[13];
                n.r[31] = 0xFFFFFFFF8026A798u64;
                n.r[7] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a798(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A798 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[4] = n.r[14];
                n.r[6] = n.r[14];
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8026A7BCu64;
                n.r[7] = n.r[15];
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x8026A7BC => {
                cyc += 17;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[11] { 1 } else { 0 };
                n.r[8] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if n.r[5] < n.r[13] { 1 } else { 0 };
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026A800u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DA58C; return;
            }
            0x8026A800 => {
                cyc += 3;
                n.fpu_s(6, 20, 0, 0);
                n.r[31] = 0xFFFFFFFF8026A80Cu64;
                n.fpu_s(6, 12, 20, 0);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x8026A80C => {
                cyc += 7;
                n.fpu_s(13, 4, 0, 0);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[2] = n.fpu_mfc1(4);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a828(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A828 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4698)) as i32 as i64 as u64;
                n.r[1] = 0x41C60000u64;
                n.r[1] = n.r[1] | 0x4E6Du64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                cur_pc = 0x8026A848;
            }
            0x8026A848 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x3039)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4698), n.r[24] as u32);
                n.r[1] = 0x7FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = n.r[24] & n.r[1];
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0x4F000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.r[1] = 0x3FE00000u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(6, n.r[4] as u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_s(2, 4, 18, 10);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(0, 16, 4, 8);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_d(0, 6, 18, 10);
                cur_pc = 0x8026A8A8;
            }
            0x8026A8A8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_d(13, 4, 6, 0);
                n.r[2] = n.fpu_mfc1(4);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A8BC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF8026A8CCu64;
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a8cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A8CC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4698), n.r[2] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A8E0 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4694)) as i32 as i64 as u64;
                n.r[1] = 0x41C60000u64;
                n.r[1] = n.r[1] | 0x4E6Du64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                cur_pc = 0x8026A900;
            }
            0x8026A900 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x3039)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4694), n.r[24] as u32);
                n.r[1] = 0x7FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = n.r[24] & n.r[1];
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0x4F000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.r[1] = 0x3FE00000u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(6, n.r[4] as u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_s(2, 4, 18, 10);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(0, 16, 4, 8);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_d(0, 6, 18, 10);
                n.cycles = cyc; n.pc = 0x8026A960; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A960 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_d(13, 4, 6, 0);
                n.r[2] = n.fpu_mfc1(4);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A974 => {
                cyc += 5;
                n.r[14] = 0x90000u64;
                n.r[14] = n.r[14] | 0xBA0Du64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x4694), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A988 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4690), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x468F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x468C), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4688), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x4687), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026A9B4 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7430)) as u64;
                cur_pc = 0x8026A9BC;
            }
            0x8026A9BC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[14] = 0xF0000u64;
                n.r[14] = n.r[14] | 0x423Fu64;
                n.r[1] = 0xFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                let b_taken = n.r[15] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8026A9E4;
                } else {
                    cur_pc = 0x8026A9DC;
                }
            }
            0x8026A9DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026A9E4u64;
                n.r[4] = 0x50u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026A9E4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x12u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AA44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026A9F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026a9f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026A9F8 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (1400i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026AA44;
                } else {
                    cur_pc = 0x8026AA10;
                }
            }
            0x8026AA10 => {
                cyc += 8;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[6] = 0x531u64;
                n.r[9] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF8026AA30u64;
                n.r[7] = 0x1061u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x8026AA30 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (130i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026AA44;
                } else {
                    cur_pc = 0x8026AA3C;
                }
            }
            0x8026AA3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026AA44u64;
                n.r[4] = 0x51u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026AA44 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x4687)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[10] == n.r[11];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026AA60;
                } else {
                    cur_pc = 0x8026AA5C;
                }
            }
            0x8026AA5C => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x4688), n.r[11] as u8);
                cur_pc = 0x8026AA60;
            }
            0x8026AA60 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026AA74;
                } else {
                    cur_pc = 0x8026AA70;
                }
            }
            0x8026AA70 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x4687), n.r[12] as u8);
                cur_pc = 0x8026AA74;
            }
            0x8026AA74 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                let b_taken = n.r[14] == n.r[13];
                n.w8((n.r[29] as u32).wrapping_add(0x3B), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026AA90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026aa90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AA90 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x4688)) as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAA8;
                }
            }
            0x8026AAA8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[24] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAB8;
                }
            }
            0x8026AAB8 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAC0;
                }
            }
            0x8026AAC0 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0xFEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAC8;
                }
            }
            0x8026AAC8 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAD0;
                }
            }
            0x8026AAD0 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x7u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAD8;
                }
            }
            0x8026AAD8 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAE0;
                }
            }
            0x8026AAE0 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABBC; return;
                } else {
                    cur_pc = 0x8026AAE8;
                }
            }
            0x8026AAE8 => {
                cyc += 22;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[15] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[7] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[10] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[9] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[5] = n.r[10];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF8026AB40u64;
                n.r[7] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ab40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AB40 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026AB5C;
                } else {
                    cur_pc = 0x8026AB58;
                }
            }
            0x8026AB58 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                cur_pc = 0x8026AB5C;
            }
            0x8026AB5C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026ABBC;
                } else {
                    cur_pc = 0x8026AB6C;
                }
            }
            0x8026AB6C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x4690)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8026ABBC;
                } else {
                    cur_pc = 0x8026AB7C;
                }
            }
            0x8026AB7C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026AB88u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB3C0; return;
            }
            0x8026AB88 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8026ABA0;
                } else {
                    cur_pc = 0x8026AB90;
                }
            }
            0x8026AB90 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x135)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8026ABBC;
                } else {
                    cur_pc = 0x8026ABA0;
                }
            }
            0x8026ABA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026ABA8u64;
                n.r[4] = 0x4Cu64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026ABA8 => {
                cyc += 6;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4690), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[15] as u8);
                cur_pc = 0x8026ABBC;
            }
            0x8026ABBC => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ABE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026ABD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026abd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026ABD0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AA90; return;
                } else {
                    cur_pc = 0x8026ABE4;
                }
            }
            0x8026ABE4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x4690)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026AC08;
                } else {
                    cur_pc = 0x8026ABF4;
                }
            }
            0x8026ABF4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (401i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026AC08;
                } else {
                    cur_pc = 0x8026AC04;
                }
            }
            0x8026AC04 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x4690), 0u64 as u8);
                cur_pc = 0x8026AC08;
            }
            0x8026AC08 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AC34;
                } else {
                    cur_pc = 0x8026AC18;
                }
            }
            0x8026AC18 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3834)) as u64;
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AC34;
                } else {
                    cur_pc = 0x8026AC2C;
                }
            }
            0x8026AC2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026AC34u64;
                n.r[4] = 0x4Du64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026AC34 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AC78; return;
                } else {
                    cur_pc = 0x8026AC44;
                }
            }
            0x8026AC44 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x7u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AC78; return;
                } else {
                    cur_pc = 0x8026AC58;
                }
            }
            0x8026AC58 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (2201i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AC78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026AC70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ac70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AC70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026AC78u64;
                n.r[4] = 0x53u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026AC78 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x468F)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AD14; return;
                } else {
                    cur_pc = 0x8026AC88;
                }
            }
            0x8026AC88 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8026ACD8;
                } else {
                    cur_pc = 0x8026ACB8;
                }
            }
            0x8026ACB8 => {
                cyc += 6;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026ACD8;
                } else {
                    cur_pc = 0x8026ACD0;
                }
            }
            0x8026ACD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8026ACDC;
                } else {
                    cur_pc = 0x8026ACD8;
                }
            }
            0x8026ACD8 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8026ACDC;
            }
            0x8026ACDC => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AD14; return;
                } else {
                    cur_pc = 0x8026ACE4;
                }
            }
            0x8026ACE4 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1468)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AD14; return;
                } else {
                    cur_pc = 0x8026ACF4;
                }
            }
            0x8026ACF4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026ACFCu64;
                n.r[4] = 0x4Eu64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026ACFC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AD0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026AD04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ad04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AD04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026AD0Cu64;
                n.r[4] = 0x4Fu64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8026AD0C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x468F), 0u64 as u8);
                cur_pc = 0x8026AD14;
            }
            0x8026AD14 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026AD30 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                cur_pc = 0x8026AD38;
            }
            0x8026AD38 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2B), 0u64 as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x2104u64;
                if b_taken {
                    cur_pc = 0x8026AD6C;
                } else {
                    cur_pc = 0x8026AD5C;
                }
            }
            0x8026AD5C => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AD6C;
                } else {
                    cur_pc = 0x8026AD64;
                }
            }
            0x8026AD64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF5C; return;
                } else {
                    cur_pc = 0x8026AD6C;
                }
            }
            0x8026AD6C => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4B81)) as u64;
                n.r[1] = if (n.r[10] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AD98;
                } else {
                    cur_pc = 0x8026AD90;
                }
            }
            0x8026AD90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF5C; return;
                } else {
                    cur_pc = 0x8026AD98;
                }
            }
            0x8026AD98 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026ADA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ada8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026ADA8 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x48D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF38; return;
                } else {
                    cur_pc = 0x8026ADDC;
                }
            }
            0x8026ADDC => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF38; return;
                } else {
                    cur_pc = 0x8026ADEC;
                }
            }
            0x8026ADEC => {
                cyc += 4;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AF38; return;
                } else {
                    cur_pc = 0x8026ADFC;
                }
            }
            0x8026ADFC => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                let b_taken = n.r[14] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AEFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026AE1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ae1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AE1C => {
                cyc += 20;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x499A)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4B78)) as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x455E)) as u64;
                n.r[10] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                n.r[13] = if n.r[12] < 0x1u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AEFC; return;
                } else {
                    cur_pc = 0x8026AE6C;
                }
            }
            0x8026AE6C => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AE7C;
                } else {
                    cur_pc = 0x8026AE74;
                }
            }
            0x8026AE74 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AEFC; return;
                } else {
                    cur_pc = 0x8026AE7C;
                }
            }
            0x8026AE7C => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AEC8; return;
                } else {
                    cur_pc = 0x8026AE88;
                }
            }
            0x8026AE88 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026AEC8; return;
                } else {
                    cur_pc = 0x8026AE94;
                }
            }
            0x8026AE94 => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[14] as u32).wrapping_add(0x88)) as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x88), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x8026AEC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026aec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AEC8 => {
                cyc += 11;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r[4] | 0x8000u64;
                n.r[4] = n.r[14];
                n.r[15] = 0x1u64;
                n.r[13] = n.r[4] | 0x2000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x455E), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF8026AEF4u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026AEF4 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2B), n.r[9] as u8);
                cur_pc = 0x8026AEFC;
            }
            0x8026AEFC => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8026AF38;
                } else {
                    cur_pc = 0x8026AF10;
                }
            }
            0x8026AF10 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8026AF38;
                } else {
                    cur_pc = 0x8026AF1C;
                }
            }
            0x8026AF1C => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ADFC; return;
                } else {
                    cur_pc = 0x8026AF38;
                }
            }
            0x8026AF38 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8026AF58;
                } else {
                    cur_pc = 0x8026AF4C;
                }
            }
            0x8026AF4C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ADA8; return;
                } else {
                    cur_pc = 0x8026AF58;
                }
            }
            0x8026AF58 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                cur_pc = 0x8026AF5C;
            }
            0x8026AF5C => {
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

pub fn f_8026af6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026AF6C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44EC)) as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x1E), n.r[15] as u16);
                let b_taken = n.r[14] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8026AFD8;
                } else {
                    cur_pc = 0x8026AF98;
                }
            }
            0x8026AF98 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8026AFC0;
                } else {
                    cur_pc = 0x8026AFA0;
                }
            }
            0x8026AFA0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBB8C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBB7C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026AFC0u64;
                n.r[7] = 0x520u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026AFC0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x44EC)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026AFD8u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026AFD8 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[9] = n.r[8] & 0x4000u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x8026B010;
                } else {
                    cur_pc = 0x8026AFE8;
                }
            }
            0x8026AFE8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026B010;
                } else {
                    cur_pc = 0x8026AFF0;
                }
            }
            0x8026AFF0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBBE8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBBD0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBA4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026B010u64;
                n.r[7] = 0x525u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026B010 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x1C)) as u64;
                n.r[1] = 0x1Eu64;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x23u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B038; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B020; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b020(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B020 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x8026B038;
                } else {
                    cur_pc = 0x8026B028;
                }
            }
            0x8026B028 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    cur_pc = 0x8026B038;
                } else {
                    cur_pc = 0x8026B030;
                }
            }
            0x8026B030 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B044;
                } else {
                    cur_pc = 0x8026B038;
                }
            }
            0x8026B038 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[11] as u16);
                cur_pc = 0x8026B044;
            }
            0x8026B044 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[1] = 0x1Eu64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x23u64;
                if b_taken {
                    cur_pc = 0x8026B06C;
                } else {
                    cur_pc = 0x8026B054;
                }
            }
            0x8026B054 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x8026B06C;
                } else {
                    cur_pc = 0x8026B05C;
                }
            }
            0x8026B05C => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    cur_pc = 0x8026B06C;
                } else {
                    cur_pc = 0x8026B064;
                }
            }
            0x8026B064 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B0A0; return;
                } else {
                    cur_pc = 0x8026B06C;
                }
            }
            0x8026B06C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBC24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBC1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026B08Cu64;
                n.r[7] = 0x52Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026B08C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8026B098u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBC2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B098 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026B0FC;
                } else {
                    cur_pc = 0x8026B0A0;
                }
            }
            0x8026B0A0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44EC)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B0F0;
                } else {
                    cur_pc = 0x8026B0B0;
                }
            }
            0x8026B0B0 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B0D8;
                } else {
                    cur_pc = 0x8026B0B8;
                }
            }
            0x8026B0B8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBC74)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBC64)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBC38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026B0D8u64;
                n.r[7] = 0x533u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026B0D8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x44EC)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBC7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026B0F0u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026B0F0 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EC), n.r[15] as u16);
                cur_pc = 0x8026B0FC;
            }
            0x8026B0FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026B10C => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x44EC)) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B118 => {
                cyc += 11;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EA), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EC), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[15] as u16);
                cur_pc = 0x8026B140;
            }
            0x8026B140 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w16((n.r[1] as u32).wrapping_sub(0x44E8), n.r[24] as u16);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44F4), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                let b_taken = n.r[8] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x44F2), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B1CC; return;
                } else {
                    cur_pc = 0x8026B17C;
                }
            }
            0x8026B17C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x8026B180;
            }
            0x8026B180 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0x100u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B1B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B1B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b1b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B1B0 => {
                cyc += 3;
                n.r[15] = n.r[13] | 0x80u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[15] as u32);
                cur_pc = 0x8026B1B8;
            }
            0x8026B1B8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (108i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B180; return;
                } else {
                    cur_pc = 0x8026B1CC;
                }
            }
            0x8026B1CC => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = 0x3u64;
                n.w16((n.r[9] as u32).wrapping_add(0xB4), n.r[8] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x8026B1E0;
            }
            0x8026B1E0 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4518), 0u64 as u8);
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (18i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026B1E0; return; }
                    cur_pc = 0x8026B1E0;
                } else {
                    cur_pc = 0x8026B204;
                }
            }
            0x8026B204 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x8026B208;
            }
            0x8026B208 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A22), n.r[13] as u8);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (75i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026B208; return; }
                    cur_pc = 0x8026B208;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B23C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b23c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B23C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8026B264;
                } else {
                    cur_pc = 0x8026B258;
                }
            }
            0x8026B258 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B51C; return;
                } else {
                    cur_pc = 0x8026B264;
                }
            }
            0x8026B264 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x8026B274;
                } else {
                    cur_pc = 0x8026B26C;
                }
            }
            0x8026B26C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B2DC; return;
                } else {
                    cur_pc = 0x8026B274;
                }
            }
            0x8026B274 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x8026B284;
                } else {
                    cur_pc = 0x8026B27C;
                }
            }
            0x8026B27C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B698; return;
                } else {
                    cur_pc = 0x8026B284;
                }
            }
            0x8026B284 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x8026B294;
                } else {
                    cur_pc = 0x8026B28C;
                }
            }
            0x8026B28C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B2DC; return;
                } else {
                    cur_pc = 0x8026B294;
                }
            }
            0x8026B294 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B2A0; return;
                } else {
                    cur_pc = 0x8026B29C;
                }
            }
            0x8026B29C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B2E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B2A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b2a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B2A0 => {
                cyc += 2;
                n.r[1] = 0x400u64;
                cur_pc = 0x8026B2A4;
            }
            0x8026B2A4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B2B0;
                } else {
                    cur_pc = 0x8026B2AC;
                }
            }
            0x8026B2AC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B4F4; return;
                } else {
                    cur_pc = 0x8026B2B4;
                }
            }
            0x8026B2B0 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x8026B2B4;
            }
            0x8026B2B4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B2C0;
                } else {
                    cur_pc = 0x8026B2BC;
                }
            }
            0x8026B2BC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B73C; return;
                } else {
                    cur_pc = 0x8026B2C4;
                }
            }
            0x8026B2C0 => {
                cyc += 2;
                n.r[1] = 0x40000u64;
                cur_pc = 0x8026B2C4;
            }
            0x8026B2C4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B2D4;
                } else {
                    cur_pc = 0x8026B2CC;
                }
            }
            0x8026B2CC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B508; return;
                } else {
                    cur_pc = 0x8026B2D4;
                }
            }
            0x8026B2D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B2DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b2dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B2DC => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x2D0), 0u64 as u8);
                cur_pc = 0x8026B2E8;
            }
            0x8026B2E8 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B314u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026B314 => {
                cyc += 14;
                n.r[16] = n.r[2];
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4868)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7408)) as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B374; return;
                } else {
                    cur_pc = 0x8026B34C;
                }
            }
            0x8026B34C => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x32C)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r[10] & n.r[1];
                n.w16((n.r[9] as u32).wrapping_add(0x32C), n.r[11] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = 0xBu64;
                n.w8((n.r[15] as u32).wrapping_add(0x340), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x8026B374; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B374 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B3D4;
                } else {
                    cur_pc = 0x8026B3A0;
                }
            }
            0x8026B3A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026B3A8u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x80297EF8; return;
            }
            0x8026B3A8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B3C4;
                } else {
                    cur_pc = 0x8026B3B0;
                }
            }
            0x8026B3B0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = 0x18u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0x20C), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B3C4;
                }
            }
            0x8026B3C4 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[10] as u32).wrapping_add(0x20C), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B3D4;
                }
            }
            0x8026B3D4 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x20u64;
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B448; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B400; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b400(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B400 => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0x284)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFBFFu64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r[12] & n.r[1];
                n.w16((n.r[15] as u32).wrapping_add(0x284), n.r[24] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0x2D8)) as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & n.r[1];
                n.w16((n.r[13] as u32).wrapping_add(0x2D8), n.r[8] as u16);
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[10] as u32).wrapping_add(0x308), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[11] as u32).wrapping_add(0x324), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B448;
                }
            }
            0x8026B448 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[14] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B474u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b474(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B474 => {
                cyc += 18;
                n.r[16] = n.r[2];
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4878)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[15] as u32).wrapping_add(0x298), n.r[24] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B4BCu64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026B4BC => {
                cyc += 14;
                n.r[16] = n.r[2];
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4878)) as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[11] as u32).wrapping_add(0x2EC), n.r[10] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x308), 0u64 as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0x324), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B4F4;
                }
            }
            0x8026B4F4 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B508;
                }
            }
            0x8026B508 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x620)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B51C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b51c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B51C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[13] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B548u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026B548 => {
                cyc += 21;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4870)) as u64;
                n.r[15] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x706C)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                let b_taken = n.r[25] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B5EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B59C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b59c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B59C => {
                cyc += 20;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[8] as u32).wrapping_add(0x2F4)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFBFFu64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r[13] & n.r[1];
                n.w16((n.r[11] as u32).wrapping_add(0x2F4), n.r[10] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x310)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = n.r[14] & n.r[1];
                n.w16((n.r[9] as u32).wrapping_add(0x310), n.r[12] as u16);
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[24] as u32).wrapping_add(0x340), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x35C), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B5EC;
                }
            }
            0x8026B5EC => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B618u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B618 => {
                cyc += 18;
                n.r[16] = n.r[2];
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4878)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[11] as u32).wrapping_add(0x308), n.r[10] as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0x0u64;
                n.r[12] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x706C)) as u64;
                n.r[31] = 0xFFFFFFFF8026B660u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026B660 => {
                cyc += 14;
                n.r[16] = n.r[2];
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4878)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[15] as u32).wrapping_add(0x324), n.r[24] as u8);
                n.w8((n.r[25] as u32).wrapping_add(0x340), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0x35C), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B698;
                }
            }
            0x8026B698 => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B6E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B6C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b6c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B6C8 => {
                cyc += 6;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B6E8;
                } else {
                    cur_pc = 0x8026B6E0;
                }
            }
            0x8026B6E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8026B6EC;
                } else {
                    cur_pc = 0x8026B6E8;
                }
            }
            0x8026B6E8 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8026B6EC;
            }
            0x8026B6EC => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B734;
                } else {
                    cur_pc = 0x8026B6F4;
                }
            }
            0x8026B6F4 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026B734;
                } else {
                    cur_pc = 0x8026B720;
                }
            }
            0x8026B720 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B734;
                }
            }
            0x8026B734 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7DC; return;
                } else {
                    cur_pc = 0x8026B73C;
                }
            }
            0x8026B73C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x31u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B7D0; return;
                } else {
                    cur_pc = 0x8026B754;
                }
            }
            0x8026B754 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x4150)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b76c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B76C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x71C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B780;
                }
            }
            0x8026B780 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x738)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B794;
                }
            }
            0x8026B794 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x754)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B7A8;
                }
            }
            0x8026B7A8 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x770)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B7BC;
                }
            }
            0x8026B7BC => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x78C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B7D0;
                }
            }
            0x8026B7D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                if b_taken {
                    cur_pc = 0x8026B7DC;
                } else {
                    cur_pc = 0x8026B7D8;
                }
            }
            0x8026B7D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                cur_pc = 0x8026B7DC;
            }
            0x8026B7DC => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8026B7F0;
                } else {
                    cur_pc = 0x8026B7E8;
                }
            }
            0x8026B7E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026B7F0u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026BA7C; return;
            }
            0x8026B7F0 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x2004u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B814; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B80C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b80c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B80C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B8E4; return;
                } else {
                    cur_pc = 0x8026B814;
                }
            }
            0x8026B814 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x3F), 0u64 as u8);
                cur_pc = 0x8026B81C;
            }
            0x8026B81C => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x48D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B8C4; return;
                } else {
                    cur_pc = 0x8026B850;
                }
            }
            0x8026B850 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B8C4; return;
                } else {
                    cur_pc = 0x8026B864;
                }
            }
            0x8026B864 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026B894u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026BA7C; return;
            }
            0x8026B894 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B8C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B8A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b8a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B8A8 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B864; return;
                } else {
                    cur_pc = 0x8026B8C4;
                }
            }
            0x8026B8C4 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8026B8E4;
                } else {
                    cur_pc = 0x8026B8D8;
                }
            }
            0x8026B8D8 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026B81C; return;
                } else {
                    cur_pc = 0x8026B8E4;
                }
            }
            0x8026B8E4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026B8F8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                cur_pc = 0x8026B900;
            }
            0x8026B900 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[15] = n.r[14] & 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BA60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B920; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b920(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B920 => {
                cyc += 23;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x284)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = n.r[25] | 0x400u64;
                n.w16((n.r[24] as u32).wrapping_add(0x284), n.r[8] as u16);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x2D8)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = n.r[10] | 0x400u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2D8), n.r[11] as u16);
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x2F4)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = n.r[13] | 0x400u64;
                n.w16((n.r[12] as u32).wrapping_add(0x2F4), n.r[14] as u16);
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0x310)) as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[8] = n.r[25] | 0x400u64;
                n.r[31] = 0xFFFFFFFF8026B97Cu64;
                n.w16((n.r[15] as u32).wrapping_add(0x310), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x8026FA38; return;
            }
            0x8026B97C => {
                cyc += 21;
                n.r[18] = n.r[2] & 0xFFu64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[17] = n.r[18] & 0xFFu64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x324), n.r[18] as u8);
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x308), n.r[17] as u8);
                n.r[16] = n.r[17] & 0xFFu64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x2EC), n.r[16] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x298), n.r[16] as u8);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BA20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026B9D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026b9d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026B9D0 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026BA20;
                } else {
                    cur_pc = 0x8026B9D8;
                }
            }
            0x8026B9D8 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8026B9ECu64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026B9EC => {
                cyc += 11;
                n.r[19] = n.r[2];
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4870)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BA18u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026BA7C; return;
            }
            0x8026BA18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026BA60;
                } else {
                    cur_pc = 0x8026BA20;
                }
            }
            0x8026BA20 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8026BA34u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8026BA34 => {
                cyc += 11;
                n.r[19] = n.r[2];
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4868)) as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BA60u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026BA7C; return;
            }
            0x8026BA60 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ba7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BA7C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = 0x4u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF8026BA98u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026FB50; return;
            }
            0x8026BA98 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & n.r[1];
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8026BAB4;
                } else {
                    cur_pc = 0x8026BAB0;
                }
            }
            0x8026BAB0 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                cur_pc = 0x8026BAB4;
            }
            0x8026BAB4 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BBC0; return;
                } else {
                    cur_pc = 0x8026BAD8;
                }
            }
            0x8026BAD8 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[25] = n.r16(n.r[24] as u32) as u64;
                n.r[8] = n.r[25] & 0x400u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BB98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026BB08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bb08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BB08 => {
                cyc += 12;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x14)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x2E)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026BB88;
                } else {
                    cur_pc = 0x8026BB38;
                }
            }
            0x8026BB38 => {
                cyc += 12;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2D)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[6] = n.r8((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = n.r8((n.r[12] as u32).wrapping_add(0x2C)) as u64;
                n.r[25] = n.r[14] | n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[12] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8026BB68u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x8026BB68 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1A), n.r[2] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x14)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4568), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BB98; return;
                } else {
                    cur_pc = 0x8026BB88;
                }
            }
            0x8026BB88 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x2E)) as i8 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x1A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x8026BB98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bb98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BB98 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[8] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BAD8; return;
                } else {
                    cur_pc = 0x8026BBC0;
                }
            }
            0x8026BBC0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026BBD0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                let b_taken = n.r[15] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8026BC30;
                } else {
                    cur_pc = 0x8026BBFC;
                }
            }
            0x8026BBFC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026BC30;
                } else {
                    cur_pc = 0x8026BC10;
                }
            }
            0x8026BC10 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBD04)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBCC4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBC98)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BC30u64;
                n.r[7] = 0x61Fu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026BC30 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BC40u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026BCE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bc40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BC40 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026BC8C;
                } else {
                    cur_pc = 0x8026BC58;
                }
            }
            0x8026BC58 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026BC8C;
                } else {
                    cur_pc = 0x8026BC6C;
                }
            }
            0x8026BC6C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBD78)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBD38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBD0C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BC8Cu64;
                n.r[7] = 0x623u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026BC8C => {
                cyc += 21;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 3) as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bce0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BCE0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44C0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                cur_pc = 0x8026BCF0;
            }
            0x8026BCF0 => {
                cyc += 29;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x132), n.r[8] as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x132)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x44F2)) as i8 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[4] as u32);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.multu(n.r[9] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44C0), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[31] as u32);
                n.r[11] = n.lo;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44F4), n.r[13] as u16);
                n.r[24] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[6] as u32);
                cur_pc = 0x8026BD60;
            }
            0x8026BD60 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[16] as u32);
                cur_pc = 0x8026BD70;
            }
            0x8026BD70 => {
                cyc += 3;
                n.w16((n.r[29] as u32).wrapping_add(0x130), 0u64 as u16);
                let b_taken = n.r[1] != 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x128));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BD94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026BD7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bd7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BD7C => {
                cyc += 7;
                n.r[25] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44F4), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x44F2), n.r[8] as u8);
                cur_pc = 0x8026BD94;
            }
            0x8026BD94 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BDC0; return;
                } else {
                    cur_pc = 0x8026BDA4;
                }
            }
            0x8026BDA4 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x44F2)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44F4), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x44F2), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x8026BDC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bdc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BDC0 => {
                cyc += 26;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[13] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x81), n.r[25] as u8);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0x3u64;
                n.w8((n.r[8] as u32).wrapping_add(0x5), n.r[9] as u8);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[14] = 0xAAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[10] as u32);
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8026BE24;
            }
            0x8026BE24 => {
                cyc += 8;
                n.w8((n.r[15] as u32).wrapping_add(0x89), n.r[25] as u8);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.cycles = cyc; n.pc = 0x8026BE40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026be40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BE40 => {
                cyc += 26;
                n.r[8] = n.lo;
                n.w8((n.r[10] as u32).wrapping_add(0x5), n.r[8] as u8);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFu64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = n.r[16] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[13] as u32);
                n.r[16] = n.r[25];
                n.w8((n.r[12] as u32).wrapping_add(0x91), n.r[16] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.w8(n.r[15] as u32, n.r[16] as u8);
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x44F3)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x5), n.r[16] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                cur_pc = 0x8026BEA4;
            }
            0x8026BEA4 => {
                cyc += 8;
                n.w8((n.r[9] as u32).wrapping_add(0x4), n.r[16] as u8);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[10] as u32);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[16] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[16] & 0xFFu64;
                n.r[16] = n.r[14];
                n.cycles = cyc; n.pc = 0x8026BEC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BEC0 => {
                cyc += 24;
                n.w8((n.r[8] as u32).wrapping_add(0x99), n.r[16] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[25] as u32).wrapping_add(0x2), n.r[16] as u8);
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x44F3)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x5), n.r[16] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[15] as u32).wrapping_add(0x6), n.r[16] as u8);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[9] as u32);
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xA2), n.r[13] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44F4)) as i16 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x6), n.r[14] as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF84; return;
                } else {
                    cur_pc = 0x8026BF20;
                }
            }
            0x8026BF20 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF84; return;
                } else {
                    cur_pc = 0x8026BF28;
                }
            }
            0x8026BF28 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF84; return;
                } else {
                    cur_pc = 0x8026BF38;
                }
            }
            0x8026BF38 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF84; return;
                } else {
                    cur_pc = 0x8026BF48;
                }
            }
            0x8026BF48 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[9] as u16);
                n.r[1] = 0x4u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF70; return;
                } else {
                    cur_pc = 0x8026BF68;
                }
            }
            0x8026BF68 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026BF84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026BF70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026bf70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026BF70 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8026BF7Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBD80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026BF7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026BF84u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8026BF84 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026BFDC;
                } else {
                    cur_pc = 0x8026BF98;
                }
            }
            0x8026BF98 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44EC)) as u64;
                n.r[14] = n.r[11] & 0x4000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8026BFDC;
                } else {
                    cur_pc = 0x8026BFAC;
                }
            }
            0x8026BFAC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBDC4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBDBC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBD90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026BFCCu64;
                n.r[7] = 0x65Bu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026BFCC => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EC), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF54; return;
                } else {
                    cur_pc = 0x8026BFDC;
                }
            }
            0x8026BFDC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44EC)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C0E0; return;
                } else {
                    cur_pc = 0x8026BFEC;
                }
            }
            0x8026BFEC => {
                cyc += 9;
                n.r[12] = n.r[8] & 0xFFu64;
                n.r[13] = n.r[8] & 0x2000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x126), n.r[12] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x124), n.r[13] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x120), 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBDCC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026C010u64;
                n.r[5] = n.r[8];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

