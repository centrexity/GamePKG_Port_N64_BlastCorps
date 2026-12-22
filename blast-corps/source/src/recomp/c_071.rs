// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80274FDC {
            if v_pc < 0x80274758 {
                if v_pc < 0x802743F4 {
                    if v_pc < 0x802741C0 {
                        if v_pc >= 0x80274014 && v_pc <= 0x80274088 { f_80274014(n); }
                        else                         if v_pc >= 0x8027408C && v_pc <= 0x80274120 { f_8027408c(n); }
                        else                         if v_pc >= 0x80274124 && v_pc <= 0x802741BC { f_80274124(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802741C0 && v_pc <= 0x80274240 { f_802741c0(n); }
                        else                         if v_pc >= 0x80274244 && v_pc <= 0x80274290 { f_80274244(n); }
                        else                         if v_pc >= 0x802742D8 && v_pc <= 0x80274368 { f_802742d8(n); }
                        else                         if v_pc >= 0x80274374 && v_pc <= 0x80274374 { f_80274374(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80274574 {
                        if v_pc >= 0x802743F4 && v_pc <= 0x802743F4 { f_802743f4(n); }
                        else                         if v_pc >= 0x80274474 && v_pc <= 0x80274474 { f_80274474(n); }
                        else                         if v_pc >= 0x802744F4 && v_pc <= 0x802744F4 { f_802744f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80274574 && v_pc <= 0x80274574 { f_80274574(n); }
                        else                         if v_pc >= 0x802745D8 && v_pc <= 0x802745D8 { f_802745d8(n); }
                        else                         if v_pc >= 0x80274658 && v_pc <= 0x80274658 { f_80274658(n); }
                        else                         if v_pc >= 0x802746D8 && v_pc <= 0x802746D8 { f_802746d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80274AA4 {
                    if v_pc < 0x802748E8 {
                        if v_pc >= 0x80274758 && v_pc <= 0x802747CC { f_80274758(n); }
                        else                         if v_pc >= 0x802747D8 && v_pc <= 0x80274804 { f_802747d8(n); }
                        else                         if v_pc >= 0x80274868 && v_pc <= 0x80274868 { f_80274868(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802748E8 && v_pc <= 0x802748E8 { f_802748e8(n); }
                        else                         if v_pc >= 0x80274968 && v_pc <= 0x80274968 { f_80274968(n); }
                        else                         if v_pc >= 0x80274998 && v_pc <= 0x80274998 { f_80274998(n); }
                        else                         if v_pc >= 0x80274A18 && v_pc <= 0x80274A98 { f_80274a18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80274D34 {
                        if v_pc >= 0x80274AA4 && v_pc <= 0x80274B40 { f_80274aa4(n); }
                        else                         if v_pc >= 0x80274B4C && v_pc <= 0x80274BCC { f_80274b4c(n); }
                        else                         if v_pc >= 0x80274BF0 && v_pc <= 0x80274C6C { f_80274bf0(n); }
                        else                         if v_pc >= 0x80274CA0 && v_pc <= 0x80274D24 { f_80274ca0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80274D34 && v_pc <= 0x80274DD8 { f_80274d34(n); }
                        else                         if v_pc >= 0x80274DE8 && v_pc <= 0x80274E80 { f_80274de8(n); }
                        else                         if v_pc >= 0x80274E90 && v_pc <= 0x80274F10 { f_80274e90(n); }
                        else                         if v_pc >= 0x80274F34 && v_pc <= 0x80274FCC { f_80274f34(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802757E4 {
                if v_pc < 0x802753E8 {
                    if v_pc < 0x80275190 {
                        if v_pc >= 0x80274FDC && v_pc <= 0x80275034 { f_80274fdc(n); }
                        else                         if v_pc >= 0x80275078 && v_pc <= 0x80275100 { f_80275078(n); }
                        else                         if v_pc >= 0x80275110 && v_pc <= 0x80275110 { f_80275110(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80275190 && v_pc <= 0x80275190 { f_80275190(n); }
                        else                         if v_pc >= 0x80275210 && v_pc <= 0x80275298 { f_80275210(n); }
                        else                         if v_pc >= 0x802752A0 && v_pc <= 0x80275340 { f_802752a0(n); }
                        else                         if v_pc >= 0x80275348 && v_pc <= 0x802753E0 { f_80275348(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80275594 {
                        if v_pc >= 0x802753E8 && v_pc <= 0x80275460 { f_802753e8(n); }
                        else                         if v_pc >= 0x80275478 && v_pc <= 0x80275524 { f_80275478(n); }
                        else                         if v_pc >= 0x8027552C && v_pc <= 0x80275590 { f_8027552c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80275594 && v_pc <= 0x8027562C { f_80275594(n); }
                        else                         if v_pc >= 0x80275640 && v_pc <= 0x802756B0 { f_80275640(n); }
                        else                         if v_pc >= 0x802756B8 && v_pc <= 0x80275744 { f_802756b8(n); }
                        else                         if v_pc >= 0x8027574C && v_pc <= 0x802757B4 { f_8027574c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80275BC8 {
                    if v_pc < 0x802759A0 {
                        if v_pc >= 0x802757E4 && v_pc <= 0x80275864 { f_802757e4(n); }
                        else                         if v_pc >= 0x80275874 && v_pc <= 0x802758F0 { f_80275874(n); }
                        else                         if v_pc >= 0x80275900 && v_pc <= 0x8027598C { f_80275900(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802759A0 && v_pc <= 0x80275A08 { f_802759a0(n); }
                        else                         if v_pc >= 0x80275A10 && v_pc <= 0x80275A84 { f_80275a10(n); }
                        else                         if v_pc >= 0x80275A98 && v_pc <= 0x80275B24 { f_80275a98(n); }
                        else                         if v_pc >= 0x80275B34 && v_pc <= 0x80275BB8 { f_80275b34(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80275E1C {
                        if v_pc >= 0x80275BC8 && v_pc <= 0x80275C58 { f_80275bc8(n); }
                        else                         if v_pc >= 0x80275C64 && v_pc <= 0x80275CA4 { f_80275c64(n); }
                        else                         if v_pc >= 0x80275CE4 && v_pc <= 0x80275D7C { f_80275ce4(n); }
                        else                         if v_pc >= 0x80275D84 && v_pc <= 0x80275DB4 { f_80275d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80275E1C && v_pc <= 0x80275E9C { f_80275e1c(n); }
                        else                         if v_pc >= 0x80275EB4 && v_pc <= 0x80275F1C { f_80275eb4(n); }
                        else                         if v_pc >= 0x80275F34 && v_pc <= 0x80275F9C { f_80275f34(n); }
                        else                         if v_pc >= 0x80275FB4 && v_pc <= 0x80275FB4 { f_80275fb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80274014 || nxt > 0x80275FB4 { return; }
    }
}

pub fn f_80274014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274014 => {
                cyc += 4;
                n.r[12] = n.fpu_mfc1(4);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[12] = n.r[12] | n.r[1];
                if b_taken {
                    cur_pc = 0x8027403C;
                } else {
                    cur_pc = 0x80274024;
                }
            }
            0x80274024 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8027403C;
                } else {
                    cur_pc = 0x8027402C;
                }
            }
            0x8027402C => {
                cyc += 4;
                n.r[12] = n.fpu_mfc1(4);
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80274024; return; }
                    cur_pc = 0x80274024;
                } else {
                    cur_pc = 0x8027403C;
                }
            }
            0x8027403C => {
                cyc += 11;
                n.r[13] = n.r[12] & 0xFFFu64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[15] = n.r[10] | n.r[1];
                n.r[25] = n.r[8] | n.r[15];
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[9] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80274070;
                } else {
                    cur_pc = 0x80274068;
                }
            }
            0x80274068 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[14];
                if b_taken {
                    cur_pc = 0x80274074;
                } else {
                    cur_pc = 0x80274070;
                }
            }
            0x80274070 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80274074;
            }
            0x80274074 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80274088;
                } else {
                    cur_pc = 0x80274080;
                }
            }
            0x80274080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027408C; return;
                } else {
                    cur_pc = 0x80274088;
                }
            }
            0x80274088 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x8027408C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027408c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027408C => {
                cyc += 26;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.r[17] & 0xFFFu64;
                n.r[13] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[16] & 0xFFFu64;
                n.r[10] = n.r[9] | n.r[13];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB3000000u64;
                n.r[1] = 0x44800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.fpu_s(3, 16, 8, 10);
                n.fpu_s(13, 6, 16, 0);
                n.r[12] = n.fpu_mfc1(6);
                n.multu(n.r[12] as u32, n.r[9] as u32);
                n.r[13] = n.lo;
                n.r[10] = ((n.r[13] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[1] = 0x44800000u64;
                if b_taken {
                    cur_pc = 0x80274120;
                } else {
                    cur_pc = 0x802740F4;
                }
            }
            0x802740F4 => {
                cyc += 11;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(3, 4, 18, 10);
                n.fpu_s(13, 8, 4, 0);
                n.r[15] = n.fpu_mfc1(8);
                n.multu(n.r[15] as u32, n.r[9] as u32);
                n.r[18] = n.lo;
                n.r[25] = ((n.r[18] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274124; return;
                } else {
                    cur_pc = 0x80274120;
                }
            }
            0x80274120 => {
                cyc += 2;
                n.r[18] = 0u64;
                n.cycles = cyc; n.pc = 0x80274124; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274124 => {
                cyc += 7;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[24] = n.r[14] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80274158;
                } else {
                    cur_pc = 0x80274140;
                }
            }
            0x80274140 => {
                cyc += 6;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[17] = n.r[12];
                n.r[13] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    cur_pc = 0x8027415C;
                } else {
                    cur_pc = 0x80274158;
                }
            }
            0x80274158 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8027415C;
            }
            0x8027415C => {
                cyc += 13;
                n.r[1] = 0x44800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x120));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.fpu_s(3, 18, 16, 6);
                n.fpu_s(13, 10, 18, 0);
                n.r[8] = n.fpu_mfc1(10);
                n.multu(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.lo;
                n.r[25] = ((n.r[9] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[1] = 0x44800000u64;
                if b_taken {
                    cur_pc = 0x802741BC;
                } else {
                    cur_pc = 0x80274190;
                }
            }
            0x80274190 => {
                cyc += 11;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(3, 8, 4, 6);
                n.fpu_s(13, 16, 8, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[16] = n.lo;
                n.r[24] = ((n.r[16] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802741C0; return;
                } else {
                    cur_pc = 0x802741BC;
                }
            }
            0x802741BC => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x802741C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802741c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802741C0 => {
                cyc += 32;
                n.r[10] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r[10] & 0xFFFFu64;
                n.r[12] = ((n.r[17] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFFFu64;
                n.r[9] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[13] | n.r[9];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB2000000u64;
                n.r[1] = 0x44800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[15] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 18, 10);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_s(13, 6, 4, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.r[13] = n.r[8] & 0xFFFFu64;
                n.r[9] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[11] = n.fpu_mfc1(18);
                n.r[14] = n.r[11] & 0xFFFFu64;
                cur_pc = 0x8027423C;
            }
            0x8027423C => {
                cyc += 2;
                n.r[15] = n.r[9] | n.r[14];
                cur_pc = 0x80274240;
            }
            0x80274240 => {
                cyc += 2;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80274244; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274244(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274244 => {
                cyc += 10;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[10] as u32);
                n.r[25] = n.r[13] & 0x8u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80274274;
                } else {
                    cur_pc = 0x8027426C;
                }
            }
            0x8027426C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80274278;
                } else {
                    cur_pc = 0x80274274;
                }
            }
            0x80274274 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80274278;
            }
            0x80274278 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273078; return;
                } else {
                    cur_pc = 0x80274290;
                }
            }
            0x80274290 => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x30));
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802742d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802742D8 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                n.r[15] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3C98)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8027435C;
                } else {
                    cur_pc = 0x80274354;
                }
            }
            0x80274354 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                if b_taken {
                    cur_pc = 0x80274368;
                } else {
                    cur_pc = 0x8027435C;
                }
            }
            0x8027435C => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                cur_pc = 0x80274368;
            }
            0x80274368 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802745D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274374; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274374(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274374 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x42800000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.w16(n.r[25] as u32, n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[9] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(2, 8, 4, 6);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFF6u64;
                n.fpu_w(32, 16, 10);
                n.fpu_s(0, 18, 16, 8);
                n.fpu_s(1, 6, 18, 4);
                n.fpu_s(13, 10, 6, 0);
                n.r[8] = n.fpu_mfc1(10);
                n.w16((n.r[10] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0xA), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802743F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802743f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802743F4 => {
                cyc += 33;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_mtc1(6, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 16);
                n.r[9] = 0xFFFFFFFFFFFFFFF6u64;
                n.fpu_w(32, 10, 6);
                n.fpu_s(2, 4, 8, 18);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0x42800000u64;
                n.fpu_s(0, 16, 10, 4);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 18, 16, 8);
                n.fpu_s(13, 6, 18, 0);
                n.r[11] = n.fpu_mfc1(6);
                n.w16((n.r[12] as u32).wrapping_add(0x10), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_s(2, 16, 10, 4);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_w(32, 18, 8);
                n.fpu_s(0, 6, 18, 16);
                n.fpu_s(1, 4, 6, 10);
                n.fpu_s(13, 8, 4, 0);
                n.r[14] = n.fpu_mfc1(8);
                n.w16((n.r[25] as u32).wrapping_add(0x12), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x80274474; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274474(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274474 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x14), n.r[9] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x18), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1A), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                n.fpu_mtc1(4, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 18);
                n.r[9] = 0xFFFFFFFFFFFFFFF6u64;
                n.fpu_w(32, 8, 4);
                n.fpu_s(2, 10, 16, 6);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0x42000000u64;
                n.fpu_s(0, 18, 8, 10);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 6, 18, 16);
                n.fpu_s(13, 4, 6, 0);
                n.r[11] = n.fpu_mfc1(4);
                n.cycles = cyc; n.pc = 0x802744F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802744f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802744F4 => {
                cyc += 33;
                n.w16((n.r[12] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_s(2, 18, 8, 10);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0x42000000u64;
                n.fpu_w(32, 6, 16);
                n.fpu_s(0, 4, 6, 18);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 10, 4, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.w16((n.r[25] as u32).wrapping_add(0x22), n.r[14] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x24), n.r[9] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x28), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2A), n.r[25] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274574; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274574(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274574 => {
                cyc += 25;
                n.r[15] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[8] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_s(2, 4, 6, 18);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(0, 16, 10, 4);
                n.fpu_s(1, 18, 16, 6);
                n.fpu_s(13, 8, 18, 0);
                n.r[12] = n.fpu_mfc1(8);
                n.w16((n.r[13] as u32).wrapping_add(0x32), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x34), n.r[15] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x3A), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802747CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802745D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802745d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802745D8 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[1] = 0x3F800000u64;
                n.w16(n.r[12] as u32, n.r[11] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[13] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0xA), n.r[10] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.fpu_mtc1(18, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 10);
                n.r[10] = 0xFFFFFFFFFFFFFFF6u64;
                n.fpu_w(32, 8, 18);
                n.fpu_s(2, 6, 4, 16);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 10, 8, 6);
                n.fpu_s(1, 16, 10, 4);
                n.fpu_s(13, 18, 16, 0);
                n.cycles = cyc; n.pc = 0x80274658; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274658(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274658 => {
                cyc += 33;
                n.r[25] = n.fpu_mfc1(18);
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x12), n.r[24] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x14), n.r[10] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x1A), n.r[8] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_mtc1(16, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 8);
                n.r[11] = 0xFFFFFFFFFFFFFFF6u64;
                n.fpu_w(32, 18, 16);
                n.fpu_s(2, 4, 6, 10);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x42000000u64;
                n.cycles = cyc; n.pc = 0x802746D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802746d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802746D8 => {
                cyc += 33;
                n.fpu_s(0, 8, 18, 4);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 10, 8, 6);
                n.fpu_s(13, 16, 10, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.w16((n.r[25] as u32).wrapping_add(0x20), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_s(2, 8, 18, 4);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0x42000000u64;
                n.fpu_w(32, 10, 6);
                n.fpu_s(0, 16, 10, 8);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(1, 4, 16, 18);
                n.fpu_s(13, 6, 4, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w16((n.r[10] as u32).wrapping_add(0x22), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x24), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x28), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x80274758; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274758(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274758 => {
                cyc += 30;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x2A), n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x30), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_s(2, 16, 10, 8);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_s(0, 6, 4, 16);
                n.fpu_s(1, 8, 6, 10);
                n.fpu_s(13, 18, 8, 0);
                n.r[14] = n.fpu_mfc1(18);
                n.w16((n.r[25] as u32).wrapping_add(0x32), n.r[14] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x34), n.r[9] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x3A), n.r[11] as u16);
                cur_pc = 0x802747CC;
            }
            0x802747CC => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.cycles = cyc; n.pc = 0x802747D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802747d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802747D8 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0x40u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF80274804u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x80274804 => {
                cyc += 25;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[13] = 0x1E14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.r[8] = 0x140Au64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274868(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274868 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1301u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.cycles = cyc; n.pc = 0x802748E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802748e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802748E8 => {
                cyc += 33;
                n.r[25] = n.r[25] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xF0A0000u64;
                n.r[14] = n.r[14] | 0x4000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0xC02u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = 0x2000u64;
                n.cycles = cyc; n.pc = 0x80274968; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274968(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274968 => {
                cyc += 12;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[24] as u32);
                n.r[9] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274998(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274998 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = 0x204u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBB000000u64;
                n.r[13] = n.r[13] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274A18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274a18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274A18 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.r[9] = n.r[9] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xF0A0000u64;
                n.r[24] = n.r[24] | 0x4000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x80274A98;
            }
            0x80274A98 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274aa4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274AA4 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1301u64;
                n.r[13] = 0x80000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80274B08 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[29] as u32, n.r[14] as u32);
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80274B40 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x28u64;
                n.cycles = cyc; n.pc = 0x80274B4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274b4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274B4C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.hi;
                n.r[1] = if n.r[25] < 0x1Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80274BCC;
                } else {
                    cur_pc = 0x80274B80;
                }
            }
            0x80274B80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80274B88u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            0x80274B88 => {
                cyc += 13;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[8] = 0xFFu64;
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80274BBCu64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x80274BBC => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80274BC8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            0x80274BC8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                cur_pc = 0x80274BCC;
            }
            0x80274BCC => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274BF0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274CDC; return;
                } else {
                    cur_pc = 0x80274C14;
                }
            }
            0x80274C14 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x40550000u64;
                n.r[1] = n.r[1] | 0x8001u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = n.r[24] & n.r[1];
                n.r[1] = 0x40000u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[25] & n.r[1];
                if b_taken {
                    cur_pc = 0x80274C6C;
                } else {
                    cur_pc = 0x80274C3C;
                }
            }
            0x80274C3C => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80274C6C;
                } else {
                    cur_pc = 0x80274C44;
                }
            }
            0x80274C44 => {
                cyc += 3;
                n.r[10] = 0u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[25] & 0x1801u64;
                if b_taken {
                    cur_pc = 0x80274C58;
                } else {
                    cur_pc = 0x80274C50;
                }
            }
            0x80274C50 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274CD4; return;
                } else {
                    cur_pc = 0x80274C58;
                }
            }
            0x80274C58 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274CD4; return;
                } else {
                    cur_pc = 0x80274C6C;
                }
            }
            0x80274C6C => {
                cyc += 13;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), n.r[13] as u8);
                n.r[1] = 0x510000u64;
                n.r[1] = n.r[1] | 0x8001u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = n.r[14] & n.r[1];
                n.r[1] = 0x40000u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274CA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274CA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274CA0 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80274CC0;
                } else {
                    cur_pc = 0x80274CA8;
                }
            }
            0x80274CA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80274CB0u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80274CB0 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3890), n.r[2] as u16);
                n.r[31] = 0xFFFFFFFF80274CC0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80274CC0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3880), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80274CDC;
                } else {
                    cur_pc = 0x80274CD4;
                }
            }
            0x80274CD4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), 0u64 as u8);
                cur_pc = 0x80274CDC;
            }
            0x80274CDC => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3888)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3884)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80274CFC;
                } else {
                    cur_pc = 0x80274CF4;
                }
            }
            0x80274CF4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274F00; return;
                } else {
                    cur_pc = 0x80274CFC;
                }
            }
            0x80274CFC => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3880)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274D34; return;
                } else {
                    cur_pc = 0x80274D24;
                }
            }
            0x80274D24 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                n.cycles = cyc; n.pc = 0x80274D34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274d34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274D34 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x388C));
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x437F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274DE8; return;
                } else {
                    cur_pc = 0x80274D50;
                }
            }
            0x80274D50 => {
                cyc += 12;
                n.r[14] = n.fpu_cfc1(31);
                n.r[15] = 0x1u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(36, 10, 6, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[1] = n.r[15] & 0x4u64;
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x80274DC8;
                } else {
                    cur_pc = 0x80274D80;
                }
            }
            0x80274D80 => {
                cyc += 12;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[15] = 0x1u64;
                n.fpu_s(1, 10, 6, 10);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_s(36, 10, 10, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[1] = n.r[15] & 0x4u64;
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80274DC0;
                } else {
                    cur_pc = 0x80274DB0;
                }
            }
            0x80274DB0 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(10);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r[15] | n.r[1];
                if b_taken {
                    cur_pc = 0x80274DD8;
                } else {
                    cur_pc = 0x80274DC0;
                }
            }
            0x80274DC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80274DD8;
                } else {
                    cur_pc = 0x80274DC8;
                }
            }
            0x80274DC8 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(10);
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80274DC0; return; }
                    cur_pc = 0x80274DC0;
                } else {
                    cur_pc = 0x80274DD8;
                }
            }
            0x80274DD8 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274EB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274DE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274de8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274DE8 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3880)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                let b_taken = (n.r[24] as i64) >= 0;
                n.fpu_w(32, 16, 8);
                if b_taken {
                    cur_pc = 0x80274E18;
                } else {
                    cur_pc = 0x80274E08;
                }
            }
            0x80274E08 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 4);
                cur_pc = 0x80274E18;
            }
            0x80274E18 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x388C));
                n.r[11] = 0x1u64;
                n.fpu_s(2, 6, 16, 18);
                n.r[10] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 10, 6, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274E98; return;
                } else {
                    cur_pc = 0x80274E50;
                }
            }
            0x80274E50 => {
                cyc += 12;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[11] = 0x1u64;
                n.fpu_s(1, 10, 6, 10);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 10, 10, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274E90; return;
                } else {
                    cur_pc = 0x80274E80;
                }
            }
            0x80274E80 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(10);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274EA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274E90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274e90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274E90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80274EA8;
                } else {
                    cur_pc = 0x80274E98;
                }
            }
            0x80274E98 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(10);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80274E90; return; }
                    cur_pc = 0x80274E90;
                } else {
                    cur_pc = 0x80274EA8;
                }
            }
            0x80274EA8 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), n.r[11] as u8);
                cur_pc = 0x80274EB4;
            }
            0x80274EB4 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x387C)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275100; return;
                } else {
                    cur_pc = 0x80274EC8;
                }
            }
            0x80274EC8 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3888)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x3884)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3884), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3888), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275100; return;
                } else {
                    cur_pc = 0x80274F00;
                }
            }
            0x80274F00 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x387C)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275100; return;
                } else {
                    cur_pc = 0x80274F10;
                }
            }
            0x80274F10 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3880)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.fpu_mtc1(8, 0u32);
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 16, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274F44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274F34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274f34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274F34 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                cur_pc = 0x80274F44;
            }
            0x80274F44 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56D0));
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 10, 16, 6);
                n.fpu_s(1, 18, 4, 10);
                n.fpu_s(60, 0, 18, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275004; return;
                } else {
                    cur_pc = 0x80274F6C;
                }
            }
            0x80274F6C => {
                cyc += 12;
                n.r[11] = n.fpu_cfc1(31);
                n.r[25] = 0x1u64;
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(36, 6, 16, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274FE4; return;
                } else {
                    cur_pc = 0x80274F9C;
                }
            }
            0x80274F9C => {
                cyc += 12;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[25] = 0x1u64;
                n.fpu_s(1, 6, 16, 6);
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_s(36, 6, 6, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274FDC; return;
                } else {
                    cur_pc = 0x80274FCC;
                }
            }
            0x80274FCC => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[25] = n.r[25] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274FF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274FDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80274fdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80274FDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80274FF4;
                } else {
                    cur_pc = 0x80274FE4;
                }
            }
            0x80274FE4 => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(6);
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80274FDC; return; }
                    cur_pc = 0x80274FDC;
                } else {
                    cur_pc = 0x80274FF4;
                }
            }
            0x80274FF4 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802750DC; return;
                } else {
                    cur_pc = 0x80275004;
                }
            }
            0x80275004 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x3880)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 10, 4);
                if b_taken {
                    cur_pc = 0x80275034;
                } else {
                    cur_pc = 0x80275024;
                }
            }
            0x80275024 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 8);
                cur_pc = 0x80275034;
            }
            0x80275034 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x56D0));
                n.r[1] = 0x437F0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(2, 16, 10, 18);
                n.r[8] = 0x1u64;
                n.fpu_s(1, 4, 6, 16);
                n.r[15] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[8] as u32);
                n.fpu_s(36, 8, 4, 0);
                n.r[8] = n.fpu_cfc1(31);
                n.r[1] = n.r[8] & 0x4u64;
                n.r[8] = n.r[8] & 0x78u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802750C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275078; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275078(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275078 => {
                cyc += 12;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[8] = 0x1u64;
                n.fpu_s(1, 8, 4, 8);
                n.fpu_ctc1(31, n.r[8] as u32);
                n.fpu_s(36, 8, 8, 0);
                n.r[8] = n.fpu_cfc1(31);
                n.r[1] = n.r[8] & 0x4u64;
                n.r[8] = n.r[8] & 0x78u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802750B8;
                } else {
                    cur_pc = 0x802750A8;
                }
            }
            0x802750A8 => {
                cyc += 4;
                n.r[8] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[8] | n.r[1];
                if b_taken {
                    cur_pc = 0x802750D0;
                } else {
                    cur_pc = 0x802750B8;
                }
            }
            0x802750B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802750D0;
                } else {
                    cur_pc = 0x802750C0;
                }
            }
            0x802750C0 => {
                cyc += 4;
                n.r[8] = n.fpu_mfc1(8);
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802750B8; return; }
                    cur_pc = 0x802750B8;
                } else {
                    cur_pc = 0x802750D0;
                }
            }
            0x802750D0 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x387C), n.r[8] as u8);
                cur_pc = 0x802750DC;
            }
            0x802750DC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x387C)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80275100;
                } else {
                    cur_pc = 0x802750EC;
                }
            }
            0x802750EC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF802750F8u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x3890)) as u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802750F8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3890), 0u64 as u16);
                cur_pc = 0x80275100;
            }
            0x80275100 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x387C)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027525C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275110; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275110(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275110 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.r[24] = 0x500000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x4340u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[5] = 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80275190; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275190(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275190 => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x387C)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r[11] & 0xFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFCFF0000u64;
                n.r[11] = n.r[11] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFD0000u64;
                n.r[12] = n.r[12] | 0xF6FBu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF64F0000u64;
                n.r[8] = n.r[8] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80275210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275210 => {
                cyc += 19;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFA8B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027525Cu64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x8027525C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80275270 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3888)) as i32 as i64 as u64;
                cur_pc = 0x80275278;
            }
            0x80275278 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3884)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802752A0; return;
                } else {
                    cur_pc = 0x80275298;
                }
            }
            0x80275298 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802752C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802752A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802752a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802752A0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC530)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC51C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4F0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802752C0u64;
                n.r[7] = 0x64u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802752C0 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3888)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3884)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275380; return;
                } else {
                    cur_pc = 0x802752D8;
                }
            }
            0x802752D8 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275380; return;
                } else {
                    cur_pc = 0x802752E0;
                }
            }
            0x802752E0 => {
                cyc += 24;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.w32((n.r[1] as u32).wrapping_sub(0x3888), n.r[8] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x3884), n.r[9] as u32);
                n.r[1] = 0x40110000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 10, 4, 8);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x388C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3880), n.r[10] as u32);
                n.r[1] = 0x40000000u64;
                n.r[12] = n.r[8] & n.r[1];
                n.r[1] = 0x8000000u64;
                n.r[1] = n.r[1] | 0x4C2u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[9] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275380; return;
                } else {
                    cur_pc = 0x80275340;
                }
            }
            0x80275340 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275380; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275348; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275348 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x40000000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[1] = 0x40000u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x80275380;
                } else {
                    cur_pc = 0x8027536C;
                }
            }
            0x8027536C => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80275380;
                } else {
                    cur_pc = 0x80275374;
                }
            }
            0x80275374 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF80275380u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x80275380 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80275390 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802753B0u64;
                n.r[6] = 0x3E800000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x802753B0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802753C0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3888)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x802753CC;
            }
            0x802753CC => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3884)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802753E0;
                } else {
                    cur_pc = 0x802753D8;
                }
            }
            0x802753D8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802753E8; return;
                } else {
                    cur_pc = 0x802753E0;
                }
            }
            0x802753E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802753EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802753E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802753e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802753E8 => {
                cyc += 2;
                n.r[4] = 0u64;
                cur_pc = 0x802753EC;
            }
            0x802753EC => {
                cyc += 3;
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802753F8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x3890)) as u64;
                cur_pc = 0x80275400;
            }
            0x80275400 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80275414;
                } else {
                    cur_pc = 0x8027540C;
                }
            }
            0x8027540C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80275418;
                } else {
                    cur_pc = 0x80275414;
                }
            }
            0x80275414 => {
                cyc += 2;
                n.r[4] = 0u64;
                cur_pc = 0x80275418;
            }
            0x80275418 => {
                cyc += 3;
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80275430 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80275438;
            }
            0x80275438 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3860), 0u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80275438; return; }
                    cur_pc = 0x80275438;
                } else {
                    cur_pc = 0x80275460;
                }
            }
            0x80275460 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x386C), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3834), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275478(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275478 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[16] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x72), n.r[14] as u16);
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[25] = 0x7FFFu64;
                n.r[8] = 0xFFFFFFFFFFFF8000u64;
                n.r[9] = 0x7FFFu64;
                n.r[10] = 0xFFFFFFFFFFFF8000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x5C), n.r[10] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x60), n.r[8] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[25] as u16);
                n.r[31] = 0xFFFFFFFF802754C8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802BCE40; return;
            }
            0x802754C8 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1468)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3870)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[2] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x3834), 0u64 as u8);
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275554; return;
                } else {
                    cur_pc = 0x802754EC;
                }
            }
            0x802754EC => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275554; return;
                } else {
                    cur_pc = 0x802754F8;
                }
            }
            0x802754F8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275554; return;
                } else {
                    cur_pc = 0x8027550C;
                }
            }
            0x8027550C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275554; return;
                } else {
                    cur_pc = 0x8027551C;
                }
            }
            0x8027551C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80275524u64;
                n.r[4] = 0x4Bu64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x80275524 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275548; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027552C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027552c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027552C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80275534u64;
                n.r[4] = 0x803Du64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80275534 => {
                cyc += 5;
                n.r[4] = 0x3u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x2u64;
                n.r[31] = 0xFFFFFFFF80275548u64;
                n.r[7] = 0x82u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x80275548 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1468), n.r[24] as u8);
                cur_pc = 0x80275554;
            }
            0x80275554 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3870)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275800; return;
                } else {
                    cur_pc = 0x80275564;
                }
            }
            0x80275564 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027556Cu64;
                n.cycles = cyc; n.pc = 0x802768A8; return;
            }
            0x8027556C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x80275580;
                } else {
                    cur_pc = 0x80275574;
                }
            }
            0x80275574 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x83)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275800; return;
                } else {
                    cur_pc = 0x80275580;
                }
            }
            0x80275580 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275800; return;
                } else {
                    cur_pc = 0x80275590;
                }
            }
            0x80275590 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x76), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80275594; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275594(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275594 => {
                cyc += 27;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3870)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[11] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_w(32, 4, 4);
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x6A)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.fpu_w(32, 8, 8);
                n.r[6] = n.fpu_mfc1(6);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.r[7] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80275600u64;
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x80275600 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3870)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3870), n.r[25] as u32);
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027562C;
                } else {
                    cur_pc = 0x80275628;
                }
            }
            0x80275628 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[8] as u16);
                cur_pc = 0x8027562C;
            }
            0x8027562C => {
                cyc += 5;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275644; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275640; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275640 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u16);
                cur_pc = 0x80275644;
            }
            0x80275644 => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x68)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027565C;
                } else {
                    cur_pc = 0x80275658;
                }
            }
            0x80275658 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x5E), n.r[10] as u16);
                cur_pc = 0x8027565C;
            }
            0x8027565C => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x68)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80275674;
                } else {
                    cur_pc = 0x80275670;
                }
            }
            0x80275670 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u16);
                cur_pc = 0x80275674;
            }
            0x80275674 => {
                cyc += 7;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x76), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275594; return;
                } else {
                    cur_pc = 0x80275690;
                }
            }
            0x80275690 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3834), 0u64 as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x74), 0u64 as u16);
                cur_pc = 0x8027569C;
            }
            0x8027569C => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802756C8; return;
                } else {
                    cur_pc = 0x802756A8;
                }
            }
            0x802756A8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802756F8; return;
                } else {
                    cur_pc = 0x802756B0;
                }
            }
            0x802756B0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275728; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802756B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802756b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802756B8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275758; return;
                } else {
                    cur_pc = 0x802756C0;
                }
            }
            0x802756C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275784; return;
                } else {
                    cur_pc = 0x802756C8;
                }
            }
            0x802756C8 => {
                cyc += 6;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[10] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802756E8;
                } else {
                    cur_pc = 0x802756E0;
                }
            }
            0x802756E0 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x802756E8;
            }
            0x802756E8 => {
                cyc += 4;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[15] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275784; return;
                } else {
                    cur_pc = 0x802756F8;
                }
            }
            0x802756F8 => {
                cyc += 6;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[8] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80275718;
                } else {
                    cur_pc = 0x80275710;
                }
            }
            0x80275710 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80275718;
            }
            0x80275718 => {
                cyc += 4;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[12] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275784; return;
                } else {
                    cur_pc = 0x80275728;
                }
            }
            0x80275728 => {
                cyc += 7;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[10] as u16);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[24] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027574C; return;
                } else {
                    cur_pc = 0x80275744;
                }
            }
            0x80275744 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027574C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027574c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027574C => {
                cyc += 3;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x80275784;
                } else {
                    cur_pc = 0x80275758;
                }
            }
            0x80275758 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[8] as u16);
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[10] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8027577C;
                } else {
                    cur_pc = 0x80275774;
                }
            }
            0x80275774 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8027577C;
            }
            0x8027577C => {
                cyc += 3;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u16);
                cur_pc = 0x80275784;
            }
            0x80275784 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (310i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[14] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802757E4; return;
                } else {
                    cur_pc = 0x80275794;
                }
            }
            0x80275794 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802757E4; return;
                } else {
                    cur_pc = 0x8027579C;
                }
            }
            0x8027579C => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (230i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[24] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802757E4; return;
                } else {
                    cur_pc = 0x802757AC;
                }
            }
            0x802757AC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802757E4; return;
                } else {
                    cur_pc = 0x802757B4;
                }
            }
            0x802757B4 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x386C), n.r[15] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x7808)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3868), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7809), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x52BC), 0u32);
                n.cycles = cyc; n.pc = 0x802757E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802757e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802757E4 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027569C; return;
                } else {
                    cur_pc = 0x80275800;
                }
            }
            0x80275800 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275D7C; return;
                } else {
                    cur_pc = 0x80275810;
                }
            }
            0x80275810 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF8027581Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3868)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD10C; return;
            }
            0x8027581C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3838)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (1501i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80275840;
                } else {
                    cur_pc = 0x80275830;
                }
            }
            0x80275830 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80275850;
                } else {
                    cur_pc = 0x80275840;
                }
            }
            0x80275840 => {
                cyc += 4;
                n.r[15] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x5A), n.r[15] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802758F0; return;
                } else {
                    cur_pc = 0x80275850;
                }
            }
            0x80275850 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3838)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (500i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275874; return;
                } else {
                    cur_pc = 0x80275864;
                }
            }
            0x80275864 => {
                cyc += 4;
                n.r[8] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[8] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5A), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802758F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275874 => {
                cyc += 19;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3838)) as i32 as i64 as u64;
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[13] = ((n.r[25] as u32).wrapping_add(0xFFFFFE0C)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x3AC0));
                n.fpu_w(32, 18, 16);
                n.fpu_s(3, 6, 18, 4);
                n.fpu_s(2, 10, 6, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[12] = n.fpu_mfc1(16);
                n.r[11] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x802758D8;
                } else {
                    cur_pc = 0x802758C0;
                }
            }
            0x802758C0 => {
                cyc += 6;
                n.r[24] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[9] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[9] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5A), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802758F0;
                } else {
                    cur_pc = 0x802758D8;
                }
            }
            0x802758D8 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x58)) as i16 as i64 as u64;
                n.r[13] = 0x1FEu64;
                n.r[8] = 0xFFu64;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x5A), n.r[8] as u8);
                cur_pc = 0x802758F0;
            }
            0x802758F0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x76), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80275900; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275900(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275900 => {
                cyc += 23;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_w(32, 18, 18);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x6A)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(18);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.fpu_w(32, 6, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                cur_pc = 0x80275958;
            }
            0x80275958 => {
                cyc += 4;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80275968u64;
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x80275968 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027598C;
                } else {
                    cur_pc = 0x80275988;
                }
            }
            0x80275988 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[10] as u16);
                cur_pc = 0x8027598C;
            }
            0x8027598C => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802759A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802759A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802759a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802759A0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u16);
                cur_pc = 0x802759A4;
            }
            0x802759A4 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x68)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802759BC;
                } else {
                    cur_pc = 0x802759B8;
                }
            }
            0x802759B8 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x5E), n.r[14] as u16);
                cur_pc = 0x802759BC;
            }
            0x802759BC => {
                cyc += 5;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x68)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802759D4;
                } else {
                    cur_pc = 0x802759D0;
                }
            }
            0x802759D0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u16);
                cur_pc = 0x802759D4;
            }
            0x802759D4 => {
                cyc += 7;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x76), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275900; return;
                } else {
                    cur_pc = 0x802759F0;
                }
            }
            0x802759F0 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x74), 0u64 as u16);
                cur_pc = 0x802759F4;
            }
            0x802759F4 => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275A20; return;
                } else {
                    cur_pc = 0x80275A00;
                }
            }
            0x80275A00 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275A5C; return;
                } else {
                    cur_pc = 0x80275A08;
                }
            }
            0x80275A08 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275A98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275A10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275a10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275A10 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275AD4; return;
                } else {
                    cur_pc = 0x80275A18;
                }
            }
            0x80275A18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B0C; return;
                } else {
                    cur_pc = 0x80275A20;
                }
            }
            0x80275A20 => {
                cyc += 8;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[14] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80275A48;
                } else {
                    cur_pc = 0x80275A40;
                }
            }
            0x80275A40 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80275A48;
            }
            0x80275A48 => {
                cyc += 5;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B0C; return;
                } else {
                    cur_pc = 0x80275A5C;
                }
            }
            0x80275A5C => {
                cyc += 8;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[15] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80275A84;
                } else {
                    cur_pc = 0x80275A7C;
                }
            }
            0x80275A7C => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80275A84;
            }
            0x80275A84 => {
                cyc += 5;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275A98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275a98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275A98 => {
                cyc += 10;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[11] as u16);
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[14] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80275AC8;
                } else {
                    cur_pc = 0x80275AC0;
                }
            }
            0x80275AC0 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80275AC8;
            }
            0x80275AC8 => {
                cyc += 3;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x80275B0C;
                } else {
                    cur_pc = 0x80275AD4;
                }
            }
            0x80275AD4 => {
                cyc += 10;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as i16 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[13] as u16);
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[10] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80275B04;
                } else {
                    cur_pc = 0x80275AFC;
                }
            }
            0x80275AFC => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80275B04;
            }
            0x80275B04 => {
                cyc += 3;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u16);
                cur_pc = 0x80275B0C;
            }
            0x80275B0C => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (310i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[15] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B50; return;
                } else {
                    cur_pc = 0x80275B1C;
                }
            }
            0x80275B1C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B50; return;
                } else {
                    cur_pc = 0x80275B24;
                }
            }
            0x80275B24 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (230i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[12] as i64) < (11i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275B50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275B34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275b34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275B34 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80275B50;
                } else {
                    cur_pc = 0x80275B3C;
                }
            }
            0x80275B3C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3834)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3834), n.r[9] as u8);
                cur_pc = 0x80275B50;
            }
            0x80275B50 => {
                cyc += 18;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x5A)) as u64;
                n.r[25] = 0x8u64;
                n.r[24] = 0x8u64;
                n.r[14] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80275B98u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x80275B98 => {
                cyc += 8;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x72), n.r[2] as u16);
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802759F4; return;
                } else {
                    cur_pc = 0x80275BB8;
                }
            }
            0x80275BB8 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x52B8)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275C0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80275BC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275bc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275BC8 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x52C0), n.r[24] as u32);
                n.r[1] = 0xAu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80275C40;
                } else {
                    cur_pc = 0x80275BE8;
                }
            }
            0x80275BE8 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x52BC)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x52B8), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x52BC), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80275C40;
                } else {
                    cur_pc = 0x80275C0C;
                }
            }
            0x80275C0C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x52C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x52C0), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80275C40;
                } else {
                    cur_pc = 0x80275C24;
                }
            }
            0x80275C24 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x52BC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x52B8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x52BC), n.r[9] as u32);
                cur_pc = 0x80275C40;
            }
            0x80275C40 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x52BC)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x80275C58;
                } else {
                    cur_pc = 0x80275C54;
                }
            }
            0x80275C54 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x386C), 0u32);
                cur_pc = 0x80275C58;
            }
            0x80275C58 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80275C64u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275c64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275C64 => {
                cyc += 17;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0x4F00000u64;
                n.r[10] = n.r[10] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1F00)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x72), 0u64 as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x74), 0u64 as u16);
                cur_pc = 0x80275CA4;
            }
            0x80275CA4 => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0xFFu64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[12] = n.r[15] & 0xFFu64;
                n.r[14] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80275CE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275ce4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275CE4 => {
                cyc += 17;
                n.r[8] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = n.r[13] & 0xFFu64;
                n.r[9] = n.r[14] | n.r[8];
                n.r[24] = n.r[9] | n.r[25];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80275D24;
            }
            0x80275D24 => {
                cyc += 17;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0xFFu64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = n.r[24] & 0xFFu64;
                n.r[25] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[8] = n.r[14] & 0xFFu64;
                n.r[12] = n.r[25] | n.r[15];
                n.r[10] = n.r[12] | n.r[8];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x74)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x80275D64;
            }
            0x80275D64 => {
                cyc += 6;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u16);
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x72), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275CA4; return;
                } else {
                    cur_pc = 0x80275D7C;
                }
            }
            0x80275D7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80275D84u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027656C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275D84 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80275DA4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[5] = n.r[5] & 0xFFu64;
                let b_taken = n.r[5] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80275E1C; return;
                } else {
                    cur_pc = 0x80275DB4;
                }
            }
            0x80275DB4 => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80275E1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275e1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275E1C => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80275E34;
            }
            0x80275E34 => {
                cyc += 27;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.r[8] = 0x204u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                cur_pc = 0x80275E9C;
            }
            0x80275E9C => {
                cyc += 7;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = 0x500000u64;
                n.r[14] = n.r[14] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80275EB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275eb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275EB4 => {
                cyc += 27;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC120000u64;
                n.r[8] = n.r[8] | 0x1824u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFF330000u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                cur_pc = 0x80275F1C;
            }
            0x80275F1C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80275F34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275f34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275F34 => {
                cyc += 27;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFA940)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = 0x7080000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                cur_pc = 0x80275F9C;
            }
            0x80275F9C => {
                cyc += 7;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0x71F0000u64;
                n.cycles = cyc; n.pc = 0x80275FB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80275fb4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80275FB4 => {
                cyc += 27;
                n.r[10] = n.r[10] | 0xF200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5680000u64;
                n.r[9] = n.r[9] | 0x800u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8027601C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

