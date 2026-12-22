// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80248F94 {
            if v_pc < 0x8024879C {
                if v_pc < 0x802483A4 {
                    if v_pc < 0x802481D4 {
                        if v_pc >= 0x8024800C && v_pc <= 0x8024809C { f_8024800c(n); }
                        else                         if v_pc >= 0x802480A4 && v_pc <= 0x80248110 { f_802480a4(n); }
                        else                         if v_pc >= 0x80248120 && v_pc <= 0x802481CC { f_80248120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802481D4 && v_pc <= 0x80248270 { f_802481d4(n); }
                        else                         if v_pc >= 0x80248280 && v_pc <= 0x802482F8 { f_80248280(n); }
                        else                         if v_pc >= 0x80248314 && v_pc <= 0x80248390 { f_80248314(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80248584 {
                        if v_pc >= 0x802483A4 && v_pc <= 0x80248438 { f_802483a4(n); }
                        else                         if v_pc >= 0x80248448 && v_pc <= 0x802484B4 { f_80248448(n); }
                        else                         if v_pc >= 0x802484EC && v_pc <= 0x80248578 { f_802484ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80248584 && v_pc <= 0x802485F8 { f_80248584(n); }
                        else                         if v_pc >= 0x80248620 && v_pc <= 0x802486A0 { f_80248620(n); }
                        else                         if v_pc >= 0x802486B4 && v_pc <= 0x80248730 { f_802486b4(n); }
                        else                         if v_pc >= 0x80248738 && v_pc <= 0x80248784 { f_80248738(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80248B8C {
                    if v_pc < 0x80248978 {
                        if v_pc >= 0x8024879C && v_pc <= 0x80248838 { f_8024879c(n); }
                        else                         if v_pc >= 0x80248840 && v_pc <= 0x802488DC { f_80248840(n); }
                        else                         if v_pc >= 0x802488EC && v_pc <= 0x8024896C { f_802488ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80248978 && v_pc <= 0x802489D8 { f_80248978(n); }
                        else                         if v_pc >= 0x802489E8 && v_pc <= 0x80248A6C { f_802489e8(n); }
                        else                         if v_pc >= 0x80248A74 && v_pc <= 0x80248AF8 { f_80248a74(n); }
                        else                         if v_pc >= 0x80248B0C && v_pc <= 0x80248B80 { f_80248b0c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80248D48 {
                        if v_pc >= 0x80248B8C && v_pc <= 0x80248C08 { f_80248b8c(n); }
                        else                         if v_pc >= 0x80248C10 && v_pc <= 0x80248CA0 { f_80248c10(n); }
                        else                         if v_pc >= 0x80248CC0 && v_pc <= 0x80248D40 { f_80248cc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80248D48 && v_pc <= 0x80248DE4 { f_80248d48(n); }
                        else                         if v_pc >= 0x80248DF8 && v_pc <= 0x80248E38 { f_80248df8(n); }
                        else                         if v_pc >= 0x80248E40 && v_pc <= 0x80248ED4 { f_80248e40(n); }
                        else                         if v_pc >= 0x80248EEC && v_pc <= 0x80248F84 { f_80248eec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8024982C {
                if v_pc < 0x802493D0 {
                    if v_pc < 0x80249138 {
                        if v_pc >= 0x80248F94 && v_pc <= 0x80249004 { f_80248f94(n); }
                        else                         if v_pc >= 0x80249010 && v_pc <= 0x8024908C { f_80249010(n); }
                        else                         if v_pc >= 0x8024909C && v_pc <= 0x80249118 { f_8024909c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80249138 && v_pc <= 0x802491A0 { f_80249138(n); }
                        else                         if v_pc >= 0x802491DC && v_pc <= 0x80249278 { f_802491dc(n); }
                        else                         if v_pc >= 0x8024928C && v_pc <= 0x802492FC { f_8024928c(n); }
                        else                         if v_pc >= 0x80249338 && v_pc <= 0x802493B4 { f_80249338(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802495A4 {
                        if v_pc >= 0x802493D0 && v_pc <= 0x80249460 { f_802493d0(n); }
                        else                         if v_pc >= 0x80249470 && v_pc <= 0x802494FC { f_80249470(n); }
                        else                         if v_pc >= 0x80249510 && v_pc <= 0x8024959C { f_80249510(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802495A4 && v_pc <= 0x80249610 { f_802495a4(n); }
                        else                         if v_pc >= 0x80249648 && v_pc <= 0x802496C0 { f_80249648(n); }
                        else                         if v_pc >= 0x802496F0 && v_pc <= 0x80249780 { f_802496f0(n); }
                        else                         if v_pc >= 0x80249788 && v_pc <= 0x80249828 { f_80249788(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80249BF0 {
                    if v_pc < 0x80249A28 {
                        if v_pc >= 0x8024982C && v_pc <= 0x802498C8 { f_8024982c(n); }
                        else                         if v_pc >= 0x802498D0 && v_pc <= 0x80249968 { f_802498d0(n); }
                        else                         if v_pc >= 0x8024997C && v_pc <= 0x80249A14 { f_8024997c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80249A28 && v_pc <= 0x80249AB4 { f_80249a28(n); }
                        else                         if v_pc >= 0x80249AC4 && v_pc <= 0x80249B2C { f_80249ac4(n); }
                        else                         if v_pc >= 0x80249B34 && v_pc <= 0x80249B7C { f_80249b34(n); }
                        else                         if v_pc >= 0x80249B84 && v_pc <= 0x80249BD8 { f_80249b84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80249DF8 {
                        if v_pc >= 0x80249BF0 && v_pc <= 0x80249C84 { f_80249bf0(n); }
                        else                         if v_pc >= 0x80249C98 && v_pc <= 0x80249D38 { f_80249c98(n); }
                        else                         if v_pc >= 0x80249D44 && v_pc <= 0x80249DE0 { f_80249d44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80249DF8 && v_pc <= 0x80249E70 { f_80249df8(n); }
                        else                         if v_pc >= 0x80249E78 && v_pc <= 0x80249F14 { f_80249e78(n); }
                        else                         if v_pc >= 0x80249F28 && v_pc <= 0x80249FB0 { f_80249f28(n); }
                        else                         if v_pc >= 0x80249FB8 && v_pc <= 0x80249FF4 { f_80249fb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8024800C || nxt > 0x80249FF4 { return; }
    }
}

pub fn f_8024800c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024800C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024805C;
                } else {
                    cur_pc = 0x80248014;
                }
            }
            0x80248014 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4A7C)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8024805C;
                } else {
                    cur_pc = 0x80248024;
                }
            }
            0x80248024 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC2A)) as u64;
                n.r[12] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[12] as u8);
                n.r[14] = n.r[13] & 0x8u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x80248040;
                }
            }
            0x80248040 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDDu64;
                n.r[31] = 0xFFFFFFFF80248054u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80248054 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x8024805C;
                }
            }
            0x8024805C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC2A)) as u64;
                n.r[15] = n.r[8] & 0x8u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x80248070;
                }
            }
            0x80248070 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x80248088;
                }
            }
            0x80248088 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x80248090;
                }
            }
            0x80248090 => {
                cyc += 3;
                n.r[9] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802480A4; return;
                } else {
                    cur_pc = 0x8024809C;
                }
            }
            0x8024809C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A7C), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802480A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802480a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802480A4 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                n.r[1] = if n.r[24] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x802480B4;
                }
            }
            0x802480B4 => {
                cyc += 6;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[1] as u32).wrapping_sub(0x7B0C)) as i32 as i64 as u64;
                let j_tgt = n.r[24] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802480CC => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7AF8));
                n.fpu_s(33, 8, 6, 0);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_d(0, 16, 8, 10);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0x3FF80000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(60, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3FC00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x80248110;
                }
            }
            0x80248110 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x7420));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248120; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248120 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7AF0));
                n.fpu_s(33, 16, 10, 0);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_d(1, 4, 16, 18);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(32, 6, 4, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x80248164;
                }
            }
            0x80248164 => {
                cyc += 4;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x7420));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x80248174;
                }
            }
            0x80248174 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80248194;
                } else {
                    cur_pc = 0x80248184;
                }
            }
            0x80248184 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    cur_pc = 0x80248194;
                }
            }
            0x80248194 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024819Cu64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x8024819C => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x100u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), 0u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDFu64;
                n.r[31] = 0xFFFFFFFF802481CCu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802481CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024822C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802481D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802481d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802481D4 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43DB)) as u64;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[8] != 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A7C), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x802481FC;
                } else {
                    cur_pc = 0x802481EC;
                }
            }
            0x802481EC => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8024822C;
                } else {
                    cur_pc = 0x802481FC;
                }
            }
            0x802481FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248204u64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x80248204 => {
                cyc += 10;
                n.r[24] = 0x0u64;
                n.r[25] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDFu64;
                n.r[31] = 0xFFFFFFFF8024822Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024822C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    cur_pc = 0x80248244;
                }
            }
            0x80248244 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    cur_pc = 0x8024824C;
                }
            }
            0x8024824C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    cur_pc = 0x8024825C;
                }
            }
            0x8024825C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    cur_pc = 0x80248270;
                }
            }
            0x80248270 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248280; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248280(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248280 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248554; return;
                } else {
                    cur_pc = 0x80248290;
                }
            }
            0x80248290 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[10] = n.r[8] & 0x2000u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802482B8;
                } else {
                    cur_pc = 0x802482A4;
                }
            }
            0x802482A4 => {
                cyc += 3;
                n.r[24] = n.r[8] & 0x10u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802482B8;
                } else {
                    cur_pc = 0x802482B0;
                }
            }
            0x802482B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A80), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248344; return;
                } else {
                    cur_pc = 0x802482B8;
                }
            }
            0x802482B8 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A80), n.r[12] as u32);
                n.r[1] = if (n.r[12] as i64) < (801i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802482E4;
                } else {
                    cur_pc = 0x802482D8;
                }
            }
            0x802482D8 => {
                cyc += 4;
                n.r[13] = 0x320u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A80), n.r[13] as u32);
                cur_pc = 0x802482E4;
            }
            0x802482E4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC28)) as u64;
                n.r[9] = n.r[11] & 0x2000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248314; return;
                } else {
                    cur_pc = 0x802482F8;
                }
            }
            0x802482F8 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A80)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A78)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80248314; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248314(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248314 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[8] & 0x10u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80248344;
                } else {
                    cur_pc = 0x80248328;
                }
            }
            0x80248328 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A80)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A78)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), n.r[13] as u32);
                cur_pc = 0x80248344;
            }
            0x80248344 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A78)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x908)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x910)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0xFFFFFE70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80248390;
                } else {
                    cur_pc = 0x80248384;
                }
            }
            0x80248384 => {
                cyc += 4;
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), n.r[25] as u32);
                cur_pc = 0x80248390;
            }
            0x80248390 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802483B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802483A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802483a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802483A4 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A78), n.r[10] as u32);
                cur_pc = 0x802483B8;
            }
            0x802483B8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[8] = n.r[15] & 0x2010u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248478; return;
                } else {
                    cur_pc = 0x802483CC;
                }
            }
            0x802483CC => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (-256i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802483F4;
                } else {
                    cur_pc = 0x802483E8;
                }
            }
            0x802483E8 => {
                cyc += 3;
                n.r[25] = 0xFFFFFFFFFFFFFF00u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x80248408;
                } else {
                    cur_pc = 0x802483F4;
                }
            }
            0x802483F4 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u16);
                cur_pc = 0x80248408;
            }
            0x80248408 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x7AE8));
                n.fpu_s(33, 4, 18, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7AE0));
                n.fpu_d(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248448; return;
                } else {
                    cur_pc = 0x80248438;
                }
            }
            0x80248438 => {
                cyc += 4;
                n.fpu_d(32, 16, 8, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x44CC));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024845C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248448; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248448(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248448 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7AD8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                cur_pc = 0x8024845C;
            }
            0x8024845C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFDFu64;
                n.r[8] = n.r[15] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248634; return;
                } else {
                    cur_pc = 0x80248478;
                }
            }
            0x80248478 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (33i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802484A0;
                } else {
                    cur_pc = 0x80248494;
                }
            }
            0x80248494 => {
                cyc += 3;
                n.r[14] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x802484B4;
                } else {
                    cur_pc = 0x802484A0;
                }
            }
            0x802484A0 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                cur_pc = 0x802484B4;
            }
            0x802484B4 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7AD0));
                n.fpu_s(33, 10, 6, 0);
                n.r[1] = 0x3FF00000u64;
                n.fpu_d(3, 16, 10, 8);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802484FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802484EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802484ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802484EC => {
                cyc += 4;
                n.fpu_d(32, 4, 16, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                if b_taken {
                    cur_pc = 0x80248514;
                } else {
                    cur_pc = 0x802484FC;
                }
            }
            0x802484FC => {
                cyc += 7;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x44CC));
                cur_pc = 0x80248514;
            }
            0x80248514 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 8, 0);
                n.fpu_d(50, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248634; return;
                } else {
                    cur_pc = 0x8024853C;
                }
            }
            0x8024853C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[8] | 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248634; return;
                } else {
                    cur_pc = 0x80248554;
                }
            }
            0x80248554 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A80), 0u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (33i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248584; return;
                } else {
                    cur_pc = 0x80248578;
                }
            }
            0x80248578 => {
                cyc += 3;
                n.r[24] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248598; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248584; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248584 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u16);
                cur_pc = 0x80248598;
            }
            0x80248598 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7AC8));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0x3FF00000u64;
                n.fpu_d(3, 8, 6, 10);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802485E0;
                } else {
                    cur_pc = 0x802485D0;
                }
            }
            0x802485D0 => {
                cyc += 4;
                n.fpu_d(32, 16, 8, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x44CC));
                if b_taken {
                    cur_pc = 0x802485F8;
                } else {
                    cur_pc = 0x802485E0;
                }
            }
            0x802485E0 => {
                cyc += 7;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x44CC));
                cur_pc = 0x802485F8;
            }
            0x802485F8 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(50, 0, 18, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248634; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248620; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248620(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248620 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[10] | 0x20u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[15] as u32);
                cur_pc = 0x80248634;
            }
            0x80248634 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC22)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80248698;
                } else {
                    cur_pc = 0x80248644;
                }
            }
            0x80248644 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80248698;
                } else {
                    cur_pc = 0x80248654;
                }
            }
            0x80248654 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80248698;
                } else {
                    cur_pc = 0x80248664;
                }
            }
            0x80248664 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80248698;
                } else {
                    cur_pc = 0x80248674;
                }
            }
            0x80248674 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80248690;
                } else {
                    cur_pc = 0x80248688;
                }
            }
            0x80248688 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80248698;
                } else {
                    cur_pc = 0x80248690;
                }
            }
            0x80248690 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248698u64;
                n.cycles = cyc; n.pc = 0x8024B188; return;
            }
            0x80248698 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802486A0u64;
                n.cycles = cyc; n.pc = 0x8024B618; return;
            }
            0x802486A0 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[9] = n.r[13] & 0x4000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802486B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802486b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802486B4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC2A)) as u64;
                n.r[15] = n.r[10] & 0x4000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802486C8;
                }
            }
            0x802486C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802486D0u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x802486D0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802486D8;
                }
            }
            0x802486D8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802486F0;
                }
            }
            0x802486F0 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802486F8;
                }
            }
            0x802486F8 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80248720;
                } else {
                    cur_pc = 0x80248714;
                }
            }
            0x80248714 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802487D0; return;
                } else {
                    cur_pc = 0x80248720;
                }
            }
            0x80248720 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x80248730;
                } else {
                    cur_pc = 0x80248728;
                }
            }
            0x80248728 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802487D0; return;
                } else {
                    cur_pc = 0x80248730;
                }
            }
            0x80248730 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248740; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248738; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248738 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248870; return;
                } else {
                    cur_pc = 0x80248740;
                }
            }
            0x80248740 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x8024874C;
                } else {
                    cur_pc = 0x80248748;
                }
            }
            0x80248748 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248870; return;
                } else {
                    cur_pc = 0x80248750;
                }
            }
            0x8024874C => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x80248750;
            }
            0x80248750 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x80248758;
                }
            }
            0x80248758 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x80248760;
                }
            }
            0x80248760 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x80248774;
                }
            }
            0x80248774 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x8024877C;
                }
            }
            0x8024877C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802487A4; return;
                } else {
                    cur_pc = 0x80248784;
                }
            }
            0x80248784 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A88)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A8C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024879C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024879c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024879C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802487A4;
                }
            }
            0x802487A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF802487B8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802487B8 => {
                cyc += 6;
                n.r[12] = 0x0u64;
                n.r[13] = 0x4000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802488CC; return;
                } else {
                    cur_pc = 0x802487D0;
                }
            }
            0x802487D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF802487E4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802487E4 => {
                cyc += 12;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80248834;
                } else {
                    cur_pc = 0x80248814;
                }
            }
            0x80248814 => {
                cyc += 6;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80248834;
                } else {
                    cur_pc = 0x8024882C;
                }
            }
            0x8024882C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80248838;
                } else {
                    cur_pc = 0x80248834;
                }
            }
            0x80248834 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80248838;
            }
            0x80248838 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248858; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248840; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248840(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248840 => {
                cyc += 6;
                n.r[24] = 0x0u64;
                n.r[25] = 0x8000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802488CC;
                } else {
                    cur_pc = 0x80248858;
                }
            }
            0x80248858 => {
                cyc += 6;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802488CC;
                } else {
                    cur_pc = 0x80248870;
                }
            }
            0x80248870 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802488A4;
                } else {
                    cur_pc = 0x80248884;
                }
            }
            0x80248884 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A88)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A8C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x802488CC;
                } else {
                    cur_pc = 0x8024889C;
                }
            }
            0x8024889C => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802488CC;
                } else {
                    cur_pc = 0x802488A4;
                }
            }
            0x802488A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF802488B8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802488B8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                cur_pc = 0x802488CC;
            }
            0x802488CC => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43DC)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802489A0; return;
                } else {
                    cur_pc = 0x802488DC;
                }
            }
            0x802488DC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248910; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802488EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802488ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802488EC => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[25] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80248910;
                } else {
                    cur_pc = 0x80248908;
                }
            }
            0x80248908 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802489A0; return;
                } else {
                    cur_pc = 0x80248910;
                }
            }
            0x80248910 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248918u64;
                n.cycles = cyc; n.pc = 0x802B899C; return;
            }
            0x80248918 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x8024893C;
                } else {
                    cur_pc = 0x80248934;
                }
            }
            0x80248934 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248998; return;
                } else {
                    cur_pc = 0x8024893C;
                }
            }
            0x8024893C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248944u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80248944 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802489A0; return;
                } else {
                    cur_pc = 0x8024894C;
                }
            }
            0x8024894C => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8024896C;
                } else {
                    cur_pc = 0x80248964;
                }
            }
            0x80248964 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248980; return;
                } else {
                    cur_pc = 0x8024896C;
                }
            }
            0x8024896C => {
                cyc += 3;
                n.r[24] = 0u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x1801u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248980; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248978; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248978 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80248988;
                } else {
                    cur_pc = 0x80248980;
                }
            }
            0x80248980 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248988u64;
                n.cycles = cyc; n.pc = 0x802AEEC8; return;
            }
            0x80248988 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248990u64;
                n.cycles = cyc; n.pc = 0x802B8AE4; return;
            }
            0x80248990 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802489A0;
                } else {
                    cur_pc = 0x80248998;
                }
            }
            0x80248998 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802489A0u64;
                n.cycles = cyc; n.pc = 0x8026510C; return;
            }
            0x802489A0 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802489C8;
                } else {
                    cur_pc = 0x802489B0;
                }
            }
            0x802489B0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4A84)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802489C8;
                } else {
                    cur_pc = 0x802489C0;
                }
            }
            0x802489C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802489C8u64;
                n.cycles = cyc; n.pc = 0x8024B7AC; return;
            }
            0x802489C8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x359E)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802489F0; return;
                } else {
                    cur_pc = 0x802489D8;
                }
            }
            0x802489D8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802489F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802489E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802489e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802489E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802489F0u64;
                n.cycles = cyc; n.pc = 0x80294F00; return;
            }
            0x802489F0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248ABC; return;
                } else {
                    cur_pc = 0x80248A00;
                }
            }
            0x80248A00 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[12] = n.r[15] & 0x81u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248ABC; return;
                } else {
                    cur_pc = 0x80248A14;
                }
            }
            0x80248A14 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[25] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80248A40;
                } else {
                    cur_pc = 0x80248A30;
                }
            }
            0x80248A30 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80248A40;
                } else {
                    cur_pc = 0x80248A38;
                }
            }
            0x80248A38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248A40u64;
                n.cycles = cyc; n.pc = 0x802BA354; return;
            }
            0x80248A40 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80248A64;
                } else {
                    cur_pc = 0x80248A5C;
                }
            }
            0x80248A5C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248ABC; return;
                } else {
                    cur_pc = 0x80248A64;
                }
            }
            0x80248A64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248A6Cu64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80248A6C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248ABC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248A74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248a74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248A74 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80248ABC;
                } else {
                    cur_pc = 0x80248A84;
                }
            }
            0x80248A84 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80248ABC;
                } else {
                    cur_pc = 0x80248A94;
                }
            }
            0x80248A94 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80248ABC;
                } else {
                    cur_pc = 0x80248AA4;
                }
            }
            0x80248AA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248AACu64;
                n.cycles = cyc; n.pc = 0x802C1B9C; return;
            }
            0x80248AAC => {
                cyc += 4;
                n.r[16] = n.r[2];
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF80248ABCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024A92C; return;
            }
            0x80248ABC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248B60; return;
                } else {
                    cur_pc = 0x80248ACC;
                }
            }
            0x80248ACC => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248B60; return;
                } else {
                    cur_pc = 0x80248ADC;
                }
            }
            0x80248ADC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248AE4u64;
                n.cycles = cyc; n.pc = 0x802D291C; return;
            }
            0x80248AE4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248B60; return;
                } else {
                    cur_pc = 0x80248AF8;
                }
            }
            0x80248AF8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248B60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248B0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248b0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248B0C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x33u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80248B60;
                } else {
                    cur_pc = 0x80248B20;
                }
            }
            0x80248B20 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[15] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80248B44;
                } else {
                    cur_pc = 0x80248B3C;
                }
            }
            0x80248B3C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80248B60;
                } else {
                    cur_pc = 0x80248B44;
                }
            }
            0x80248B44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248B4Cu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80248B4C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80248B60;
                } else {
                    cur_pc = 0x80248B54;
                }
            }
            0x80248B54 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80248B60u64;
                n.r[5] = 0x2000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x80248B60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248B68u64;
                n.cycles = cyc; n.pc = 0x8029DDC8; return;
            }
            0x80248B68 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248CC8; return;
                } else {
                    cur_pc = 0x80248B78;
                }
            }
            0x80248B78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248B80u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF4), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C1AA0; return;
            }
            0x80248B80 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF80248B8Cu64;
                n.w8((n.r[1] as u32).wrapping_add(0x7806), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802BC5E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248b8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248B8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248B94u64;
                n.cycles = cyc; n.pc = 0x8024B5E8; return;
            }
            0x80248B94 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248BA0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x8028F794; return;
            }
            0x80248BA0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248BACu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x80291FAC; return;
            }
            0x80248BAC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80248BB8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802688C4; return;
            }
            0x80248BB8 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[11] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80248BE4;
                } else {
                    cur_pc = 0x80248BD4;
                }
            }
            0x80248BD4 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80248BE4;
                } else {
                    cur_pc = 0x80248BDC;
                }
            }
            0x80248BDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248BE4u64;
                n.cycles = cyc; n.pc = 0x8026FEC4; return;
            }
            0x80248BE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248BECu64;
                n.cycles = cyc; n.pc = 0x80281CE4; return;
            }
            0x80248BEC => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[15] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248C10; return;
                } else {
                    cur_pc = 0x80248C08;
                }
            }
            0x80248C08 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248C2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248C10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248c10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248C10 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80248C2Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80297804; return;
            }
            0x80248C2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248C34u64;
                n.cycles = cyc; n.pc = 0x8029E0AC; return;
            }
            0x80248C34 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[25] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80248C58;
                } else {
                    cur_pc = 0x80248C50;
                }
            }
            0x80248C50 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80248C7C;
                } else {
                    cur_pc = 0x80248C58;
                }
            }
            0x80248C58 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80248C7C;
                } else {
                    cur_pc = 0x80248C6C;
                }
            }
            0x80248C6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248C74u64;
                n.cycles = cyc; n.pc = 0x8024A348; return;
            }
            0x80248C74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248C7Cu64;
                n.cycles = cyc; n.pc = 0x8024ADD8; return;
            }
            0x80248C7C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248CC8; return;
                } else {
                    cur_pc = 0x80248C90;
                }
            }
            0x80248C90 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7C00)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248CC8; return;
                } else {
                    cur_pc = 0x80248CA0;
                }
            }
            0x80248CA0 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x5Bu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248CC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248CC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248cc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248CC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248CC8u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C00), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x80248CC8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248D48; return;
                } else {
                    cur_pc = 0x80248CD8;
                }
            }
            0x80248CD8 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248D48; return;
                } else {
                    cur_pc = 0x80248CE8;
                }
            }
            0x80248CE8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248D98; return;
                } else {
                    cur_pc = 0x80248CFC;
                }
            }
            0x80248CFC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1468)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248D98; return;
                } else {
                    cur_pc = 0x80248D0C;
                }
            }
            0x80248D0C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4B3A)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80248D3C;
                } else {
                    cur_pc = 0x80248D2C;
                }
            }
            0x80248D2C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80248D3C;
                } else {
                    cur_pc = 0x80248D34;
                }
            }
            0x80248D34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80248D40;
                } else {
                    cur_pc = 0x80248D3C;
                }
            }
            0x80248D3C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80248D40;
            }
            0x80248D40 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248D98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248D48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248d48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248D48 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80248D98;
                } else {
                    cur_pc = 0x80248D5C;
                }
            }
            0x80248D5C => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A5C)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80248D98;
                } else {
                    cur_pc = 0x80248D6C;
                }
            }
            0x80248D6C => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A58)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A5C), n.r[10] as u32);
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF80248D98u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7FC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80248D98 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248DA4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A5510; return;
            }
            0x80248DA4 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80248DC8;
                } else {
                    cur_pc = 0x80248DC0;
                }
            }
            0x80248DC0 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80248DD0;
                } else {
                    cur_pc = 0x80248DC8;
                }
            }
            0x80248DC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248DD0u64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x80248DD0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x58u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248E28; return;
                } else {
                    cur_pc = 0x80248DE4;
                }
            }
            0x80248DE4 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248E28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248DF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248df8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248DF8 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4410)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80248E28;
                } else {
                    cur_pc = 0x80248E08;
                }
            }
            0x80248E08 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248E40; return;
                } else {
                    cur_pc = 0x80248E18;
                }
            }
            0x80248E18 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248E20u64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x80248E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248E40; return;
                } else {
                    cur_pc = 0x80248E28;
                }
            }
            0x80248E28 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248E40; return;
                } else {
                    cur_pc = 0x80248E38;
                }
            }
            0x80248E38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248E40u64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248e40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248E40 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[1] = 0xA580u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xA918u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xACB0u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0xB650u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1410u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1478u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0xE00)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                cur_pc = 0x80248EC0;
            }
            0x80248EC0 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80248ED4u64;
                n.r[7] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD1F8; return;
            }
            0x80248ED4 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248F10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248EEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248eec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248EEC => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80248F10;
                } else {
                    cur_pc = 0x80248EF4;
                }
            }
            0x80248EF4 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80248F10u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295C70; return;
            }
            0x80248F10 => {
                cyc += 26;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xA4E0u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FD0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7FC8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7FC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF80248F78u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x7FB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4CDC; return;
            }
            0x80248F78 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248F84u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x7FA4)) as u64;
                n.cycles = cyc; n.pc = 0x8027E9B8; return;
            }
            0x80248F84 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80248FC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80248F94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80248f94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80248F94 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80248FB4;
                } else {
                    cur_pc = 0x80248FA4;
                }
            }
            0x80248FA4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80248FC4;
                } else {
                    cur_pc = 0x80248FB4;
                }
            }
            0x80248FB4 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1467)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80248FD4;
                } else {
                    cur_pc = 0x80248FC4;
                }
            }
            0x80248FC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248FCCu64;
                n.cycles = cyc; n.pc = 0x802C0574; return;
            }
            0x80248FCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80248FD4u64;
                n.cycles = cyc; n.pc = 0x802BCA2C; return;
            }
            0x80248FD4 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249010; return;
                } else {
                    cur_pc = 0x80248FE4;
                }
            }
            0x80248FE4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248FF0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x8028DF14; return;
            }
            0x80248FF0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80248FFCu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x802906C0; return;
            }
            0x80248FFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249004u64;
                n.cycles = cyc; n.pc = 0x80292830; return;
            }
            0x80249004 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80249010u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.cycles = cyc; n.pc = 0x8028C874; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249010 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024908C;
                } else {
                    cur_pc = 0x80249024;
                }
            }
            0x80249024 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[11] & 0x40u64;
                if b_taken {
                    cur_pc = 0x80249048;
                } else {
                    cur_pc = 0x80249040;
                }
            }
            0x80249040 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80249050;
                } else {
                    cur_pc = 0x80249048;
                }
            }
            0x80249048 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249050u64;
                n.cycles = cyc; n.pc = 0x8026420C; return;
            }
            0x80249050 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x2104u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x8024907C;
                } else {
                    cur_pc = 0x80249074;
                }
            }
            0x80249074 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249178; return;
                } else {
                    cur_pc = 0x8024907C;
                }
            }
            0x8024907C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249084u64;
                n.cycles = cyc; n.pc = 0x80262BF4; return;
            }
            0x80249084 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249178; return;
                } else {
                    cur_pc = 0x8024908C;
                }
            }
            0x8024908C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803C0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x18C8)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249178; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024909C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024909c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024909C => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802490EC;
                } else {
                    cur_pc = 0x802490CC;
                }
            }
            0x802490CC => {
                cyc += 6;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802490EC;
                } else {
                    cur_pc = 0x802490E4;
                }
            }
            0x802490E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802490F0;
                } else {
                    cur_pc = 0x802490EC;
                }
            }
            0x802490EC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802490F0;
            }
            0x802490F0 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80249108;
                } else {
                    cur_pc = 0x802490F8;
                }
            }
            0x802490F8 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249178; return;
                } else {
                    cur_pc = 0x80249108;
                }
            }
            0x80249108 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249110u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80249110 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249178; return;
                } else {
                    cur_pc = 0x80249118;
                }
            }
            0x80249118 => {
                cyc += 8;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), n.r[8] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x2Bu64;
                n.r[31] = 0xFFFFFFFF80249138u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249138(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249138 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8024916C;
                } else {
                    cur_pc = 0x80249150;
                }
            }
            0x80249150 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024916C;
                } else {
                    cur_pc = 0x80249158;
                }
            }
            0x80249158 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80249164u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x80249164 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80249178;
                } else {
                    cur_pc = 0x8024916C;
                }
            }
            0x8024916C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80249178u64;
                n.r[5] = 0x8000000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x80249178 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249180u64;
                n.cycles = cyc; n.pc = 0x802A64A4; return;
            }
            0x80249180 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249188u64;
                n.cycles = cyc; n.pc = 0x802886A0; return;
            }
            0x80249188 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802491A0;
                } else {
                    cur_pc = 0x80249198;
                }
            }
            0x80249198 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802491A0u64;
                n.cycles = cyc; n.pc = 0x802CF1A4; return;
            }
            0x802491A0 => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF802491DCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80279514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802491dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802491DC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802491E8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80277620; return;
            }
            0x802491E8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF802491F4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D810; return;
            }
            0x802491F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802491FCu64;
                n.cycles = cyc; n.pc = 0x802C2054; return;
            }
            0x802491FC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80249214;
                } else {
                    cur_pc = 0x8024920C;
                }
            }
            0x8024920C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249214u64;
                n.cycles = cyc; n.pc = 0x8026A9B4; return;
            }
            0x80249214 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249248u64;
                n.cycles = cyc; n.pc = 0x8024C414; return;
            }
            0x80249248 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x2444u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & n.r[1];
                if b_taken {
                    cur_pc = 0x80249278;
                } else {
                    cur_pc = 0x80249270;
                }
            }
            0x80249270 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802492C8; return;
                } else {
                    cur_pc = 0x80249278;
                }
            }
            0x80249278 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802492C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024928C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024928c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024928C => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[5] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802492C4u64;
                n.cycles = cyc; n.pc = 0x802639B4; return;
            }
            0x802492C4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x802492C8;
            }
            0x802492C8 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = n.r[24] & 0x1000u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[25] & 0x2u64;
                if b_taken {
                    cur_pc = 0x802492EC;
                } else {
                    cur_pc = 0x802492E4;
                }
            }
            0x802492E4 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249580; return;
                } else {
                    cur_pc = 0x802492EC;
                }
            }
            0x802492EC => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024933C; return;
                } else {
                    cur_pc = 0x802492F4;
                }
            }
            0x802492F4 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024933C; return;
                } else {
                    cur_pc = 0x802492FC;
                }
            }
            0x802492FC => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[6] = n.r[14];
                n.r[15] = n.lo;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249338u64;
                n.cycles = cyc; n.pc = 0x8025C878; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249338(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249338 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x8024933C;
            }
            0x8024933C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80249374;
                } else {
                    cur_pc = 0x8024934C;
                }
            }
            0x8024934C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x6A12)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x80249374;
                } else {
                    cur_pc = 0x80249360;
                }
            }
            0x80249360 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (9i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249440; return;
                } else {
                    cur_pc = 0x80249374;
                }
            }
            0x80249374 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    cur_pc = 0x802493A4;
                } else {
                    cur_pc = 0x80249388;
                }
            }
            0x80249388 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x802493A4;
                } else {
                    cur_pc = 0x80249390;
                }
            }
            0x80249390 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (9i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249410; return;
                } else {
                    cur_pc = 0x802493A4;
                }
            }
            0x802493A4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802493D0; return;
                } else {
                    cur_pc = 0x802493B4;
                }
            }
            0x802493B4 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x6A04)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249410; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802493D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802493d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802493D0 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802493F8;
                } else {
                    cur_pc = 0x802493E8;
                }
            }
            0x802493E8 => {
                cyc += 4;
                n.r[11] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x80249440;
                } else {
                    cur_pc = 0x802493F8;
                }
            }
            0x802493F8 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), n.r[13] as u16);
                if b_taken {
                    cur_pc = 0x80249440;
                } else {
                    cur_pc = 0x80249410;
                }
            }
            0x80249410 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x8024942C;
                } else {
                    cur_pc = 0x80249424;
                }
            }
            0x80249424 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x80249440;
                } else {
                    cur_pc = 0x8024942C;
                }
            }
            0x8024942C => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), n.r[25] as u16);
                cur_pc = 0x80249440;
            }
            0x80249440 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802494EC; return;
                } else {
                    cur_pc = 0x80249450;
                }
            }
            0x80249450 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802494EC; return;
                } else {
                    cur_pc = 0x80249460;
                }
            }
            0x80249460 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x355E)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802494EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249470; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249470(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249470 => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[11] as u32, n.r[1] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[24] = 0x0u64;
                n.r[24] = n.r[24] ^ n.r[9];
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[14] = 0x55u64;
                n.r[12] = n.lo;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[6] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802494C4;
                } else {
                    cur_pc = 0x802494BC;
                }
            }
            0x802494BC => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[6] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x802494C4;
            }
            0x802494C4 => {
                cyc += 9;
                n.r[1] = 0x1000u64;
                n.r[1] = n.r[1] ^ n.r[8];
                n.r[24] = n.r[24] | n.r[1];
                n.r[24] = if n.r[24] < 0x1u64 { 1 } else { 0 };
                n.r[10] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[7] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFF99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802494E8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80295EFC; return;
            }
            0x802494E8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x802494EC;
            }
            0x802494EC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249544; return;
                } else {
                    cur_pc = 0x802494FC;
                }
            }
            0x802494FC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x6A12)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249544; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249510; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249510 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80249544;
                } else {
                    cur_pc = 0x80249528;
                }
            }
            0x80249528 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249544;
                } else {
                    cur_pc = 0x80249530;
                }
            }
            0x80249530 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249540u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A1A8; return;
            }
            0x80249540 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x80249544;
            }
            0x80249544 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80249564;
                } else {
                    cur_pc = 0x8024955C;
                }
            }
            0x8024955C => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80249578;
                } else {
                    cur_pc = 0x80249564;
                }
            }
            0x80249564 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249580;
                } else {
                    cur_pc = 0x80249578;
                }
            }
            0x80249578 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249580u64;
                n.cycles = cyc; n.pc = 0x8025C5D0; return;
            }
            0x80249580 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x1801u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802495A4; return;
                } else {
                    cur_pc = 0x8024959C;
                }
            }
            0x8024959C => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249610; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802495A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802495a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802495A4 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x96u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x802495D4;
                } else {
                    cur_pc = 0x802495B8;
                }
            }
            0x802495B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x802495D4;
                } else {
                    cur_pc = 0x802495CC;
                }
            }
            0x802495CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802495D4u64;
                n.r[4] = 0x8040u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802495D4 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B81)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80249610;
                } else {
                    cur_pc = 0x802495F4;
                }
            }
            0x802495F4 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249610;
                } else {
                    cur_pc = 0x80249608;
                }
            }
            0x80249608 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249610u64;
                n.r[4] = 0x803Fu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80249610 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249648u64;
                n.cycles = cyc; n.pc = 0x8024C404; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249648(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249648 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[13] & 0x440u64;
                if b_taken {
                    cur_pc = 0x80249670;
                } else {
                    cur_pc = 0x80249668;
                }
            }
            0x80249668 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249760; return;
                } else {
                    cur_pc = 0x80249670;
                }
            }
            0x80249670 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A54)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0xA1u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249760; return;
                } else {
                    cur_pc = 0x80249690;
                }
            }
            0x80249690 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A50)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249760; return;
                } else {
                    cur_pc = 0x802496A0;
                }
            }
            0x802496A0 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A50), n.r[15] as u8);
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249760; return;
                } else {
                    cur_pc = 0x802496C0;
                }
            }
            0x802496C0 => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249710; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802496F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802496f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802496F0 => {
                cyc += 6;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80249710;
                } else {
                    cur_pc = 0x80249708;
                }
            }
            0x80249708 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80249714;
                } else {
                    cur_pc = 0x80249710;
                }
            }
            0x80249710 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80249714;
            }
            0x80249714 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80249730;
                } else {
                    cur_pc = 0x8024971C;
                }
            }
            0x8024971C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249760;
                } else {
                    cur_pc = 0x80249730;
                }
            }
            0x80249730 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80249744u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80249744 => {
                cyc += 7;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4870)) as u64;
                n.r[24] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF80249760u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80249760 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802497D0; return;
                } else {
                    cur_pc = 0x80249778;
                }
            }
            0x80249778 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802497D0; return;
                } else {
                    cur_pc = 0x80249780;
                }
            }
            0x80249780 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249788u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249788(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249788 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802497D0;
                } else {
                    cur_pc = 0x80249790;
                }
            }
            0x80249790 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8024979Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x8024979C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802497C4;
                } else {
                    cur_pc = 0x802497A4;
                }
            }
            0x802497A4 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7740)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x12Du64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802497D0;
                } else {
                    cur_pc = 0x802497C4;
                }
            }
            0x802497C4 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802497D0u64;
                n.r[5] = 0x8000000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x802497D0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024982C; return;
                } else {
                    cur_pc = 0x802497E4;
                }
            }
            0x802497E4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024982C; return;
                } else {
                    cur_pc = 0x802497F8;
                }
            }
            0x802497F8 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249828u64;
                n.cycles = cyc; n.pc = 0x8029A518; return;
            }
            0x80249828 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x8024982C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024982c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024982C => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[8] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024985Cu64;
                n.cycles = cyc; n.pc = 0x80259C24; return;
            }
            0x8024985C => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8024987C;
                } else {
                    cur_pc = 0x80249874;
                }
            }
            0x80249874 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x802498B0;
                } else {
                    cur_pc = 0x8024987C;
                }
            }
            0x8024987C => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[13] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802498ACu64;
                n.cycles = cyc; n.pc = 0x80274BF0; return;
            }
            0x802498AC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x802498B0;
            }
            0x802498B0 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x20000000u64;
                let b_taken = n.r[12] != n.r[1];
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249A00; return;
                } else {
                    cur_pc = 0x802498C8;
                }
            }
            0x802498C8 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802498D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802498d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802498D0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC28)) as u64;
                n.r[8] = n.r[24] & 0x10u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80249968;
                } else {
                    cur_pc = 0x802498E4;
                }
            }
            0x802498E4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0xC2A)) as u64;
                n.r[25] = n.r[9] & 0x10u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80249968;
                } else {
                    cur_pc = 0x802498F8;
                }
            }
            0x802498F8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (107i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80249954;
                } else {
                    cur_pc = 0x8024990C;
                }
            }
            0x8024990C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80249954;
                } else {
                    cur_pc = 0x80249920;
                }
            }
            0x80249920 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80249954;
                } else {
                    cur_pc = 0x80249928;
                }
            }
            0x80249928 => {
                cyc += 4;
                n.r[4] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF80249938u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80249938 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Du64;
                n.r[31] = 0xFFFFFFFF8024994Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8024994C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80249968;
                } else {
                    cur_pc = 0x80249954;
                }
            }
            0x80249954 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF80249968u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80249968 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC28)) as u64;
                n.r[12] = n.r[10] & 0x2000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024997C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024997c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024997C => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC2A)) as u64;
                n.r[24] = n.r[13] & 0x2000u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80249A00;
                } else {
                    cur_pc = 0x80249990;
                }
            }
            0x80249990 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (95i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802499EC;
                } else {
                    cur_pc = 0x802499A4;
                }
            }
            0x802499A4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802499EC;
                } else {
                    cur_pc = 0x802499B8;
                }
            }
            0x802499B8 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802499EC;
                } else {
                    cur_pc = 0x802499C0;
                }
            }
            0x802499C0 => {
                cyc += 4;
                n.r[4] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF802499D0u64;
                n.r[4] = n.r[25];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802499D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Du64;
                n.r[31] = 0xFFFFFFFF802499E4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802499E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80249A00;
                } else {
                    cur_pc = 0x802499EC;
                }
            }
            0x802499EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF80249A00u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80249A00 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r[15] & 0x1000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249A28; return;
                } else {
                    cur_pc = 0x80249A14;
                }
            }
            0x80249A14 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC2A)) as u64;
                n.r[10] = n.r[11] & 0x1000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249A50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249A28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249a28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249A28 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0xC28)) as u64;
                n.r[13] = n.r[12] & 0x8000u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A3C;
                }
            }
            0x80249A3C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC2A)) as u64;
                n.r[9] = n.r[24] & 0x8000u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A50;
                }
            }
            0x80249A50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249A58u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80249A58 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A60;
                }
            }
            0x80249A60 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A74;
                }
            }
            0x80249A74 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A8C;
                }
            }
            0x80249A8C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249A94;
                }
            }
            0x80249A94 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D9)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249AA4;
                }
            }
            0x80249AA4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249AB4;
                }
            }
            0x80249AB4 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249AC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249ac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249AC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249ACCu64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80249ACC => {
                cyc += 3;
                n.r[12] = n.r[2] & 0x8000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80249AF4;
                } else {
                    cur_pc = 0x80249AD8;
                }
            }
            0x80249AD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249AE0u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80249AE0 => {
                cyc += 3;
                n.r[13] = n.r[2] & 0x1u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80249AF4;
                } else {
                    cur_pc = 0x80249AEC;
                }
            }
            0x80249AEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249AF4u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80249AF4 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                let b_taken = n.r[24] != 0u64;
                n.r[1] = if n.r[25] < 0x101u64 { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80249B1C;
                } else {
                    cur_pc = 0x80249B14;
                }
            }
            0x80249B14 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249B64; return;
                } else {
                    cur_pc = 0x80249B1C;
                }
            }
            0x80249B1C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x80249B2C;
                } else {
                    cur_pc = 0x80249B24;
                }
            }
            0x80249B24 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249C28; return;
                } else {
                    cur_pc = 0x80249B2C;
                }
            }
            0x80249B2C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249B3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249B34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249b34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249B34 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249BC4; return;
                } else {
                    cur_pc = 0x80249B3C;
                }
            }
            0x80249B3C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x80249B48;
                } else {
                    cur_pc = 0x80249B44;
                }
            }
            0x80249B44 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249BC4; return;
                } else {
                    cur_pc = 0x80249B4C;
                }
            }
            0x80249B48 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x80249B4C;
            }
            0x80249B4C => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249B5C;
                } else {
                    cur_pc = 0x80249B54;
                }
            }
            0x80249B54 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249D64; return;
                } else {
                    cur_pc = 0x80249B5C;
                }
            }
            0x80249B5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249B64;
                }
            }
            0x80249B64 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80249B7C;
                } else {
                    cur_pc = 0x80249B74;
                }
            }
            0x80249B74 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249BC4; return;
                } else {
                    cur_pc = 0x80249B7C;
                }
            }
            0x80249B7C => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249B8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249B84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249b84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249B84 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249D14; return;
                } else {
                    cur_pc = 0x80249B8C;
                }
            }
            0x80249B8C => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80249B9C;
                } else {
                    cur_pc = 0x80249B94;
                }
            }
            0x80249B94 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249D8C; return;
                } else {
                    cur_pc = 0x80249B9C;
                }
            }
            0x80249B9C => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80249BAC;
                } else {
                    cur_pc = 0x80249BA4;
                }
            }
            0x80249BA4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249C28; return;
                } else {
                    cur_pc = 0x80249BAC;
                }
            }
            0x80249BAC => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80249BBC;
                } else {
                    cur_pc = 0x80249BB4;
                }
            }
            0x80249BB4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249D8C; return;
                } else {
                    cur_pc = 0x80249BBC;
                }
            }
            0x80249BBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249BC4;
                }
            }
            0x80249BC4 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249BF8; return;
                } else {
                    cur_pc = 0x80249BD8;
                }
            }
            0x80249BD8 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A88)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A8C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249BF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249BF0 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249BF8;
                }
            }
            0x80249BF8 => {
                cyc += 10;
                n.r[12] = 0x0u64;
                n.r[13] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF80249C20u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80249C20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249C28;
                }
            }
            0x80249C28 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80249C78;
                } else {
                    cur_pc = 0x80249C58;
                }
            }
            0x80249C58 => {
                cyc += 6;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80249C78;
                } else {
                    cur_pc = 0x80249C70;
                }
            }
            0x80249C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80249C7C;
                } else {
                    cur_pc = 0x80249C78;
                }
            }
            0x80249C78 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80249C7C;
            }
            0x80249C7C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249CC8; return;
                } else {
                    cur_pc = 0x80249C84;
                }
            }
            0x80249C84 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249CC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249C98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249c98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249C98 => {
                cyc += 10;
                n.r[8] = 0x0u64;
                n.r[9] = 0x8000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF80249CC0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80249CC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249CC8;
                }
            }
            0x80249CC8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249CDC;
                }
            }
            0x80249CDC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80249CF0u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80249CF0 => {
                cyc += 7;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4870)) as u64;
                n.r[24] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF80249D0Cu64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80249D0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249D14;
                }
            }
            0x80249D14 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x6A18)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249D24;
                }
            }
            0x80249D24 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF80249D38u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80249D38 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80249D44u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249d44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249D44 => {
                cyc += 3;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80249D50u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80260B40; return;
            }
            0x80249D50 => {
                cyc += 3;
                n.r[4] = 0x200000u64;
                n.r[31] = 0xFFFFFFFF80249D5Cu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x80249D5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249D64;
                }
            }
            0x80249D64 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x6B04)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249D74;
                }
            }
            0x80249D74 => {
                cyc += 6;
                n.r[12] = 0x4000u64;
                n.r[13] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249D8C;
                }
            }
            0x80249D8C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[8] = n.r[15] & 0x1000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249DA0;
                }
            }
            0x80249DA0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E78; return;
                } else {
                    cur_pc = 0x80249DB0;
                }
            }
            0x80249DB0 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E00; return;
                } else {
                    cur_pc = 0x80249DE0;
                }
            }
            0x80249DE0 => {
                cyc += 6;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[9] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249E00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249DF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249df8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249DF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80249E04;
                } else {
                    cur_pc = 0x80249E00;
                }
            }
            0x80249E00 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80249E04;
            }
            0x80249E04 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80249E48;
                } else {
                    cur_pc = 0x80249E0C;
                }
            }
            0x80249E0C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80249E48;
                } else {
                    cur_pc = 0x80249E20;
                }
            }
            0x80249E20 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[25] as u32).wrapping_add(0x38)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[13] = n.r[12] | 0x1u64;
                n.w16((n.r[25] as u32).wrapping_add(0x38), n.r[13] as u16);
                n.r[10] = 0x7u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[24] as u32).wrapping_add(0x50), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80249E70;
                } else {
                    cur_pc = 0x80249E48;
                }
            }
            0x80249E48 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x38)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r[11] & n.r[1];
                n.w16((n.r[15] as u32).wrapping_add(0x38), n.r[8] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = 0x8u64;
                n.w8((n.r[14] as u32).wrapping_add(0x50), n.r[9] as u8);
                cur_pc = 0x80249E70;
            }
            0x80249E70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80249E78u64;
                n.r[4] = 0x8000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249e78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249E78 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[12] as u32, n.r[1] as u32);
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80249EB0u64;
                n.cycles = cyc; n.pc = 0x8026BBD0; return;
            }
            0x80249EB0 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44EA)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80249EF0;
                } else {
                    cur_pc = 0x80249EC4;
                }
            }
            0x80249EC4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D9)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80249EF0;
                } else {
                    cur_pc = 0x80249ED4;
                }
            }
            0x80249ED4 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80249EF0;
                } else {
                    cur_pc = 0x80249EE4;
                }
            }
            0x80249EE4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF80249EF0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB16)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024BDA4; return;
            }
            0x80249EF0 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x444u64;
                if b_taken {
                    cur_pc = 0x80249F14;
                } else {
                    cur_pc = 0x80249F0C;
                }
            }
            0x80249F0C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A010; return;
                } else {
                    cur_pc = 0x80249F14;
                }
            }
            0x80249F14 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A010; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80249F28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249f28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249F28 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7BC8)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A010; return;
                } else {
                    cur_pc = 0x80249F38;
                }
            }
            0x80249F38 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80249F74;
                } else {
                    cur_pc = 0x80249F4C;
                }
            }
            0x80249F4C => {
                cyc += 10;
                n.r[10] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x741C)) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.r[24] = n.r[16] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[24];
                if b_taken {
                    cur_pc = 0x80249F78;
                } else {
                    cur_pc = 0x80249F74;
                }
            }
            0x80249F74 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80249F78;
            }
            0x80249F78 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A010; return;
                } else {
                    cur_pc = 0x80249F80;
                }
            }
            0x80249F80 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[9] & 0x440u64;
                if b_taken {
                    cur_pc = 0x80249FA4;
                } else {
                    cur_pc = 0x80249F9C;
                }
            }
            0x80249F9C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80249FB0;
                } else {
                    cur_pc = 0x80249FA4;
                }
            }
            0x80249FA4 => {
                cyc += 3;
                n.r[11] = 0xB4u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80249FB8; return;
                } else {
                    cur_pc = 0x80249FB0;
                }
            }
            0x80249FB0 => {
                cyc += 3;
                n.r[12] = 0xFFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x4A), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x80249FB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80249fb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80249FB8 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A000; return;
                } else {
                    cur_pc = 0x80249FD0;
                }
            }
            0x80249FD0 => {
                cyc += 4;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80249FE8;
                } else {
                    cur_pc = 0x80249FE0;
                }
            }
            0x80249FE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[25];
                if b_taken {
                    cur_pc = 0x80249FF4;
                } else {
                    cur_pc = 0x80249FE8;
                }
            }
            0x80249FE8 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x80249FF4;
            }
            0x80249FF4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD6), n.r[16] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024A054; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024A000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

