// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8024B0C8 {
            if v_pc < 0x8024A850 {
                if v_pc < 0x8024A404 {
                    if v_pc < 0x8024A1DC {
                        if v_pc >= 0x8024A000 && v_pc <= 0x8024A074 { f_8024a000(n); }
                        else                         if v_pc >= 0x8024A0A4 && v_pc <= 0x8024A130 { f_8024a0a4(n); }
                        else                         if v_pc >= 0x8024A150 && v_pc <= 0x8024A1C0 { f_8024a150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024A1DC && v_pc <= 0x8024A260 { f_8024a1dc(n); }
                        else                         if v_pc >= 0x8024A27C && v_pc <= 0x8024A318 { f_8024a27c(n); }
                        else                         if v_pc >= 0x8024A324 && v_pc <= 0x8024A380 { f_8024a324(n); }
                        else                         if v_pc >= 0x8024A388 && v_pc <= 0x8024A3F0 { f_8024a388(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024A608 {
                        if v_pc >= 0x8024A404 && v_pc <= 0x8024A404 { f_8024a404(n); }
                        else                         if v_pc >= 0x8024A474 && v_pc <= 0x8024A4F4 { f_8024a474(n); }
                        else                         if v_pc >= 0x8024A4FC && v_pc <= 0x8024A57C { f_8024a4fc(n); }
                        else                         if v_pc >= 0x8024A584 && v_pc <= 0x8024A600 { f_8024a584(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024A608 && v_pc <= 0x8024A694 { f_8024a608(n); }
                        else                         if v_pc >= 0x8024A698 && v_pc <= 0x8024A6B8 { f_8024a698(n); }
                        else                         if v_pc >= 0x8024A710 && v_pc <= 0x8024A7B0 { f_8024a710(n); }
                        else                         if v_pc >= 0x8024A7C0 && v_pc <= 0x8024A80C { f_8024a7c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024AD04 {
                    if v_pc < 0x8024AADC {
                        if v_pc >= 0x8024A850 && v_pc <= 0x8024A8B4 { f_8024a850(n); }
                        else                         if v_pc >= 0x8024A8F0 && v_pc <= 0x8024A988 { f_8024a8f0(n); }
                        else                         if v_pc >= 0x8024A99C && v_pc <= 0x8024AA30 { f_8024a99c(n); }
                        else                         if v_pc >= 0x8024AA44 && v_pc <= 0x8024AACC { f_8024aa44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024AADC && v_pc <= 0x8024AB7C { f_8024aadc(n); }
                        else                         if v_pc >= 0x8024AB88 && v_pc <= 0x8024ABF0 { f_8024ab88(n); }
                        else                         if v_pc >= 0x8024ABF8 && v_pc <= 0x8024AC60 { f_8024abf8(n); }
                        else                         if v_pc >= 0x8024AC8C && v_pc <= 0x8024ACFC { f_8024ac8c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024AEF8 {
                        if v_pc >= 0x8024AD04 && v_pc <= 0x8024AD64 { f_8024ad04(n); }
                        else                         if v_pc >= 0x8024AD6C && v_pc <= 0x8024ADD8 { f_8024ad6c(n); }
                        else                         if v_pc >= 0x8024ADEC && v_pc <= 0x8024AE68 { f_8024adec(n); }
                        else                         if v_pc >= 0x8024AE74 && v_pc <= 0x8024AEF0 { f_8024ae74(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024AEF8 && v_pc <= 0x8024AF98 { f_8024aef8(n); }
                        else                         if v_pc >= 0x8024AFA8 && v_pc <= 0x8024B020 { f_8024afa8(n); }
                        else                         if v_pc >= 0x8024B028 && v_pc <= 0x8024B070 { f_8024b028(n); }
                        else                         if v_pc >= 0x8024B078 && v_pc <= 0x8024B0C0 { f_8024b078(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8024B830 {
                if v_pc < 0x8024B46C {
                    if v_pc < 0x8024B2B0 {
                        if v_pc >= 0x8024B0C8 && v_pc <= 0x8024B148 { f_8024b0c8(n); }
                        else                         if v_pc >= 0x8024B158 && v_pc <= 0x8024B1E8 { f_8024b158(n); }
                        else                         if v_pc >= 0x8024B1F0 && v_pc <= 0x8024B258 { f_8024b1f0(n); }
                        else                         if v_pc >= 0x8024B260 && v_pc <= 0x8024B2A8 { f_8024b260(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024B2B0 && v_pc <= 0x8024B2FC { f_8024b2b0(n); }
                        else                         if v_pc >= 0x8024B304 && v_pc <= 0x8024B34C { f_8024b304(n); }
                        else                         if v_pc >= 0x8024B370 && v_pc <= 0x8024B3E4 { f_8024b370(n); }
                        else                         if v_pc >= 0x8024B3EC && v_pc <= 0x8024B464 { f_8024b3ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024B638 {
                        if v_pc >= 0x8024B46C && v_pc <= 0x8024B508 { f_8024b46c(n); }
                        else                         if v_pc >= 0x8024B510 && v_pc <= 0x8024B558 { f_8024b510(n); }
                        else                         if v_pc >= 0x8024B560 && v_pc <= 0x8024B5A8 { f_8024b560(n); }
                        else                         if v_pc >= 0x8024B5B0 && v_pc <= 0x8024B624 { f_8024b5b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024B638 && v_pc <= 0x8024B6D0 { f_8024b638(n); }
                        else                         if v_pc >= 0x8024B6D8 && v_pc <= 0x8024B720 { f_8024b6d8(n); }
                        else                         if v_pc >= 0x8024B728 && v_pc <= 0x8024B7BC { f_8024b728(n); }
                        else                         if v_pc >= 0x8024B7CC && v_pc <= 0x8024B828 { f_8024b7cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024BBE8 {
                    if v_pc < 0x8024B9E8 {
                        if v_pc >= 0x8024B830 && v_pc <= 0x8024B878 { f_8024b830(n); }
                        else                         if v_pc >= 0x8024B880 && v_pc <= 0x8024B8CC { f_8024b880(n); }
                        else                         if v_pc >= 0x8024B8D4 && v_pc <= 0x8024B910 { f_8024b8d4(n); }
                        else                         if v_pc >= 0x8024B974 && v_pc <= 0x8024B994 { f_8024b974(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024B9E8 && v_pc <= 0x8024B9E8 { f_8024b9e8(n); }
                        else                         if v_pc >= 0x8024BA68 && v_pc <= 0x8024BA68 { f_8024ba68(n); }
                        else                         if v_pc >= 0x8024BAE8 && v_pc <= 0x8024BAE8 { f_8024bae8(n); }
                        else                         if v_pc >= 0x8024BB68 && v_pc <= 0x8024BB68 { f_8024bb68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024BE0C {
                        if v_pc >= 0x8024BBE8 && v_pc <= 0x8024BBE8 { f_8024bbe8(n); }
                        else                         if v_pc >= 0x8024BC68 && v_pc <= 0x8024BC68 { f_8024bc68(n); }
                        else                         if v_pc >= 0x8024BCE8 && v_pc <= 0x8024BD64 { f_8024bce8(n); }
                        else                         if v_pc >= 0x8024BD94 && v_pc <= 0x8024BE08 { f_8024bd94(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024BE0C && v_pc <= 0x8024BE58 { f_8024be0c(n); }
                        else                         if v_pc >= 0x8024BE60 && v_pc <= 0x8024BED0 { f_8024be60(n); }
                        else                         if v_pc >= 0x8024BEFC && v_pc <= 0x8024BFA0 { f_8024befc(n); }
                        else                         if v_pc >= 0x8024BFA8 && v_pc <= 0x8024BFFC { f_8024bfa8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8024A000 || nxt > 0x8024BFFC { return; }
    }
}

pub fn f_8024a000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A000 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD6), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x8024A054;
                } else {
                    cur_pc = 0x8024A010;
                }
            }
            0x8024A010 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x8024A04C;
                } else {
                    cur_pc = 0x8024A020;
                }
            }
            0x8024A020 => {
                cyc += 3;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8024A034;
                } else {
                    cur_pc = 0x8024A02C;
                }
            }
            0x8024A02C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x8024A040;
                } else {
                    cur_pc = 0x8024A034;
                }
            }
            0x8024A034 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x8024A040;
            }
            0x8024A040 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD6), n.r[16] as u16);
                if b_taken {
                    cur_pc = 0x8024A054;
                } else {
                    cur_pc = 0x8024A04C;
                }
            }
            0x8024A04C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD6), 0u64 as u16);
                cur_pc = 0x8024A054;
            }
            0x8024A054 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A0A8; return;
                } else {
                    cur_pc = 0x8024A06C;
                }
            }
            0x8024A06C => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A0A8; return;
                } else {
                    cur_pc = 0x8024A074;
                }
            }
            0x8024A074 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024A0A4u64;
                n.cycles = cyc; n.pc = 0x80274BF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A0A4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x8024A0A8;
            }
            0x8024A0A8 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024A0B8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802559F8; return;
            }
            0x8024A0B8 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8024A100;
                } else {
                    cur_pc = 0x8024A0CC;
                }
            }
            0x8024A0CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8024A0E0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8024A0E0 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8024A0CC; return; }
                    cur_pc = 0x8024A0CC;
                } else {
                    cur_pc = 0x8024A100;
                }
            }
            0x8024A100 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x5188)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8024A130;
                } else {
                    cur_pc = 0x8024A110;
                }
            }
            0x8024A110 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8024)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8000)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7FD4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024A130u64;
                n.r[7] = 0x5E5u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024A130 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (144i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A150; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A150 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8084)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8058)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF802C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024A170u64;
                n.r[7] = 0x5E6u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024A170 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), 0u32);
                n.r[10] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8024A1C0;
                } else {
                    cur_pc = 0x8024A190;
                }
            }
            0x8024A190 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024A198u64;
                n.cycles = cyc; n.pc = 0x802A57AC; return;
            }
            0x8024A198 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8024A190; return; }
                    cur_pc = 0x8024A190;
                } else {
                    cur_pc = 0x8024A1C0;
                }
            }
            0x8024A1C0 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024A1DCu64;
                n.r[7] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a1dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A1DC => {
                cyc += 13;
                n.r[1] = if n.r[3] < 0x14u64 { 1 } else { 0 };
                n.r[12] = ((n.r[2] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[3] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[15] = n.r[13];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x49E0), n.r[15] as u16);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024A210u64;
                n.r[7] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x8024A210 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024A22Cu64;
                n.r[7] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            0x8024A22C => {
                cyc += 13;
                n.r[1] = if n.r[3] < 0x14u64 { 1 } else { 0 };
                n.r[10] = ((n.r[2] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[3] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[25] = n.r[11];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x49E2), n.r[25] as u16);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024A260u64;
                n.r[7] = 0x2710u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x8024A260 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8024A27Cu64;
                n.r[7] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a27c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A27C => {
                cyc += 13;
                n.r[1] = if n.r[3] < 0x14u64 { 1 } else { 0 };
                n.r[8] = ((n.r[2] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[3] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D7)) as u64;
                n.r[24] = n.r[9];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D6)) as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x49E4), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[12] != 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D8), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A334; return;
                } else {
                    cur_pc = 0x8024A2B0;
                }
            }
            0x8024A2B0 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A334; return;
                } else {
                    cur_pc = 0x8024A2B8;
                }
            }
            0x8024A2B8 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8024A308;
                } else {
                    cur_pc = 0x8024A2C8;
                }
            }
            0x8024A2C8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x43D9)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024A2F8;
                } else {
                    cur_pc = 0x8024A2D8;
                }
            }
            0x8024A2D8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF80CC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF80B8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF808C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024A2F8u64;
                n.r[7] = 0x5F9u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024A2F8 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D7), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A324; return;
                } else {
                    cur_pc = 0x8024A308;
                }
            }
            0x8024A308 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D9)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A324; return;
                } else {
                    cur_pc = 0x8024A318;
                }
            }
            0x8024A318 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D6), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x8024A324; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a324(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A324 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), 0u64 as u8);
                cur_pc = 0x8024A334;
            }
            0x8024A334 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024A348 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A40)) as i32 as i64 as u64;
                cur_pc = 0x8024A350;
            }
            0x8024A350 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A6A0; return;
                } else {
                    cur_pc = 0x8024A35C;
                }
            }
            0x8024A35C => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A3C)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[25];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A698; return;
                } else {
                    cur_pc = 0x8024A378;
                }
            }
            0x8024A378 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A388; return;
                } else {
                    cur_pc = 0x8024A380;
                }
            }
            0x8024A380 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A698; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A388; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a388(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A388 => {
                cyc += 24;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A00), n.r[8] as u32);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1Eu64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A09), n.r[11] as u8);
                n.r[1] = if (n.r[14] as i64) < (3584i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[14] as i64) < (512i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8024A3F0;
                } else {
                    cur_pc = 0x8024A3E8;
                }
            }
            0x8024A3E8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A4E0; return;
                } else {
                    cur_pc = 0x8024A3F0;
                }
            }
            0x8024A3F0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A474; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A404; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a404(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A404 => {
                cyc += 28;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x1Eu64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A04), n.r[15] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x3Cu64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A06), n.r[8] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A08), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A4E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A474; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a474(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A474 => {
                cyc += 28;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1Eu64;
                n.r[8] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A04), n.r[24] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x1Eu64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A06), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A08), n.r[12] as u8);
                cur_pc = 0x8024A4E0;
            }
            0x8024A4E0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (512i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[14] as i64) < (1536i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A568; return;
                } else {
                    cur_pc = 0x8024A4F4;
                }
            }
            0x8024A4F4 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A568; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A4FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a4fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A4FC => {
                cyc += 28;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x1Eu64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A04), n.r[25] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xA0u64;
                n.r[11] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A06), n.r[10] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A08), n.r[13] as u8);
                cur_pc = 0x8024A568;
            }
            0x8024A568 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (1536i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[14] as i64) < (2560i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A5EC; return;
                } else {
                    cur_pc = 0x8024A57C;
                }
            }
            0x8024A57C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A5EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A584; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A584 => {
                cyc += 27;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFAu64;
                n.r[8] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A04), n.r[24] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xA0u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A06), n.r[9] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A08), 0u64 as u8);
                cur_pc = 0x8024A5EC;
            }
            0x8024A5EC => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2560i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (3584i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A670; return;
                } else {
                    cur_pc = 0x8024A600;
                }
            }
            0x8024A600 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A608; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A608 => {
                cyc += 27;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFAu64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A04), n.r[14] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x25u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A06), n.r[15] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A08), 0u64 as u8);
                cur_pc = 0x8024A670;
            }
            0x8024A670 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3D), n.r[11] as u8);
                n.r[1] = 0x5u64;
                cur_pc = 0x8024A688;
            }
            0x8024A688 => {
                cyc += 3;
                n.r[25] = n.r[11] & 0xFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A698; return;
                } else {
                    cur_pc = 0x8024A694;
                }
            }
            0x8024A694 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3D), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8024A698; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A698 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A40), 0u32);
                cur_pc = 0x8024A6A0;
            }
            0x8024A6A0 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4A3D)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A3C)) as u64;
                let b_taken = n.r[14] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A91C; return;
                } else {
                    cur_pc = 0x8024A6B8;
                }
            }
            0x8024A6B8 => {
                cyc += 22;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4A00)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A44), n.r[8] as u32);
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A4A), n.r[12] as u16);
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4A4C), n.r[13] as u16);
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A4E), n.r[11] as u8);
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x9)) as u64;
                n.r[1] = if (n.r[25] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A7D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A710; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a710(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A710 => {
                cyc += 22;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0xFFFFFFF1)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[1] = 0x41700000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[10] = 0x1u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(1, 6, 4, 18);
                n.r[14] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 8, 6, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x8024A7B0;
                } else {
                    cur_pc = 0x8024A768;
                }
            }
            0x8024A768 => {
                cyc += 12;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[10] = 0x1u64;
                n.fpu_s(1, 8, 6, 8);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 8, 8, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8024A7A8;
                } else {
                    cur_pc = 0x8024A798;
                }
            }
            0x8024A798 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A7C0; return;
                } else {
                    cur_pc = 0x8024A7A8;
                }
            }
            0x8024A7A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A7C0; return;
                } else {
                    cur_pc = 0x8024A7B0;
                }
            }
            0x8024A7B0 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(8);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8024A7A8; return; }
                    cur_pc = 0x8024A7A8;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A7C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a7c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A7C0 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A48), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A8B4; return;
                } else {
                    cur_pc = 0x8024A7D0;
                }
            }
            0x8024A7D0 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4A3C)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A09)) as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 16, 10);
                if b_taken {
                    cur_pc = 0x8024A80C;
                } else {
                    cur_pc = 0x8024A7FC;
                }
            }
            0x8024A7FC => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 4);
                cur_pc = 0x8024A80C;
            }
            0x8024A80C => {
                cyc += 17;
                n.r[1] = 0x41700000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(3, 6, 16, 18);
                n.r[11] = 0x1u64;
                n.fpu_s(2, 10, 6, 8);
                n.r[13] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 4, 10, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A898; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A850; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a850(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A850 => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = 0x1u64;
                n.fpu_s(1, 4, 10, 4);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 4, 4, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8024A890;
                } else {
                    cur_pc = 0x8024A880;
                }
            }
            0x8024A880 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(4);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    cur_pc = 0x8024A8A8;
                } else {
                    cur_pc = 0x8024A890;
                }
            }
            0x8024A890 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8024A8A8;
                } else {
                    cur_pc = 0x8024A898;
                }
            }
            0x8024A898 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(4);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8024A890; return; }
                    cur_pc = 0x8024A890;
                } else {
                    cur_pc = 0x8024A8A8;
                }
            }
            0x8024A8A8 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A48), n.r[11] as u8);
                cur_pc = 0x8024A8B4;
            }
            0x8024A8B4 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A3C)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4A00)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[14] as u32).wrapping_add(0x9)) as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x9)) as u64;
                n.r[10] = if n.r[4] < 0x1u64 { 1 } else { 0 };
                n.r[4] = n.r[10];
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0x9), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A924; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A8F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a8f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A8F0 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A3C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3C), n.r[13] as u8);
                n.r[1] = 0x5u64;
                n.r[11] = n.r[13] & 0xFFu64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x8024A924;
                } else {
                    cur_pc = 0x8024A914;
                }
            }
            0x8024A914 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3C), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x8024A924;
                } else {
                    cur_pc = 0x8024A91C;
                }
            }
            0x8024A91C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A44), 0u32);
                cur_pc = 0x8024A924;
            }
            0x8024A924 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024A92C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[1] = if (n.r[16] as i64) < (30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x3Au64;
                if b_taken {
                    cur_pc = 0x8024A960;
                } else {
                    cur_pc = 0x8024A950;
                }
            }
            0x8024A950 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A9B0; return;
                } else {
                    cur_pc = 0x8024A958;
                }
            }
            0x8024A958 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AACC; return;
                } else {
                    cur_pc = 0x8024A960;
                }
            }
            0x8024A960 => {
                cyc += 4;
                n.r[14] = ((n.r[16] as u32).wrapping_add(0xFFFFFFF7)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AACC; return;
                } else {
                    cur_pc = 0x8024A970;
                }
            }
            0x8024A970 => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x7AC0)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024A988 => {
                cyc += 5;
                n.r[15] = 0x55F0u64;
                n.r[24] = 0x36B0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A99C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024a99c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024A99C => {
                cyc += 5;
                n.r[25] = 0x6590u64;
                n.r[8] = 0x4E20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024A9B0;
                }
            }
            0x8024A9B0 => {
                cyc += 5;
                n.r[9] = 0x8CA0u64;
                n.r[10] = 0x7530u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024A9C4;
                }
            }
            0x8024A9C4 => {
                cyc += 5;
                n.r[11] = 0x8CA0u64;
                n.r[12] = 0x6D60u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024A9D8;
                }
            }
            0x8024A9D8 => {
                cyc += 5;
                n.r[13] = 0x80E8u64;
                n.r[14] = 0x59D8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024A9EC;
                }
            }
            0x8024A9EC => {
                cyc += 5;
                n.r[15] = 0x5DC0u64;
                n.r[24] = 0x4650u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AA00;
                }
            }
            0x8024AA00 => {
                cyc += 5;
                n.r[25] = 0xD6D8u64;
                n.r[8] = 0x88B8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AA14;
                }
            }
            0x8024AA14 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0xB5C1u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AA44; return;
                } else {
                    cur_pc = 0x8024AA30;
                }
            }
            0x8024AA30 => {
                cyc += 5;
                n.r[10] = 0x61A8u64;
                n.r[11] = 0x4E20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AA44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024aa44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AA44 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x3881u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8024AA74;
                } else {
                    cur_pc = 0x8024AA60;
                }
            }
            0x8024AA60 => {
                cyc += 5;
                n.r[13] = 0x55F0u64;
                n.r[14] = 0x445Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AA74;
                }
            }
            0x8024AA74 => {
                cyc += 5;
                n.r[15] = 0x36B0u64;
                n.r[24] = 0x1F40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AA88;
                }
            }
            0x8024AA88 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x87E1u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8024AAB8;
                } else {
                    cur_pc = 0x8024AAA4;
                }
            }
            0x8024AAA4 => {
                cyc += 5;
                n.r[8] = 0x8CA0u64;
                n.r[9] = 0x4650u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AAB8;
                }
            }
            0x8024AAB8 => {
                cyc += 5;
                n.r[10] = 0x2EE0u64;
                n.r[11] = 0x1770u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AADC; return;
                } else {
                    cur_pc = 0x8024AACC;
                }
            }
            0x8024AACC => {
                cyc += 5;
                n.r[12] = 0x2EE0u64;
                n.r[13] = 0x1770u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8024AADC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024aadc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AADC => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A6F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x53F0), n.r[14] as u8);
                n.r[1] = if n.r[15] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8024AB30;
                } else {
                    cur_pc = 0x8024AB00;
                }
            }
            0x8024AB00 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8024AB20;
                } else {
                    cur_pc = 0x8024AB10;
                }
            }
            0x8024AB10 => {
                cyc += 4;
                n.r[8] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6F), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8024AB38;
                } else {
                    cur_pc = 0x8024AB20;
                }
            }
            0x8024AB20 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6F), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x8024AB38;
                } else {
                    cur_pc = 0x8024AB30;
                }
            }
            0x8024AB30 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6F), 0u64 as u8);
                cur_pc = 0x8024AB38;
            }
            0x8024AB38 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x53F0)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A6F)) as u64;
                let b_taken = n.r[10] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024AB50;
                }
            }
            0x8024AB50 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ABA8; return;
                } else {
                    cur_pc = 0x8024AB58;
                }
            }
            0x8024AB58 => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024AB7Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x8024AB7C => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (20001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ABA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AB88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ab88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AB88 => {
                cyc += 5;
                n.r[4] = 0x1u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8024AB9Cu64;
                n.r[7] = 0x6Cu64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x8024AB9C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024ABA8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF80D4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024ABA8 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4A6F)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AC54; return;
                } else {
                    cur_pc = 0x8024ABB8;
                }
            }
            0x8024ABB8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8024ABD0;
                } else {
                    cur_pc = 0x8024ABC0;
                }
            }
            0x8024ABC0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AC0C; return;
                } else {
                    cur_pc = 0x8024ABC8;
                }
            }
            0x8024ABC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024ABD0;
                }
            }
            0x8024ABD0 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80310000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x53F0)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8024ABF0;
                } else {
                    cur_pc = 0x8024ABE0;
                }
            }
            0x8024ABE0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ABF8; return;
                } else {
                    cur_pc = 0x8024ABE8;
                }
            }
            0x8024ABE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024ABF0;
                }
            }
            0x8024ABF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024ABF8u64;
                n.cycles = cyc; n.pc = 0x80260DFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024abf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024ABF8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024AC04u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x56E8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x8024AC04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024AC0C;
                }
            }
            0x8024AC0C => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80310000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x53F0)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024AC2C;
                } else {
                    cur_pc = 0x8024AC1C;
                }
            }
            0x8024AC1C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024AC34;
                } else {
                    cur_pc = 0x8024AC24;
                }
            }
            0x8024AC24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024AC2C;
                }
            }
            0x8024AC2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AC34u64;
                n.cycles = cyc; n.pc = 0x80260DFC; return;
            }
            0x8024AC34 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x56E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024AC4Cu64;
                n.r[5] = 0x26u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024AC4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ACEC; return;
                } else {
                    cur_pc = 0x8024AC54;
                }
            }
            0x8024AC54 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024AC60u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x56E8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x8024AC60 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x80u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AC9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AC8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ac8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AC8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AC94u64;
                n.cycles = cyc; n.pc = 0x802C1AA0; return;
            }
            0x8024AC94 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8024ACB8;
                } else {
                    cur_pc = 0x8024AC9C;
                }
            }
            0x8024AC9C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024ACA8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF80EC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024ACA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024ACB0u64;
                n.cycles = cyc; n.pc = 0x80261040; return;
            }
            0x8024ACB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024ACC4;
                } else {
                    cur_pc = 0x8024ACB8;
                }
            }
            0x8024ACB8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024ACC4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8104)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024ACC4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x53F0)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024ACEC;
                } else {
                    cur_pc = 0x8024ACD8;
                }
            }
            0x8024ACD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x68u64;
                n.r[31] = 0xFFFFFFFF8024ACECu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024ACEC => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4A6F)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AD6C; return;
                } else {
                    cur_pc = 0x8024ACFC;
                }
            }
            0x8024ACFC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AD14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AD04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ad04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AD04 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024AD48;
                } else {
                    cur_pc = 0x8024AD0C;
                }
            }
            0x8024AD0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    cur_pc = 0x8024AD14;
                }
            }
            0x8024AD14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AD1Cu64;
                n.r[4] = 0x49u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8024AD1C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    cur_pc = 0x8024AD24;
                }
            }
            0x8024AD24 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    cur_pc = 0x8024AD38;
                }
            }
            0x8024AD38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AD40u64;
                n.r[4] = 0x8003u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024AD40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    cur_pc = 0x8024AD48;
                }
            }
            0x8024AD48 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    cur_pc = 0x8024AD5C;
                }
            }
            0x8024AD5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AD64u64;
                n.r[4] = 0x8002u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024AD64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ADC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AD6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ad6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AD6C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8024AD88;
                } else {
                    cur_pc = 0x8024AD80;
                }
            }
            0x8024AD80 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024ADC4;
                } else {
                    cur_pc = 0x8024AD88;
                }
            }
            0x8024AD88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AD90u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x8024AD90 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8024ADC4;
                } else {
                    cur_pc = 0x8024AD98;
                }
            }
            0x8024AD98 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8024ADBC;
                } else {
                    cur_pc = 0x8024ADAC;
                }
            }
            0x8024ADAC => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x49u64;
                if b_taken {
                    cur_pc = 0x8024ADBC;
                } else {
                    cur_pc = 0x8024ADB4;
                }
            }
            0x8024ADB4 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024ADC4;
                } else {
                    cur_pc = 0x8024ADBC;
                }
            }
            0x8024ADBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024ADC4u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024ADC4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024ADD8 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x49F0)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.cycles = cyc; n.pc = 0x8024ADEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024adec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024ADEC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.r[25] = n.lo;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F4), n.r[8] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F4), n.r[9] as u32);
                n.r[1] = if n.r[14] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x8024AE24;
                } else {
                    cur_pc = 0x8024AE1C;
                }
            }
            0x8024AE1C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F4), n.r[14] as u32);
                cur_pc = 0x8024AE24;
            }
            0x8024AE24 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024AE2C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x49ED)) as u64;
                cur_pc = 0x8024AE34;
            }
            0x8024AE34 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF98; return;
                } else {
                    cur_pc = 0x8024AE44;
                }
            }
            0x8024AE44 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF98; return;
                } else {
                    cur_pc = 0x8024AE4C;
                }
            }
            0x8024AE4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AE54u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x802AB878; return;
            }
            0x8024AE54 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF6C; return;
                } else {
                    cur_pc = 0x8024AE5C;
                }
            }
            0x8024AE5C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024AE68u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x49ED)) as u64;
                n.cycles = cyc; n.pc = 0x802AB478; return;
            }
            0x8024AE68 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024AE74u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x49ED)) as u64;
                n.cycles = cyc; n.pc = 0x8028F6B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ae74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AE74 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024AE80u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x49ED)) as u64;
                n.cycles = cyc; n.pc = 0x80291ED8; return;
            }
            0x8024AE80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AE88u64;
                n.cycles = cyc; n.pc = 0x8028B720; return;
            }
            0x8024AE88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AE90u64;
                n.cycles = cyc; n.pc = 0x802794E4; return;
            }
            0x8024AE90 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024AE9Cu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x49ED)) as u64;
                n.cycles = cyc; n.pc = 0x8024AFA8; return;
            }
            0x8024AE9C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF10; return;
                } else {
                    cur_pc = 0x8024AEA4;
                }
            }
            0x8024AEA4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x49ED)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024AEB8u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4456), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x802AE860; return;
            }
            0x8024AEB8 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF10; return;
                } else {
                    cur_pc = 0x8024AEC8;
                }
            }
            0x8024AEC8 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF10; return;
                } else {
                    cur_pc = 0x8024AEDC;
                }
            }
            0x8024AEDC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF08; return;
                } else {
                    cur_pc = 0x8024AEF0;
                }
            }
            0x8024AEF0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024AF08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024AEF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024aef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AEF8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    cur_pc = 0x8024AF08;
                } else {
                    cur_pc = 0x8024AF00;
                }
            }
            0x8024AF00 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024AF10;
                } else {
                    cur_pc = 0x8024AF08;
                }
            }
            0x8024AF08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AF10u64;
                n.r[4] = 0x4Au64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8024AF10 => {
                cyc += 23;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[24] = ((n.r[15] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = n.r[13] | n.r[24];
                n.w32((n.r[12] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49E8), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49EC), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49EE), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x8024AF98;
                } else {
                    cur_pc = 0x8024AF6C;
                }
            }
            0x8024AF6C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024AF78u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x56F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260634; return;
            }
            0x8024AF78 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8024AF98;
                } else {
                    cur_pc = 0x8024AF80;
                }
            }
            0x8024AF80 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x56F0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024AF98u64;
                n.r[5] = 0x2Bu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024AF98 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024afa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024AFA8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x12u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0D8; return;
                } else {
                    cur_pc = 0x8024AFD0;
                }
            }
            0x8024AFD0 => {
                cyc += 6;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[1] as u32).wrapping_sub(0x7A6C)) as i32 as i64 as u64;
                let j_tgt = n.r[24] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024AFE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024AFF0u64;
                n.cycles = cyc; n.pc = 0x802AFFD4; return;
            }
            0x8024AFF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024AFF8;
                }
            }
            0x8024AFF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B000u64;
                n.cycles = cyc; n.pc = 0x802B1228; return;
            }
            0x8024B000 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B008;
                }
            }
            0x8024B008 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B010u64;
                n.cycles = cyc; n.pc = 0x802B2D7C; return;
            }
            0x8024B010 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B018;
                }
            }
            0x8024B018 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B020u64;
                n.cycles = cyc; n.pc = 0x802B448C; return;
            }
            0x8024B020 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B028; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B028 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B030u64;
                n.cycles = cyc; n.pc = 0x802B5CD8; return;
            }
            0x8024B030 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B038;
                }
            }
            0x8024B038 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B040u64;
                n.cycles = cyc; n.pc = 0x802BB054; return;
            }
            0x8024B040 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B048;
                }
            }
            0x8024B048 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B050u64;
                n.cycles = cyc; n.pc = 0x802BBDC8; return;
            }
            0x8024B050 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B058;
                }
            }
            0x8024B058 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B060u64;
                n.cycles = cyc; n.pc = 0x802B76AC; return;
            }
            0x8024B060 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B068;
                }
            }
            0x8024B068 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B070u64;
                n.cycles = cyc; n.pc = 0x802C5714; return;
            }
            0x8024B070 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B078; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b078(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B078 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B080u64;
                n.cycles = cyc; n.pc = 0x802C9F54; return;
            }
            0x8024B080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B088;
                }
            }
            0x8024B088 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B090u64;
                n.cycles = cyc; n.pc = 0x802C8AB0; return;
            }
            0x8024B090 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B098;
                }
            }
            0x8024B098 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B0A0u64;
                n.cycles = cyc; n.pc = 0x802CBA94; return;
            }
            0x8024B0A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B0A8;
                }
            }
            0x8024B0A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B0B0u64;
                n.cycles = cyc; n.pc = 0x802CCC8C; return;
            }
            0x8024B0B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    cur_pc = 0x8024B0B8;
                }
            }
            0x8024B0B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B0C0u64;
                n.cycles = cyc; n.pc = 0x802CFA0C; return;
            }
            0x8024B0C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B0DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B0C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b0c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B0C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B0D0u64;
                n.cycles = cyc; n.pc = 0x802D0C68; return;
            }
            0x8024B0D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B0DC;
                } else {
                    cur_pc = 0x8024B0D8;
                }
            }
            0x8024B0D8 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                cur_pc = 0x8024B0DC;
            }
            0x8024B0DC => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B158; return;
                } else {
                    cur_pc = 0x8024B0E8;
                }
            }
            0x8024B0E8 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024B10C;
                } else {
                    cur_pc = 0x8024B104;
                }
            }
            0x8024B104 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B158; return;
                } else {
                    cur_pc = 0x8024B10C;
                }
            }
            0x8024B10C => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4BE0)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[25] = ((n.r[24] as u32) << (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                n.r[8] = n.r[14] & n.r[25];
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B144;
                } else {
                    cur_pc = 0x8024B13C;
                }
            }
            0x8024B13C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x80u64;
                if b_taken {
                    cur_pc = 0x8024B148;
                } else {
                    cur_pc = 0x8024B144;
                }
            }
            0x8024B144 => {
                cyc += 2;
                n.r[16] = 0x40u64;
                cur_pc = 0x8024B148;
            }
            0x8024B148 => {
                cyc += 4;
                n.r[4] = n.r[16];
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8024B158u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b158(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B158 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B174;
                } else {
                    cur_pc = 0x8024B164;
                }
            }
            0x8024B164 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF811C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024B174u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024B174 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B188 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8024B1A0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x26), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8024B4B8; return;
            }
            0x8024B1A0 => {
                cyc += 5;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[2] as u8);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024B1D4;
                } else {
                    cur_pc = 0x8024B1B4;
                }
            }
            0x8024B1B4 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4456)) as u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024B1D0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7408)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AE888; return;
            }
            0x8024B1D0 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[2] as u8);
                cur_pc = 0x8024B1D4;
            }
            0x8024B1D4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B3B8; return;
                } else {
                    cur_pc = 0x8024B1E0;
                }
            }
            0x8024B1E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B1E8u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49E8), 0u32);
                n.cycles = cyc; n.pc = 0x802794E4; return;
            }
            0x8024B1E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B1F0u64;
                n.cycles = cyc; n.pc = 0x8028F93C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b1f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B1F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B1F8u64;
                n.cycles = cyc; n.pc = 0x80292084; return;
            }
            0x8024B1F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B200u64;
                n.cycles = cyc; n.pc = 0x8028B720; return;
            }
            0x8024B200 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x12u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B218;
                }
            }
            0x8024B218 => {
                cyc += 6;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[1] as u32).wrapping_sub(0x7A24)) as i32 as i64 as u64;
                let j_tgt = n.r[9] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B230 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B238u64;
                n.cycles = cyc; n.pc = 0x802B4658; return;
            }
            0x8024B238 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B240;
                }
            }
            0x8024B240 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B248u64;
                n.cycles = cyc; n.pc = 0x802B2F54; return;
            }
            0x8024B248 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B250;
                }
            }
            0x8024B250 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B258u64;
                n.cycles = cyc; n.pc = 0x802B5F60; return;
            }
            0x8024B258 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B260; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B260 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B268u64;
                n.cycles = cyc; n.pc = 0x802B11B8; return;
            }
            0x8024B268 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B270;
                }
            }
            0x8024B270 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B278u64;
                n.cycles = cyc; n.pc = 0x802B0254; return;
            }
            0x8024B278 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B280;
                }
            }
            0x8024B280 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B288u64;
                n.cycles = cyc; n.pc = 0x802BBE2C; return;
            }
            0x8024B288 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B290;
                }
            }
            0x8024B290 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B298u64;
                n.cycles = cyc; n.pc = 0x802B7754; return;
            }
            0x8024B298 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B2A0;
                }
            }
            0x8024B2A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B2A8u64;
                n.cycles = cyc; n.pc = 0x802C5688; return;
            }
            0x8024B2A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B2B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b2b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B2B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B2B8u64;
                n.cycles = cyc; n.pc = 0x802CA1AC; return;
            }
            0x8024B2B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B2C0;
                }
            }
            0x8024B2C0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024B2CCu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x802C8B0C; return;
            }
            0x8024B2CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B2D4;
                }
            }
            0x8024B2D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B2DCu64;
                n.cycles = cyc; n.pc = 0x802CBBBC; return;
            }
            0x8024B2DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B2E4;
                }
            }
            0x8024B2E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B2ECu64;
                n.cycles = cyc; n.pc = 0x802CCD34; return;
            }
            0x8024B2EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B34C; return;
                } else {
                    cur_pc = 0x8024B2F4;
                }
            }
            0x8024B2F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B2FCu64;
                n.cycles = cyc; n.pc = 0x802BB1A0; return;
            }
            0x8024B2FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B304u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8024B418; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b304(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B304 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B314;
                } else {
                    cur_pc = 0x8024B30C;
                }
            }
            0x8024B30C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B314u64;
                n.cycles = cyc; n.pc = 0x802B4658; return;
            }
            0x8024B314 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B31Cu64;
                n.r[4] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8024B418; return;
            }
            0x8024B31C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B34C;
                } else {
                    cur_pc = 0x8024B324;
                }
            }
            0x8024B324 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B32Cu64;
                n.cycles = cyc; n.pc = 0x802CBBBC; return;
            }
            0x8024B32C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B34C;
                } else {
                    cur_pc = 0x8024B334;
                }
            }
            0x8024B334 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B33Cu64;
                n.cycles = cyc; n.pc = 0x802CFAB4; return;
            }
            0x8024B33C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B34C;
                } else {
                    cur_pc = 0x8024B344;
                }
            }
            0x8024B344 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B34Cu64;
                n.cycles = cyc; n.pc = 0x802D0BF8; return;
            }
            0x8024B34C => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4456), 0u64 as u8);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B378; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B370; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b370(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B370 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B3B8;
                } else {
                    cur_pc = 0x8024B378;
                }
            }
            0x8024B378 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4BE0)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x1u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8024B3A4;
                } else {
                    cur_pc = 0x8024B39C;
                }
            }
            0x8024B39C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x80u64;
                if b_taken {
                    cur_pc = 0x8024B3A8;
                } else {
                    cur_pc = 0x8024B3A4;
                }
            }
            0x8024B3A4 => {
                cyc += 2;
                n.r[16] = 0x40u64;
                cur_pc = 0x8024B3A8;
            }
            0x8024B3A8 => {
                cyc += 4;
                n.r[4] = n.r[16];
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8024B3B8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            0x8024B3B8 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8024B3D8;
                } else {
                    cur_pc = 0x8024B3C4;
                }
            }
            0x8024B3C4 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B404; return;
                } else {
                    cur_pc = 0x8024B3CC;
                }
            }
            0x8024B3CC => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B404; return;
                } else {
                    cur_pc = 0x8024B3D8;
                }
            }
            0x8024B3D8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024B3E4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x56EC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260634; return;
            }
            0x8024B3E4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B404; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B3EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b3ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B3EC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x56EC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024B404u64;
                n.r[5] = 0x2Bu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024B404 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B418 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8024B424;
            }
            0x8024B424 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                let b_taken = n.r[14] == n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B4AC; return;
                } else {
                    cur_pc = 0x8024B438;
                }
            }
            0x8024B438 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B46C; return;
                } else {
                    cur_pc = 0x8024B464;
                }
            }
            0x8024B464 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B4B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B46C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b46c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B46C => {
                cyc += 16;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B438; return;
                } else {
                    cur_pc = 0x8024B4AC;
                }
            }
            0x8024B4AC => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8024B4B0;
            }
            0x8024B4B0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B4B8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                cur_pc = 0x8024B4C0;
            }
            0x8024B4C0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x12u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B4D8;
                }
            }
            0x8024B4D8 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x79DC)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B4F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B4F8u64;
                n.cycles = cyc; n.pc = 0x802B45FC; return;
            }
            0x8024B4F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B500;
                }
            }
            0x8024B500 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B508u64;
                n.cycles = cyc; n.pc = 0x802B2EF8; return;
            }
            0x8024B508 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B510; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B510 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B518u64;
                n.cycles = cyc; n.pc = 0x802B5F04; return;
            }
            0x8024B518 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B520;
                }
            }
            0x8024B520 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B528u64;
                n.cycles = cyc; n.pc = 0x802B1150; return;
            }
            0x8024B528 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B530;
                }
            }
            0x8024B530 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B538u64;
                n.cycles = cyc; n.pc = 0x802B01DC; return;
            }
            0x8024B538 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B540;
                }
            }
            0x8024B540 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B548u64;
                n.cycles = cyc; n.pc = 0x802BB170; return;
            }
            0x8024B548 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B550;
                }
            }
            0x8024B550 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B558u64;
                n.cycles = cyc; n.pc = 0x802BBE10; return;
            }
            0x8024B558 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B560; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B560 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B568u64;
                n.cycles = cyc; n.pc = 0x802B76F8; return;
            }
            0x8024B568 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B570;
                }
            }
            0x8024B570 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B578u64;
                n.cycles = cyc; n.pc = 0x802C5508; return;
            }
            0x8024B578 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B580;
                }
            }
            0x8024B580 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B588u64;
                n.cycles = cyc; n.pc = 0x802CA140; return;
            }
            0x8024B588 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B590;
                }
            }
            0x8024B590 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B598u64;
                n.cycles = cyc; n.pc = 0x802C8AF0; return;
            }
            0x8024B598 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    cur_pc = 0x8024B5A0;
                }
            }
            0x8024B5A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B5A8u64;
                n.cycles = cyc; n.pc = 0x802CBB60; return;
            }
            0x8024B5A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B5D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B5B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b5b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B5B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B5B8u64;
                n.cycles = cyc; n.pc = 0x802CCCD8; return;
            }
            0x8024B5B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B5D8;
                } else {
                    cur_pc = 0x8024B5C0;
                }
            }
            0x8024B5C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B5C8u64;
                n.cycles = cyc; n.pc = 0x802CFA58; return;
            }
            0x8024B5C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B5D8;
                } else {
                    cur_pc = 0x8024B5D0;
                }
            }
            0x8024B5D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B5D8u64;
                n.cycles = cyc; n.pc = 0x802D0B90; return;
            }
            0x8024B5D8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B5E8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C0B), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF8024B608u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x802AB670; return;
            }
            0x8024B608 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B618 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8024B624;
            }
            0x8024B624 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B79C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B638; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B638 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B668;
                }
            }
            0x8024B668 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4456)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                let b_taken = n.r[12] == n.r[11];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B680;
                }
            }
            0x8024B680 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B688;
                }
            }
            0x8024B688 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B690;
                }
            }
            0x8024B690 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B698;
                }
            }
            0x8024B698 => {
                cyc += 4;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B750; return;
                } else {
                    cur_pc = 0x8024B6A8;
                }
            }
            0x8024B6A8 => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[1] as u32).wrapping_sub(0x7994)) as i32 as i64 as u64;
                let j_tgt = n.r[13] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B6C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B6C8u64;
                n.cycles = cyc; n.pc = 0x802B5FAC; return;
            }
            0x8024B6C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B6D0;
                }
            }
            0x8024B6D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B6D8u64;
                n.cycles = cyc; n.pc = 0x802B02A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b6d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B6D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B6E0;
                }
            }
            0x8024B6E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B6E8u64;
                n.cycles = cyc; n.pc = 0x802B46C4; return;
            }
            0x8024B6E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B6F0;
                }
            }
            0x8024B6F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B6F8u64;
                n.cycles = cyc; n.pc = 0x802B77A0; return;
            }
            0x8024B6F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B700;
                }
            }
            0x8024B700 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B708u64;
                n.cycles = cyc; n.pc = 0x802CBC08; return;
            }
            0x8024B708 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B710;
                }
            }
            0x8024B710 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B718u64;
                n.cycles = cyc; n.pc = 0x802CCD80; return;
            }
            0x8024B718 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B75C; return;
                } else {
                    cur_pc = 0x8024B720;
                }
            }
            0x8024B720 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B728u64;
                n.cycles = cyc; n.pc = 0x802CFB00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b728(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B728 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B75C;
                } else {
                    cur_pc = 0x8024B730;
                }
            }
            0x8024B730 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B738u64;
                n.cycles = cyc; n.pc = 0x802C5860; return;
            }
            0x8024B738 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B75C;
                } else {
                    cur_pc = 0x8024B740;
                }
            }
            0x8024B740 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B748u64;
                n.cycles = cyc; n.pc = 0x802B2FA0; return;
            }
            0x8024B748 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B75C;
                } else {
                    cur_pc = 0x8024B750;
                }
            }
            0x8024B750 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024B75Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8134)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024B75C => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B638; return;
                } else {
                    cur_pc = 0x8024B79C;
                }
            }
            0x8024B79C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B7AC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C0B), 0u64 as u8);
                cur_pc = 0x8024B7BC;
            }
            0x8024B7BC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024B7CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b7cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B7CC => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x7958)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B7E4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024B7F0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49ED), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802AEEC8; return;
            }
            0x8024B7F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B7F8;
                }
            }
            0x8024B7F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B800u64;
                n.cycles = cyc; n.pc = 0x802B03F4; return;
            }
            0x8024B800 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B808;
                }
            }
            0x8024B808 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B810u64;
                n.cycles = cyc; n.pc = 0x802B152C; return;
            }
            0x8024B810 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B818;
                }
            }
            0x8024B818 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B820u64;
                n.cycles = cyc; n.pc = 0x802B327C; return;
            }
            0x8024B820 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B828;
                }
            }
            0x8024B828 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B830u64;
                n.cycles = cyc; n.pc = 0x802B49AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b830(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B830 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B838;
                }
            }
            0x8024B838 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B840u64;
                n.cycles = cyc; n.pc = 0x802B6294; return;
            }
            0x8024B840 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B848;
                }
            }
            0x8024B848 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B850u64;
                n.cycles = cyc; n.pc = 0x802BB274; return;
            }
            0x8024B850 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B858;
                }
            }
            0x8024B858 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B860u64;
                n.cycles = cyc; n.pc = 0x802BBEB8; return;
            }
            0x8024B860 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B868;
                }
            }
            0x8024B868 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B870u64;
                n.cycles = cyc; n.pc = 0x802B7A88; return;
            }
            0x8024B870 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B878;
                }
            }
            0x8024B878 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B880u64;
                n.cycles = cyc; n.pc = 0x802C5AFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b880(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B888;
                }
            }
            0x8024B888 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B890u64;
                n.cycles = cyc; n.pc = 0x802CA4E0; return;
            }
            0x8024B890 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B898;
                }
            }
            0x8024B898 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024B8A4u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x802C8BB8; return;
            }
            0x8024B8A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B8AC;
                }
            }
            0x8024B8AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B8B4u64;
                n.cycles = cyc; n.pc = 0x802CBEF0; return;
            }
            0x8024B8B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B8BC;
                }
            }
            0x8024B8BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B8C4u64;
                n.cycles = cyc; n.pc = 0x802CD068; return;
            }
            0x8024B8C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B8E4; return;
                } else {
                    cur_pc = 0x8024B8CC;
                }
            }
            0x8024B8CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B8D4u64;
                n.cycles = cyc; n.pc = 0x802CFDE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b8d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B8D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024B8E4;
                } else {
                    cur_pc = 0x8024B8DC;
                }
            }
            0x8024B8DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024B8E4u64;
                n.cycles = cyc; n.pc = 0x802D0F98; return;
            }
            0x8024B8E4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024B8F4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFD78)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x288), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                cur_pc = 0x8024B910;
            }
            0x8024B910 => {
                cyc += 26;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x78), 0u64 as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x7A), 0u64 as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x7C), 0u64 as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x7D), 0u64 as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x7E), 0u64 as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024B974; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b974(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B974 => {
                cyc += 8;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x7F), 0u64 as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024B910; return;
                } else {
                    cur_pc = 0x8024B994;
                }
            }
            0x8024B994 => {
                cyc += 21;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBC000000u64;
                n.r[15] = n.r[15] | 0x406u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF8024B9E8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024b9e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024B9E8 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[12] = 0x1000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.r[1] = 0x1FFF0000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[13] = 0xFFFFFFFFB4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r[8] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.cycles = cyc; n.pc = 0x8024BA68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ba68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BA68 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x7F84)) as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[24] = 0x4700000u64;
                n.r[24] = n.r[24] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = 0xA28u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8024BAE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bae8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BAE8 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xA0000u64;
                n.r[11] = n.r[11] | 0x2832u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = 0x1E28u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = 0x1E0000u64;
                n.r[13] = n.r[13] | 0x2846u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8024BB68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bb68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BB68 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = 0x140000u64;
                n.r[9] = n.r[9] | 0x1E46u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0x140000u64;
                n.r[15] = n.r[15] | 0x3C46u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0xA0000u64;
                n.r[11] = n.r[11] | 0x1432u64;
                n.cycles = cyc; n.pc = 0x8024BBE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bbe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BBE8 => {
                cyc += 33;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0x140000u64;
                n.r[25] = n.r[25] | 0x323Cu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0x280000u64;
                n.r[13] = n.r[13] | 0x323Cu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0x280000u64;
                n.cycles = cyc; n.pc = 0x8024BC68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bc68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BC68 => {
                cyc += 33;
                n.r[9] = n.r[9] | 0x3C46u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = 0xA14u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0x141Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024BCE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bce8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BCE8 => {
                cyc += 25;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as i32) >> 3) as i64 as u64;
                n.r[5] = n.r[15];
                n.r[24] = ((n.r[5] as u32) << 3) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024BD4Cu64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x8024BD4C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024BD58u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x8024BD58 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024BD64u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x8024BD64 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[7] as i32) >> 3) as i64 as u64;
                n.r[7] = n.r[9];
                n.r[10] = ((n.r[7] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = n.r[10];
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F8C)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF8024BD94u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A467C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bd94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BD94 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024BDA4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8024BDDC;
                } else {
                    cur_pc = 0x8024BDD0;
                }
            }
            0x8024BDD0 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BE34; return;
                } else {
                    cur_pc = 0x8024BDDC;
                }
            }
            0x8024BDDC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8024BDEC;
                } else {
                    cur_pc = 0x8024BDE4;
                }
            }
            0x8024BDE4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C280; return;
                } else {
                    cur_pc = 0x8024BDEC;
                }
            }
            0x8024BDEC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x8024BDFC;
                } else {
                    cur_pc = 0x8024BDF4;
                }
            }
            0x8024BDF4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BE34; return;
                } else {
                    cur_pc = 0x8024BDFC;
                }
            }
            0x8024BDFC => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x8024BE08;
                } else {
                    cur_pc = 0x8024BE04;
                }
            }
            0x8024BE04 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C280; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024BE0C; return;
                }
            }
            0x8024BE08 => {
                cyc += 2;
                n.r[1] = 0x10u64;
                n.cycles = cyc; n.pc = 0x8024BE0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024be0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BE0C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024BE18;
                } else {
                    cur_pc = 0x8024BE14;
                }
            }
            0x8024BE14 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x20000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C268; return;
                } else {
                    cur_pc = 0x8024BE1C;
                }
            }
            0x8024BE18 => {
                cyc += 2;
                n.r[1] = 0x20000000u64;
                cur_pc = 0x8024BE1C;
            }
            0x8024BE1C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024BE2C;
                } else {
                    cur_pc = 0x8024BE24;
                }
            }
            0x8024BE24 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C384; return;
                } else {
                    cur_pc = 0x8024BE2C;
                }
            }
            0x8024BE2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3DC; return;
                } else {
                    cur_pc = 0x8024BE34;
                }
            }
            0x8024BE34 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = n.r16(n.r[24] as u32) as u64;
                n.r[1] = if (n.r[16] as i64) < (424i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x1A8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BE60; return;
                } else {
                    cur_pc = 0x8024BE48;
                }
            }
            0x8024BE48 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C060; return;
                } else {
                    cur_pc = 0x8024BE50;
                }
            }
            0x8024BE50 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C164; return;
                } else {
                    cur_pc = 0x8024BE58;
                }
            }
            0x8024BE58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024BE60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024be60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BE60 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (41i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x1A7u64;
                if b_taken {
                    cur_pc = 0x8024BE7C;
                } else {
                    cur_pc = 0x8024BE6C;
                }
            }
            0x8024BE6C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C060; return;
                } else {
                    cur_pc = 0x8024BE74;
                }
            }
            0x8024BE74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BE7C;
                }
            }
            0x8024BE7C => {
                cyc += 4;
                n.r[25] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x28u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BE8C;
                }
            }
            0x8024BE8C => {
                cyc += 6;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x790C)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024BEA4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x6u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    cur_pc = 0x8024BED0;
                } else {
                    cur_pc = 0x8024BEB8;
                }
            }
            0x8024BEB8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    cur_pc = 0x8024BED0;
                } else {
                    cur_pc = 0x8024BEC0;
                }
            }
            0x8024BEC0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    cur_pc = 0x8024BED0;
                } else {
                    cur_pc = 0x8024BEC8;
                }
            }
            0x8024BEC8 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BEFC; return;
                } else {
                    cur_pc = 0x8024BED0;
                }
            }
            0x8024BED0 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0xC4)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r[10] & n.r[1];
                n.w16((n.r[9] as u32).wrapping_add(0xC4), n.r[11] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[13] as u32).wrapping_add(0xDC), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BF20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024BEFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024befc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BEFC => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0xC4)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = n.r[15] | 0x1u64;
                n.w16((n.r[14] as u32).wrapping_add(0xC4), n.r[24] as u16);
                n.r[25] = 0x7u64;
                n.w8((n.r[8] as u32).wrapping_add(0xDC), n.r[25] as u8);
                cur_pc = 0x8024BF20;
            }
            0x8024BF20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024BF28u64;
                n.r[4] = 0x8001u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024BF28 => {
                cyc += 6;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BF40;
                }
            }
            0x8024BF40 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024BF4Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285EF4; return;
            }
            0x8024BF4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BF54;
                }
            }
            0x8024BF54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024BF5Cu64;
                n.cycles = cyc; n.pc = 0x8028B240; return;
            }
            0x8024BF5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BF64;
                }
            }
            0x8024BF64 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                n.r[15] = n.r[13] & 0x81u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024BFA8; return;
                } else {
                    cur_pc = 0x8024BF90;
                }
            }
            0x8024BF90 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x2000u64;
                n.r[31] = 0xFFFFFFFF8024BFA0u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8024BFA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024BFA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024bfa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024BFA8 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x20000000u64;
                n.r[31] = 0xFFFFFFFF8024BFB8u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8024BFB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BFC0;
                }
            }
            0x8024BFC0 => {
                cyc += 7;
                n.r[24] = 0x20000000u64;
                n.r[25] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8024BFDCu64;
                n.r[4] = 0x805Eu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024BFDC => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024BFEC;
                }
            }
            0x8024BFEC => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x4000u64;
                n.r[31] = 0xFFFFFFFF8024BFFCu64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8024BFFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

