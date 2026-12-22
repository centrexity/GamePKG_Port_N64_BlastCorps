// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801FD05C {
            if v_pc < 0x801FC874 {
                if v_pc < 0x801FC448 {
                    if v_pc < 0x801FC1E0 {
                        if v_pc >= 0x801FC014 && v_pc <= 0x801FC088 { f_801fc014(n); }
                        else                         if v_pc >= 0x801FC0A4 && v_pc <= 0x801FC12C { f_801fc0a4(n); }
                        else                         if v_pc >= 0x801FC144 && v_pc <= 0x801FC1B0 { f_801fc144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FC1E0 && v_pc <= 0x801FC260 { f_801fc1e0(n); }
                        else                         if v_pc >= 0x801FC270 && v_pc <= 0x801FC304 { f_801fc270(n); }
                        else                         if v_pc >= 0x801FC314 && v_pc <= 0x801FC36C { f_801fc314(n); }
                        else                         if v_pc >= 0x801FC3C0 && v_pc <= 0x801FC438 { f_801fc3c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FC624 {
                        if v_pc >= 0x801FC448 && v_pc <= 0x801FC4C8 { f_801fc448(n); }
                        else                         if v_pc >= 0x801FC4E4 && v_pc <= 0x801FC554 { f_801fc4e4(n); }
                        else                         if v_pc >= 0x801FC578 && v_pc <= 0x801FC61C { f_801fc578(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FC624 && v_pc <= 0x801FC62C { f_801fc624(n); }
                        else                         if v_pc >= 0x801FC6AC && v_pc <= 0x801FC72C { f_801fc6ac(n); }
                        else                         if v_pc >= 0x801FC73C && v_pc <= 0x801FC7C8 { f_801fc73c(n); }
                        else                         if v_pc >= 0x801FC7D4 && v_pc <= 0x801FC7FC { f_801fc7d4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FCC88 {
                    if v_pc < 0x801FCA24 {
                        if v_pc >= 0x801FC874 && v_pc <= 0x801FC8C4 { f_801fc874(n); }
                        else                         if v_pc >= 0x801FC8E4 && v_pc <= 0x801FC95C { f_801fc8e4(n); }
                        else                         if v_pc >= 0x801FC980 && v_pc <= 0x801FCA10 { f_801fc980(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FCA24 && v_pc <= 0x801FCA88 { f_801fca24(n); }
                        else                         if v_pc >= 0x801FCAD0 && v_pc <= 0x801FCB54 { f_801fcad0(n); }
                        else                         if v_pc >= 0x801FCB7C && v_pc <= 0x801FCB7C { f_801fcb7c(n); }
                        else                         if v_pc >= 0x801FCBFC && v_pc <= 0x801FCC7C { f_801fcbfc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FCE08 {
                        if v_pc >= 0x801FCC88 && v_pc <= 0x801FCC88 { f_801fcc88(n); }
                        else                         if v_pc >= 0x801FCD08 && v_pc <= 0x801FCD08 { f_801fcd08(n); }
                        else                         if v_pc >= 0x801FCD88 && v_pc <= 0x801FCD88 { f_801fcd88(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FCE08 && v_pc <= 0x801FCE08 { f_801fce08(n); }
                        else                         if v_pc >= 0x801FCE74 && v_pc <= 0x801FCEF4 { f_801fce74(n); }
                        else                         if v_pc >= 0x801FCF28 && v_pc <= 0x801FCF38 { f_801fcf28(n); }
                        else                         if v_pc >= 0x801FCFB4 && v_pc <= 0x801FD010 { f_801fcfb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801FD86C {
                if v_pc < 0x801FD444 {
                    if v_pc < 0x801FD220 {
                        if v_pc >= 0x801FD05C && v_pc <= 0x801FD0B8 { f_801fd05c(n); }
                        else                         if v_pc >= 0x801FD0FC && v_pc <= 0x801FD0FC { f_801fd0fc(n); }
                        else                         if v_pc >= 0x801FD17C && v_pc <= 0x801FD1F4 { f_801fd17c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FD220 && v_pc <= 0x801FD29C { f_801fd220(n); }
                        else                         if v_pc >= 0x801FD2C8 && v_pc <= 0x801FD340 { f_801fd2c8(n); }
                        else                         if v_pc >= 0x801FD344 && v_pc <= 0x801FD3C0 { f_801fd344(n); }
                        else                         if v_pc >= 0x801FD3C4 && v_pc <= 0x801FD440 { f_801fd3c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FD604 {
                        if v_pc >= 0x801FD444 && v_pc <= 0x801FD4C4 { f_801fd444(n); }
                        else                         if v_pc >= 0x801FD4D8 && v_pc <= 0x801FD550 { f_801fd4d8(n); }
                        else                         if v_pc >= 0x801FD574 && v_pc <= 0x801FD5E0 { f_801fd574(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FD604 && v_pc <= 0x801FD690 { f_801fd604(n); }
                        else                         if v_pc >= 0x801FD6B8 && v_pc <= 0x801FD740 { f_801fd6b8(n); }
                        else                         if v_pc >= 0x801FD748 && v_pc <= 0x801FD7C0 { f_801fd748(n); }
                        else                         if v_pc >= 0x801FD7C8 && v_pc <= 0x801FD80C { f_801fd7c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FDC10 {
                    if v_pc < 0x801FDA00 {
                        if v_pc >= 0x801FD86C && v_pc <= 0x801FD890 { f_801fd86c(n); }
                        else                         if v_pc >= 0x801FD908 && v_pc <= 0x801FD990 { f_801fd908(n); }
                        else                         if v_pc >= 0x801FD99C && v_pc <= 0x801FD9F0 { f_801fd99c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FDA00 && v_pc <= 0x801FDA60 { f_801fda00(n); }
                        else                         if v_pc >= 0x801FDA6C && v_pc <= 0x801FDAD8 { f_801fda6c(n); }
                        else                         if v_pc >= 0x801FDAF4 && v_pc <= 0x801FDB8C { f_801fdaf4(n); }
                        else                         if v_pc >= 0x801FDB98 && v_pc <= 0x801FDC04 { f_801fdb98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FDDFC {
                        if v_pc >= 0x801FDC10 && v_pc <= 0x801FDC8C { f_801fdc10(n); }
                        else                         if v_pc >= 0x801FDCA4 && v_pc <= 0x801FDCEC { f_801fdca4(n); }
                        else                         if v_pc >= 0x801FDCFC && v_pc <= 0x801FDCFC { f_801fdcfc(n); }
                        else                         if v_pc >= 0x801FDD7C && v_pc <= 0x801FDD7C { f_801fdd7c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FDDFC && v_pc <= 0x801FDE84 { f_801fddfc(n); }
                        else                         if v_pc >= 0x801FDE98 && v_pc <= 0x801FDEF8 { f_801fde98(n); }
                        else                         if v_pc >= 0x801FDF04 && v_pc <= 0x801FDF78 { f_801fdf04(n); }
                        else                         if v_pc >= 0x801FDF84 && v_pc <= 0x801FDFF8 { f_801fdf84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801FC014 || nxt > 0x801FDFF8 { return; }
    }
}

pub fn f_801fc014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC014 => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[9] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FC03C;
                } else {
                    cur_pc = 0x801FC024;
                }
            }
            0x801FC024 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FC03C;
                } else {
                    cur_pc = 0x801FC02C;
                }
            }
            0x801FC02C => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(6);
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FC024; return; }
                    cur_pc = 0x801FC024;
                } else {
                    cur_pc = 0x801FC03C;
                }
            }
            0x801FC03C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[13] as u32).wrapping_add(0xE), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC24C; return;
                } else {
                    cur_pc = 0x801FC04C;
                }
            }
            0x801FC04C => {
                cyc += 13;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_mtc1(11, 0u32);
                n.fpu_d(1, 4, 16, 8);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC088;
                } else {
                    cur_pc = 0x801FC080;
                }
            }
            0x801FC080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 30, 4, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC0A4; return;
                } else {
                    cur_pc = 0x801FC088;
                }
            }
            0x801FC088 => {
                cyc += 8;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_d(1, 30, 18, 16);
                n.fpu_d(7, 30, 30, 0);
                n.cycles = cyc; n.pc = 0x801FC0A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC0A4 => {
                cyc += 13;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_mtc1(19, 0u32);
                n.fpu_d(1, 6, 10, 4);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC0E0;
                } else {
                    cur_pc = 0x801FC0D8;
                }
            }
            0x801FC0D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 28, 6, 0);
                if b_taken {
                    cur_pc = 0x801FC0FC;
                } else {
                    cur_pc = 0x801FC0E0;
                }
            }
            0x801FC0E0 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_d(1, 28, 8, 10);
                n.fpu_d(7, 28, 28, 0);
                cur_pc = 0x801FC0FC;
            }
            0x801FC0FC => {
                cyc += 8;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x163)) as u64;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_d(1, 18, 4, 30);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 16, 6);
                if b_taken {
                    cur_pc = 0x801FC12C;
                } else {
                    cur_pc = 0x801FC11C;
                }
            }
            0x801FC11C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 8);
                cur_pc = 0x801FC12C;
            }
            0x801FC12C => {
                cyc += 6;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x157)) as u64;
                n.fpu_s(33, 10, 16, 0);
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_d(2, 4, 18, 10);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC154; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC144 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 16);
                cur_pc = 0x801FC154;
            }
            0x801FC154 => {
                cyc += 19;
                n.fpu_s(33, 18, 8, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(2, 10, 28, 18);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(0, 6, 10, 4);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_d(2, 8, 6, 16);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_d(1, 6, 18, 4);
                n.fpu_w(33, 18, 10);
                n.fpu_d(2, 16, 8, 6);
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[1] = 0x41F00000u64;
                if b_taken {
                    cur_pc = 0x801FC1B0;
                } else {
                    cur_pc = 0x801FC1A0;
                }
            }
            0x801FC1A0 => {
                cyc += 5;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(0, 18, 18, 4);
                cur_pc = 0x801FC1B0;
            }
            0x801FC1B0 => {
                cyc += 12;
                n.fpu_d(0, 8, 16, 18);
                n.r[11] = 0x1u64;
                n.r[15] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_d(36, 6, 8, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC22C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC1E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc1e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC1E0 => {
                cyc += 13;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[11] = 0x1u64;
                n.fpu_d(1, 6, 8, 6);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_d(36, 6, 6, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801FC224;
                } else {
                    cur_pc = 0x801FC214;
                }
            }
            0x801FC214 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FC23C;
                } else {
                    cur_pc = 0x801FC224;
                }
            }
            0x801FC224 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FC23C;
                } else {
                    cur_pc = 0x801FC22C;
                }
            }
            0x801FC22C => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(6);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FC224; return; }
                    cur_pc = 0x801FC224;
                } else {
                    cur_pc = 0x801FC23C;
                }
            }
            0x801FC23C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.w8((n.r[10] as u32).wrapping_add(0xE), n.r[11] as u8);
                cur_pc = 0x801FC24C;
            }
            0x801FC24C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x54DF)) as u64;
                n.fpu_mtc1(10, n.r[25] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 4, 10);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC270; return;
                } else {
                    cur_pc = 0x801FC260;
                }
            }
            0x801FC260 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 16);
                n.cycles = cyc; n.pc = 0x801FC270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC270 => {
                cyc += 19;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x14B)) as u64;
                n.r[9] = 0x2u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xBC));
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.fpu_s(2, 8, 4, 18);
                n.r[14] = 0x1u64;
                n.fpu_w(32, 10, 6);
                n.fpu_s(3, 16, 8, 10);
                n.r[8] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_s(36, 4, 16, 0);
                n.r[14] = n.fpu_cfc1(31);
                n.r[1] = n.r[14] & 0x4u64;
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x801FC304;
                } else {
                    cur_pc = 0x801FC2BC;
                }
            }
            0x801FC2BC => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = 0x1u64;
                n.fpu_s(1, 4, 16, 4);
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_s(36, 4, 4, 0);
                n.r[14] = n.fpu_cfc1(31);
                n.r[1] = n.r[14] & 0x4u64;
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x801FC2FC;
                } else {
                    cur_pc = 0x801FC2EC;
                }
            }
            0x801FC2EC => {
                cyc += 4;
                n.r[14] = n.fpu_mfc1(4);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = n.r[14] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC314; return;
                } else {
                    cur_pc = 0x801FC2FC;
                }
            }
            0x801FC2FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC314; return;
                } else {
                    cur_pc = 0x801FC304;
                }
            }
            0x801FC304 => {
                cyc += 4;
                n.r[14] = n.fpu_mfc1(4);
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FC2FC; return; }
                    cur_pc = 0x801FC2FC;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC314; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc314(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC314 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[8] as u32);
                n.w8((n.r[12] as u32).wrapping_add(0xF), n.r[14] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC554; return;
                } else {
                    cur_pc = 0x801FC32C;
                }
            }
            0x801FC32C => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x116)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC554; return;
                } else {
                    cur_pc = 0x801FC338;
                }
            }
            0x801FC338 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xBA)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC554; return;
                } else {
                    cur_pc = 0x801FC344;
                }
            }
            0x801FC344 => {
                cyc += 7;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(60, 0, 6, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC554; return;
                } else {
                    cur_pc = 0x801FC360;
                }
            }
            0x801FC360 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC3C0; return;
                } else {
                    cur_pc = 0x801FC36C;
                }
            }
            0x801FC36C => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[24] as u32);
                n.r[12] = n.r[14] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0xFFFFu64;
                n.r[11] = n.r[15] | n.r[1];
                n.r[9] = n.r[11] | n.r[25];
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xBB), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x801FC3C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc3c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC3C0 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[13] as u32);
                n.r[10] = 0xFFFFFFFFB5000000u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x56E8));
                cur_pc = 0x801FC3EC;
            }
            0x801FC3EC => {
                cyc += 19;
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_s(3, 4, 10, 16);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(3, 16, 6, 10);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(0, 10, 6, 4);
                n.fpu_d(3, 16, 18, 10);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC448; return;
                } else {
                    cur_pc = 0x801FC438;
                }
            }
            0x801FC438 => {
                cyc += 4;
                n.fpu_mtc1(21, n.r[1] as u32);
                n.fpu_mtc1(20, 0u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC488; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC448; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc448(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC448 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_s(3, 18, 6, 4);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_s(3, 6, 8, 16);
                n.fpu_s(33, 10, 18, 0);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_d(0, 8, 18, 4);
                n.fpu_d(3, 20, 10, 8);
                cur_pc = 0x801FC488;
            }
            0x801FC488 => {
                cyc += 17;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[11] = 0x1u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.fpu_d(1, 6, 16, 20);
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.fpu_d(36, 18, 6, 0);
                n.r[8] = n.r[24] & 0xFFu64;
                n.r[12] = n.r[9] & 0xFFu64;
                n.r[15] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                cur_pc = 0x801FC4C8;
            }
            0x801FC4C8 => {
                cyc += 7;
                n.r[11] = n.fpu_cfc1(31);
                n.r[14] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = n.r[14] | n.r[15];
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC530; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC4E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc4e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC4E4 => {
                cyc += 13;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[11] = 0x1u64;
                n.fpu_d(1, 18, 6, 18);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_d(36, 18, 18, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801FC528;
                } else {
                    cur_pc = 0x801FC518;
                }
            }
            0x801FC518 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FC540;
                } else {
                    cur_pc = 0x801FC528;
                }
            }
            0x801FC528 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FC540;
                } else {
                    cur_pc = 0x801FC530;
                }
            }
            0x801FC530 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(18);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FC528; return; }
                    cur_pc = 0x801FC528;
                } else {
                    cur_pc = 0x801FC540;
                }
            }
            0x801FC540 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = n.r[11] & 0xFFu64;
                n.fpu_ctc1(31, n.r[10] as u32);
                n.r[24] = n.r[25] | n.r[13];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x801FC554;
            }
            0x801FC554 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB068; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC578; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC578 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x56F7)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56F7), n.r[25] as u8);
                cur_pc = 0x801FC590;
            }
            0x801FC590 => {
                cyc += 10;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x58));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FC5B8 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_sub(0x56DA)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFA840)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[7] as u32);
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x28));
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FCAE0; return;
                } else {
                    cur_pc = 0x801FC610;
                }
            }
            0x801FC610 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC62C; return;
                } else {
                    cur_pc = 0x801FC61C;
                }
            }
            0x801FC61C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC9BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC624; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc624(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC624 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FCAE0; return;
                } else {
                    cur_pc = 0x801FC62C;
                }
            }
            0x801FC62C => {
                cyc += 33;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[12] as u32);
                n.fpu_lwc1(18, (n.r[13] as u32).wrapping_add(0x24));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x573C));
                n.fpu_lwc1(8, (n.r[13] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x5734));
                n.fpu_lwc1(16, (n.r[13] as u32).wrapping_add(0x2C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x572C));
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x24));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x5738));
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x5730));
                n.fpu_lwc1(10, (n.r[12] as u32).wrapping_add(0x2C));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(1, 8, 4, 18);
                n.cycles = cyc; n.pc = 0x801FC6AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc6ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC6AC => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x5728));
                n.fpu_s(1, 4, 4, 18);
                n.fpu_s(2, 18, 8, 4);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(1, 4, 6, 8);
                n.fpu_s(1, 6, 6, 8);
                n.fpu_s(2, 8, 4, 6);
                n.fpu_s(1, 6, 10, 16);
                n.fpu_s(0, 4, 18, 8);
                n.fpu_s(1, 18, 10, 16);
                n.fpu_s(2, 8, 6, 18);
                n.r[31] = 0xFFFFFFFF801FC6E4u64;
                n.fpu_s(0, 12, 4, 8);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x801FC6E4 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_sub(0x5724));
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x5724));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.r[1] = 0x402E0000u64;
                n.fpu_d(3, 18, 16, 6);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC72C;
                } else {
                    cur_pc = 0x801FC724;
                }
            }
            0x801FC724 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 18, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC73C; return;
                } else {
                    cur_pc = 0x801FC72C;
                }
            }
            0x801FC72C => {
                cyc += 5;
                n.r[1] = 0x402E0000u64;
                n.fpu_mtc1(21, n.r[1] as u32);
                n.fpu_mtc1(20, 0u32);
                n.cycles = cyc; n.pc = 0x801FC73C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc73c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC73C => {
                cyc += 8;
                n.r[1] = 0x40080000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(60, 0, 20, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40080000u64;
                if b_taken {
                    cur_pc = 0x801FC774;
                } else {
                    cur_pc = 0x801FC75C;
                }
            }
            0x801FC75C => {
                cyc += 6;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(13, 16, 10, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x5740));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC7D4; return;
                } else {
                    cur_pc = 0x801FC774;
                }
            }
            0x801FC774 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x5724));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 4, 6, 0);
                n.r[1] = 0x402E0000u64;
                n.fpu_d(3, 8, 4, 18);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC7B8;
                } else {
                    cur_pc = 0x801FC7B0;
                }
            }
            0x801FC7B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 8, 0);
                if b_taken {
                    cur_pc = 0x801FC7C8;
                } else {
                    cur_pc = 0x801FC7B8;
                }
            }
            0x801FC7B8 => {
                cyc += 5;
                n.r[1] = 0x402E0000u64;
                n.fpu_mtc1(23, n.r[1] as u32);
                n.fpu_mtc1(22, 0u32);
                cur_pc = 0x801FC7C8;
            }
            0x801FC7C8 => {
                cyc += 4;
                n.fpu_d(13, 16, 22, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x5740));
                n.cycles = cyc; n.pc = 0x801FC7D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc7d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC7D4 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                let b_taken = n.r[25] == n.r[8];
                if b_taken {
                    cur_pc = 0x801FC7F4;
                } else {
                    cur_pc = 0x801FC7E4;
                }
            }
            0x801FC7E4 => {
                cyc += 4;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DA), n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x801FC7FC;
                } else {
                    cur_pc = 0x801FC7F4;
                }
            }
            0x801FC7F4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DA), 0u64 as u16);
                cur_pc = 0x801FC7FC;
            }
            0x801FC7FC => {
                cyc += 31;
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x5718));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x573C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x5738));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x5734));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 10, 4, 18);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x5730));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x572C));
                n.fpu_s(2, 6, 8, 16);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x5728));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 16, 18, 8);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x430));
                n.fpu_s(0, 4, 10, 6);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(0, 10, 4, 16);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x438));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(33, 6, 10, 0);
                n.fpu_d(3, 8, 6, 18);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(3, 16, 8, 4);
                n.fpu_d(32, 10, 16, 0);
                n.cycles = cyc; n.pc = 0x801FC874; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC874 => {
                cyc += 3;
                n.fpu_s(62, 0, 6, 10);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x5720));
                cur_pc = 0x801FC87C;
            }
            0x801FC87C => {
                cyc += 2;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC88C;
                } else {
                    cur_pc = 0x801FC884;
                }
            }
            0x801FC884 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FC890;
                } else {
                    cur_pc = 0x801FC88C;
                }
            }
            0x801FC88C => {
                cyc += 2;
                n.r[16] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x801FC890;
            }
            0x801FC890 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x5720));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FC8B8;
                } else {
                    cur_pc = 0x801FC8B0;
                }
            }
            0x801FC8B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 24, 18, 0);
                if b_taken {
                    cur_pc = 0x801FC8C4;
                } else {
                    cur_pc = 0x801FC8B8;
                }
            }
            0x801FC8B8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(24, (n.r[1] as u32).wrapping_sub(0x5720));
                n.fpu_s(7, 24, 24, 0);
                cur_pc = 0x801FC8C4;
            }
            0x801FC8C4 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x440));
                n.fpu_s(33, 4, 24, 0);
                n.fpu_d(2, 10, 4, 16);
                n.fpu_d(13, 6, 10, 0);
                n.r[4] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF801FC8E4u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc8e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC8E4 => {
                cyc += 25;
                n.multu(n.r[2] as u32, n.r[16] as u32);
                n.r[1] = 0x40300000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x448));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.lo;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.fpu_w(33, 18, 8);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x450));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(3, 16, 18, 4);
                n.fpu_d(3, 6, 16, 10);
                n.fpu_d(1, 18, 8, 6);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x571C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x458));
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(62, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FC95C;
                } else {
                    cur_pc = 0x801FC948;
                }
            }
            0x801FC948 => {
                cyc += 6;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x460));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(1, 6, 16, 8);
                n.fpu_d(32, 18, 6, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x571C));
                cur_pc = 0x801FC95C;
            }
            0x801FC95C => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x571C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x468));
                n.fpu_s(33, 10, 4, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC994; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC980; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fc980(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FC980 => {
                cyc += 6;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x470));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(0, 6, 10, 8);
                n.fpu_d(32, 18, 6, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x571C));
                cur_pc = 0x801FC994;
            }
            0x801FC994 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x571C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x478));
                n.fpu_s(33, 16, 4, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(2, 8, 16, 10);
                n.fpu_d(32, 6, 8, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x571C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FCAE0; return;
                } else {
                    cur_pc = 0x801FC9BC;
                }
            }
            0x801FC9BC => {
                cyc += 21;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x5740)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x480));
                n.fpu_mtc1(4, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x5718));
                n.fpu_w(33, 16, 4);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(3, 10, 18, 16);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(0, 4, 6, 10);
                n.fpu_d(32, 18, 4, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x5718));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FCA24; return;
                } else {
                    cur_pc = 0x801FCA10;
                }
            }
            0x801FCA10 => {
                cyc += 6;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DA), 0u64 as u16);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x5718));
                n.cycles = cyc; n.pc = 0x801FCA24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fca24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCA24 => {
                cyc += 13;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x5718));
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(9, 0u32);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(1, 16, 10, 18);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3FE00000u64;
                if b_taken {
                    cur_pc = 0x801FCA68;
                } else {
                    cur_pc = 0x801FCA58;
                }
            }
            0x801FCA58 => {
                cyc += 4;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_d(1, 20, 6, 18);
                if b_taken {
                    cur_pc = 0x801FCA88;
                } else {
                    cur_pc = 0x801FCA68;
                }
            }
            0x801FCA68 => {
                cyc += 9;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x5718));
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(1, 20, 4, 16);
                n.fpu_d(7, 20, 20, 0);
                cur_pc = 0x801FCA88;
            }
            0x801FCA88 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x488));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(2, 6, 20, 8);
                n.fpu_d(13, 18, 6, 0);
                n.r[12] = n.fpu_mfc1(18);
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x5718));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(62, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FCAE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FCAD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcad0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCAD0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56F8), n.r[15] as u8);
                cur_pc = 0x801FCAE0;
            }
            0x801FCAE0 => {
                cyc += 13;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x5718));
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(33, 18, 6, 0);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x571C));
                n.fpu_d(1, 10, 8, 18);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(2, 6, 10, 16);
                n.r[31] = 0xFFFFFFFF801FCB14u64;
                n.fpu_d(32, 12, 6, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FCB14 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x571C));
                n.r[31] = 0xFFFFFFFF801FCB24u64;
                n.fpu_s(6, 24, 0, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FCB24 => {
                cyc += 8;
                n.fpu_s(3, 8, 24, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x5718));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x571C));
                n.fpu_s(2, 12, 18, 4);
                n.r[31] = 0xFFFFFFFF801FCB44u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xAC));
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FCB44 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x571C));
                n.r[31] = 0xFFFFFFFF801FCB54u64;
                n.fpu_s(6, 24, 0, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FCB54 => {
                cyc += 10;
                n.fpu_s(3, 10, 24, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x5718));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x490));
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(2, 18, 6, 8);
                n.fpu_d(32, 12, 18, 0);
                n.r[31] = 0xFFFFFFFF801FCB7Cu64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xA8));
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcb7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCB7C => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x5740)) as i32 as i64 as u64;
                n.r[1] = 0x40500000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_w(32, 10, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[25] = 0x20u64;
                n.fpu_s(2, 16, 0, 10);
                n.r[8] = 0x20u64;
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(3, 18, 6, 8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_d(0, 10, 18, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA8));
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x5714));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x573C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x5738));
                n.fpu_s(2, 18, 6, 8);
                n.cycles = cyc; n.pc = 0x801FCBFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcbfc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCBFC => {
                cyc += 32;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 8, 4, 10);
                n.fpu_s(0, 10, 18, 8);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x54B4));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x5734));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.fpu_mfc1(18);
                n.fpu_s(2, 10, 6, 8);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x5730));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 8, 4, 8);
                n.fpu_s(0, 10, 10, 8);
                n.fpu_s(2, 8, 10, 16);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x54B0));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x572C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[6] = n.fpu_mfc1(8);
                n.fpu_s(2, 6, 6, 10);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x5728));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 4, 4, 10);
                n.fpu_s(0, 10, 6, 4);
                n.fpu_s(2, 6, 10, 16);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x54AC));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x54AC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FCC7Cu64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x801FCF38; return;
            }
            0x801FCC7C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FCC88u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcc88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCC88 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD180000u64;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[15] = n.lo;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5180000u64;
                n.divu(n.r[15] as u32, n.r[1] as u32);
                n.r[24] = n.hi;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5A70)) as i32 as i64 as u64;
                n.r[12] = 0x7080000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.cycles = cyc; n.pc = 0x801FCD08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcd08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCD08 => {
                cyc += 33;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = 0x73F0000u64;
                n.r[15] = n.r[15] | 0xF080u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5180000u64;
                n.r[12] = n.r[12] | 0x1000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF2000000u64;
                n.cycles = cyc; n.pc = 0x801FCD88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcd88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCD88 => {
                cyc += 33;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = 0x70000u64;
                n.r[10] = n.r[10] | 0xC07Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = 0x4300000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[12] = 0xA14u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801FCE08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fce08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCE08 => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0x140000u64;
                n.r[14] = n.r[14] | 0x1E00u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x28));
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fce74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCE74 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x10));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(0, 8, 4, 6);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x498));
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_lwc1(10, (n.r[25] as u32).wrapping_add(0x14));
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 10, 16);
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801FCEF4u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            0x801FCEF4 => {
                cyc += 13;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x58));
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF801FCF28u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801FCF38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcf28(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCF28 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FCF38 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[6] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xE4));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xE8));
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[7] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_s(2, 8, 4, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_s(7, 16, 6, 0);
                n.fpu_mtc1(10, 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_s(2, 8, 4, 4);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(2, 4, 6, 6);
                n.fpu_s(0, 4, 8, 4);
                n.fpu_s(7, 4, 4, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_s(2, 4, 18, 6);
                n.fpu_s(2, 18, 16, 16);
                n.fpu_s(2, 6, 10, 10);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_s(0, 4, 18, 6);
                n.r[31] = 0xFFFFFFFF801FCFB4u64;
                n.fpu_s(0, 12, 4, 8);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fcfb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FCFB4 => {
                cyc += 21;
                n.r[1] = 0x40490000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 0, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(3, 18, 16, 10);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xF8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 16, 8, 0);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x4A0));
                n.fpu_d(2, 4, 18, 6);
                n.fpu_d(3, 10, 4, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x84));
                n.fpu_d(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FD010;
                } else {
                    cur_pc = 0x801FD008;
                }
            }
            0x801FD008 => {
                cyc += 3;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4A8));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x84));
                cur_pc = 0x801FD010;
            }
            0x801FD010 => {
                cyc += 19;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x84));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_s(3, 18, 16, 10);
                n.fpu_s(3, 8, 6, 10);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_s(2, 6, 18, 18);
                n.fpu_s(3, 16, 4, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_s(2, 4, 8, 8);
                n.fpu_s(0, 10, 6, 4);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_s(2, 18, 16, 16);
                n.r[31] = 0xFFFFFFFF801FD05Cu64;
                n.fpu_s(0, 12, 10, 18);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd05c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD05C => {
                cyc += 21;
                n.r[1] = 0x40490000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 0, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(3, 4, 8, 6);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xF8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(33, 8, 18, 0);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x4B0));
                n.fpu_d(2, 10, 4, 16);
                n.fpu_d(3, 6, 10, 8);
                n.fpu_d(32, 4, 6, 0);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_d(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FD0B8;
                } else {
                    cur_pc = 0x801FD0B0;
                }
            }
            0x801FD0B0 => {
                cyc += 3;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4B8));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x80));
                cur_pc = 0x801FD0B8;
            }
            0x801FD0B8 => {
                cyc += 17;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_s(3, 4, 8, 6);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[5] = 0x42340000u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_s(3, 18, 16, 6);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(3, 8, 10, 6);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[31] = 0xFFFFFFFF801FD0FCu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x88));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd0fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD0FC => {
                cyc += 33;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xE8));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xE4));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_s(0, 4, 6, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_s(0, 10, 16, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(0, 4, 6, 8);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_s(0, 10, 16, 18);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = n.fpu_mfc1(10);
                n.fpu_s(0, 16, 4, 16);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.cycles = cyc; n.pc = 0x801FD17C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd17c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD17C => {
                cyc += 30;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x88));
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.fpu_s(0, 18, 16, 18);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_s(1, 18, 6, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_s(1, 18, 4, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_s(1, 18, 16, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(1, 18, 6, 8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_s(1, 8, 4, 6);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(1, 4, 16, 18);
                n.r[5] = n.fpu_mfc1(6);
                n.r[6] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF801FD1F4u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x801FD1F4 => {
                cyc += 11;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FD220u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD220 => {
                cyc += 11;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FD24Cu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x801FD24C => {
                cyc += 11;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FD278u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x801FD278 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x801FD294;
                } else {
                    cur_pc = 0x801FD28C;
                }
            }
            0x801FD28C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x801FD29C;
                } else {
                    cur_pc = 0x801FD294;
                }
            }
            0x801FD294 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x801FD29C;
            }
            0x801FD29C => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[16] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[8] as u16);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xF3)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x18), n.r[12] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD2D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FD2C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd2c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD2C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x801FD2D8;
                } else {
                    cur_pc = 0x801FD2D0;
                }
            }
            0x801FD2D0 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x801FD2D8;
            }
            0x801FD2D8 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[16] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1A), n.r[15] as u16);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xF3)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x28), n.r[9] as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x801FD310;
                } else {
                    cur_pc = 0x801FD304;
                }
            }
            0x801FD304 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x801FD314;
                } else {
                    cur_pc = 0x801FD310;
                }
            }
            0x801FD310 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FD314;
            }
            0x801FD314 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2A), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801FD340;
                } else {
                    cur_pc = 0x801FD334;
                }
            }
            0x801FD334 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0xF7)) as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD344; return;
                } else {
                    cur_pc = 0x801FD340;
                }
            }
            0x801FD340 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x801FD344; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD344 => {
                cyc += 32;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[16] as u32) << 6) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x3A), n.r[24] as u16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x7C));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[9] = n.fpu_mfc1(18);
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[12] = n.fpu_mfc1(6);
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[15] = n.fpu_mfc1(10);
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x78));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[8] = n.fpu_mfc1(18);
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[11] = n.fpu_mfc1(6);
                cur_pc = 0x801FD3C0;
            }
            0x801FD3C0 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x801FD3C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD3C4 => {
                cyc += 32;
                n.w16((n.r[12] as u32).wrapping_add(0x12), n.r[11] as u16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x58));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[14] = n.fpu_mfc1(10);
                n.w16((n.r[15] as u32).wrapping_add(0x14), n.r[14] as u16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x74));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[25] = n.fpu_mfc1(18);
                n.w16((n.r[8] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[10] = n.fpu_mfc1(6);
                n.w16((n.r[11] as u32).wrapping_add(0x22), n.r[10] as u16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[13] = n.fpu_mfc1(10);
                n.w16((n.r[14] as u32).wrapping_add(0x24), n.r[13] as u16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x70));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[24] = n.fpu_mfc1(18);
                n.w16((n.r[25] as u32).wrapping_add(0x30), n.r[24] as u16);
                cur_pc = 0x801FD440;
            }
            0x801FD440 => {
                cyc += 2;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x60));
                n.cycles = cyc; n.pc = 0x801FD444; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD444 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[9] = n.fpu_mfc1(6);
                n.w16((n.r[10] as u32).wrapping_add(0x32), n.r[9] as u16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x50));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[12] = n.fpu_mfc1(10);
                n.w16((n.r[13] as u32).wrapping_add(0x34), n.r[12] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FD484 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_lwc1(4, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x4C0));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(62, 0, 8, 6);
                let b_taken = n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD4D8; return;
                } else {
                    cur_pc = 0x801FD4C4;
                }
            }
            0x801FD4C4 => {
                cyc += 5;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x4C8));
                n.fpu_d(60, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD550; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FD4D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd4d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD4D8 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x4D0));
                n.fpu_lwc1(16, n.r[15] as u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(62, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FD510;
                } else {
                    cur_pc = 0x801FD4FC;
                }
            }
            0x801FD4FC => {
                cyc += 5;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x4D8));
                n.fpu_d(1, 6, 8, 18);
                n.fpu_d(32, 10, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x801FD530;
                } else {
                    cur_pc = 0x801FD510;
                }
            }
            0x801FD510 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x4E0));
                n.fpu_lwc1(4, n.r[24] as u32);
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(1, 18, 16, 8);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_swc1(6, n.r[24] as u32);
                cur_pc = 0x801FD530;
            }
            0x801FD530 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x4E8));
                n.fpu_lwc1(10, n.r[25] as u32);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(0, 8, 4, 16);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_swc1(18, n.r[25] as u32);
                cur_pc = 0x801FD550;
            }
            0x801FD550 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x4F0));
                n.fpu_lwc1(6, n.r[8] as u32);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(62, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD588; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FD574; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd574(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD574 => {
                cyc += 5;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x4F8));
                n.fpu_d(1, 8, 10, 16);
                n.fpu_d(32, 18, 8, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801FD5BC;
                } else {
                    cur_pc = 0x801FD588;
                }
            }
            0x801FD588 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x500));
                n.fpu_lwc1(6, n.r[9] as u32);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_d(60, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FD5BC;
                } else {
                    cur_pc = 0x801FD5AC;
                }
            }
            0x801FD5AC => {
                cyc += 5;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x508));
                n.fpu_d(0, 8, 4, 16);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_swc1(18, n.r[9] as u32);
                cur_pc = 0x801FD5BC;
            }
            0x801FD5BC => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x510));
                n.fpu_lwc1(6, n.r[10] as u32);
                n.fpu_s(7, 10, 6, 0);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 8, 4, 16);
                n.r[31] = 0xFFFFFFFF801FD5E0u64;
                n.fpu_d(32, 12, 8, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            0x801FD5E0 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x518));
                n.fpu_lwc1(18, n.r[11] as u32);
                n.fpu_s(6, 20, 0, 0);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(2, 4, 6, 10);
                n.r[31] = 0xFFFFFFFF801FD604u64;
                n.fpu_d(32, 12, 4, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd604(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD604 => {
                cyc += 13;
                n.fpu_s(2, 16, 0, 20);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 18, 16, 8);
                n.fpu_swc1(18, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x520));
                n.fpu_lwc1(6, n.r[13] as u32);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(2, 16, 10, 4);
                n.r[31] = 0xFFFFFFFF801FD638u64;
                n.fpu_d(32, 12, 16, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FD638 => {
                cyc += 13;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 18, 0, 8);
                n.fpu_swc1(18, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x528));
                n.fpu_lwc1(6, n.r[15] as u32);
                n.fpu_s(7, 10, 6, 0);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 8, 4, 16);
                n.r[31] = 0xFFFFFFFF801FD66Cu64;
                n.fpu_d(32, 12, 8, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FD66C => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x530));
                n.fpu_lwc1(18, n.r[24] as u32);
                n.fpu_s(6, 20, 0, 0);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(2, 4, 6, 10);
                n.r[31] = 0xFFFFFFFF801FD690u64;
                n.fpu_d(32, 12, 4, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            0x801FD690 => {
                cyc += 10;
                n.fpu_s(2, 16, 0, 20);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 16, 8);
                n.fpu_swc1(18, n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD6B8 => {
                cyc += 2;
                n.fpu_s(1, 4, 14, 12);
                cur_pc = 0x801FD6BC;
            }
            0x801FD6BC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_s(7, 10, 8, 0);
                n.fpu_s(62, 0, 10, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FD6FC;
                } else {
                    cur_pc = 0x801FD6E4;
                }
            }
            0x801FD6E4 => {
                cyc += 4;
                n.fpu_s(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FD6FC;
                } else {
                    cur_pc = 0x801FD6F4;
                }
            }
            0x801FD6F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 6, 0);
                if b_taken {
                    cur_pc = 0x801FD740;
                } else {
                    cur_pc = 0x801FD6FC;
                }
            }
            0x801FD6FC => {
                cyc += 6;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(62, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFFC0000000u64;
                if b_taken {
                    cur_pc = 0x801FD728;
                } else {
                    cur_pc = 0x801FD714;
                }
            }
            0x801FD714 => {
                cyc += 5;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 10, 4, 18);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 0, 10, 16);
                if b_taken {
                    cur_pc = 0x801FD740;
                } else {
                    cur_pc = 0x801FD728;
                }
            }
            0x801FD728 => {
                cyc += 7;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_s(2, 4, 8, 6);
                n.fpu_s(0, 0, 4, 18);
                cur_pc = 0x801FD740;
            }
            0x801FD740 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd748(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD748 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[9] = n.r[14] ^ 0x1u64;
                cur_pc = 0x801FD760;
            }
            0x801FD760 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x15C0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[10] = n.lo;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x15C0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                cur_pc = 0x801FD7A4;
            }
            0x801FD7A4 => {
                cyc += 8;
                n.r[13] = 0x40000000u64;
                n.r[15] = 0x40000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                cur_pc = 0x801FD7C0;
            }
            0x801FD7C0 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FD7C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd7c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD7C8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x801FD804;
                } else {
                    cur_pc = 0x801FD7E4;
                }
            }
            0x801FD7E4 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56CC));
                n.r[1] = 0x42200000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(2, 20, 4, 6);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801FD80C;
                } else {
                    cur_pc = 0x801FD804;
                }
            }
            0x801FD804 => {
                cyc += 3;
                n.fpu_mtc1(20, 0u32);
                cur_pc = 0x801FD80C;
            }
            0x801FD80C => {
                cyc += 24;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.r[1] = 0x3u64;
                n.fpu_w(32, 10, 8);
                n.fpu_s(1, 16, 10, 20);
                n.fpu_s(13, 18, 16, 0);
                n.r[16] = n.fpu_mfc1(18);
                n.r[8] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[16] = n.r[8];
                n.r[14] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[14];
                n.w16(n.r[10] as u32, n.r[16] as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[16] as u32);
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD888; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FD86C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd86c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD86C => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56C8));
                n.r[1] = 0x42200000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(2, 20, 4, 6);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801FD890;
                } else {
                    cur_pc = 0x801FD888;
                }
            }
            0x801FD888 => {
                cyc += 3;
                n.fpu_mtc1(20, 0u32);
                cur_pc = 0x801FD890;
            }
            0x801FD890 => {
                cyc += 31;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[8] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(0, 16, 20, 10);
                n.fpu_s(13, 18, 16, 0);
                n.r[16] = n.fpu_mfc1(18);
                n.r[9] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[16] = n.r[9];
                n.r[12] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[12];
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[16] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[16] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x59F0)) as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x801FD908; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd908(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD908 => {
                cyc += 3;
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_w(33, 6, 4);
                cur_pc = 0x801FD910;
            }
            0x801FD910 => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 10, 8);
                if b_taken {
                    cur_pc = 0x801FD928;
                } else {
                    cur_pc = 0x801FD918;
                }
            }
            0x801FD918 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                cur_pc = 0x801FD928;
            }
            0x801FD928 => {
                cyc += 22;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x538));
                n.fpu_s(2, 4, 10, 18);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(3, 10, 8, 16);
                n.fpu_d(1, 18, 6, 10);
                n.fpu_d(13, 4, 18, 0);
                n.r[16] = n.fpu_mfc1(4);
                n.r[15] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[16] = n.r[15];
                n.r[25] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[25];
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[16] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[16] as u32);
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FD988;
                } else {
                    cur_pc = 0x801FD980;
                }
            }
            0x801FD980 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[8];
                if b_taken {
                    cur_pc = 0x801FD990;
                } else {
                    cur_pc = 0x801FD988;
                }
            }
            0x801FD988 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801FD990;
            }
            0x801FD990 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (4001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD9A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FD99C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fd99c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FD99C => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                cur_pc = 0x801FD9A4;
            }
            0x801FD9A4 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FD9B8;
                } else {
                    cur_pc = 0x801FD9B0;
                }
            }
            0x801FD9B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[9];
                if b_taken {
                    cur_pc = 0x801FD9C0;
                } else {
                    cur_pc = 0x801FD9B8;
                }
            }
            0x801FD9B8 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801FD9C0;
            }
            0x801FD9C0 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (4001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801FD9D4;
                } else {
                    cur_pc = 0x801FD9CC;
                }
            }
            0x801FD9CC => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                cur_pc = 0x801FD9D4;
            }
            0x801FD9D4 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FD9E8;
                } else {
                    cur_pc = 0x801FD9E0;
                }
            }
            0x801FD9E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[10];
                if b_taken {
                    cur_pc = 0x801FD9F0;
                } else {
                    cur_pc = 0x801FD9E8;
                }
            }
            0x801FD9E8 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801FD9F0;
            }
            0x801FD9F0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDA20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FDA00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fda00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDA00 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FDA14;
                } else {
                    cur_pc = 0x801FDA0C;
                }
            }
            0x801FDA0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x801FDA20;
                } else {
                    cur_pc = 0x801FDA14;
                }
            }
            0x801FDA14 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                cur_pc = 0x801FDA20;
            }
            0x801FDA20 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FDA34;
                } else {
                    cur_pc = 0x801FDA2C;
                }
            }
            0x801FDA2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    cur_pc = 0x801FDA3C;
                } else {
                    cur_pc = 0x801FDA34;
                }
            }
            0x801FDA34 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801FDA3C;
            }
            0x801FDA3C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDA6C; return;
                } else {
                    cur_pc = 0x801FDA4C;
                }
            }
            0x801FDA4C => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FDA60;
                } else {
                    cur_pc = 0x801FDA58;
                }
            }
            0x801FDA58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDA6C; return;
                } else {
                    cur_pc = 0x801FDA60;
                }
            }
            0x801FDA60 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801FDA6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fda6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDA6C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD7C0; return;
                } else {
                    cur_pc = 0x801FDA80;
                }
            }
            0x801FDA80 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x801FDA9C;
                } else {
                    cur_pc = 0x801FDA90;
                }
            }
            0x801FDA90 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDBF8; return;
                } else {
                    cur_pc = 0x801FDA9C;
                }
            }
            0x801FDA9C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                cur_pc = 0x801FDAA0;
            }
            0x801FDAA0 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDB24; return;
                } else {
                    cur_pc = 0x801FDAD8;
                }
            }
            0x801FDAD8 => {
                cyc += 7;
                n.r[24] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(12, 0u32);
                n.r[6] = 0x45730000u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.r[6] = n.r[6] | 0x2000u64;
                n.r[31] = 0xFFFFFFFF801FDAF4u64;
                n.fpu_w(32, 14, 8);
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdaf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDAF4 => {
                cyc += 13;
                n.fpu_s(13, 16, 0, 0);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.fpu_mfc1(16);
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[16] = n.r[8];
                n.r[14] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[14];
                n.w16(n.r[25] as u32, n.r[16] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[16] as u32);
                cur_pc = 0x801FDB24;
            }
            0x801FDB24 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x801FDB8C;
                } else {
                    cur_pc = 0x801FDB30;
                }
            }
            0x801FDB30 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(12, 0u32);
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[6] = 0x45730000u64;
                n.r[6] = n.r[6] | 0x2000u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801FDB5Cu64;
                n.fpu_w(32, 14, 6);
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801FDB5C => {
                cyc += 13;
                n.fpu_s(13, 10, 0, 0);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.fpu_mfc1(10);
                n.r[24] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[16] = n.r[12];
                n.r[15] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[15];
                n.w16((n.r[10] as u32).wrapping_add(0x2), n.r[16] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[16] as u32);
                cur_pc = 0x801FDB8C;
            }
            0x801FDB8C => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDBB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FDB98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdb98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDB98 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[14] as u32);
                n.r[9] = n.lo;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FDBB8;
                } else {
                    cur_pc = 0x801FDBB0;
                }
            }
            0x801FDBB0 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                cur_pc = 0x801FDBB8;
            }
            0x801FDBB8 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801FDBE4;
                } else {
                    cur_pc = 0x801FDBC4;
                }
            }
            0x801FDBC4 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[25] as u32);
                n.r[24] = n.lo;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FDBE4;
                } else {
                    cur_pc = 0x801FDBDC;
                }
            }
            0x801FDBDC => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                cur_pc = 0x801FDBE4;
            }
            0x801FDBE4 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDAA0; return;
                } else {
                    cur_pc = 0x801FDBF8;
                }
            }
            0x801FDBF8 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDC68; return;
                } else {
                    cur_pc = 0x801FDC04;
                }
            }
            0x801FDC04 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDC68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FDC10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdc10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDC10 => {
                cyc += 12;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x540));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 16, 0);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_d(3, 10, 8, 6);
                n.fpu_w(33, 4, 18);
                n.fpu_d(60, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FDC78;
                } else {
                    cur_pc = 0x801FDC40;
                }
            }
            0x801FDC40 => {
                cyc += 10;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x548));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_d(3, 4, 8, 6);
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_w(33, 16, 18);
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FDC78;
                } else {
                    cur_pc = 0x801FDC68;
                }
            }
            0x801FDC68 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FDC78u64;
                n.r[6] = 0x61A8u64;
                n.cycles = cyc; n.pc = 0x801FDCA4; return;
            }
            0x801FDC78 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FD7A4; return;
                } else {
                    cur_pc = 0x801FDC8C;
                }
            }
            0x801FDC8C => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdca4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDCA4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[4] = 0x50u64;
                n.r[31] = 0xFFFFFFFF801FDCD0u64;
                n.r[5] = 0xC8u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x801FDCD0 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[4] = 0xFFFFFFFFFFFFF060u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x59F0), n.r[2] as u8);
                n.r[31] = 0xFFFFFFFF801FDCECu64;
                n.r[5] = 0xFA0u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x801FDCEC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[4] = 0xFFFFFFFFFFFFF060u64;
                n.r[31] = 0xFFFFFFFF801FDCFCu64;
                n.r[5] = 0xFA0u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdcfc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDCFC => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFC9)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[8] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFC9)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x2), n.r[14] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[9] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0xFFFFFFC9)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[15] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FDD7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdd7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDD7C => {
                cyc += 33;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x36)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x12), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x14), n.r[25] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x36)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x20), n.r[9] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x36)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x22), n.r[8] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x24), n.r[24] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FDDFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fddfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDDFC => {
                cyc += 21;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x36)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x30), n.r[25] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFC9)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x32), n.r[15] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x34), n.r[13] as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FDE50 => {
                cyc += 3;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                cur_pc = 0x801FDE58;
            }
            0x801FDE58 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE350)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x13u64;
                n.r[7] = 0x2u64;
                n.r[31] = 0xFFFFFFFF801FDE84u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801FDE84 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5710), n.r[2] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fde98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDE98 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54B4));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x54B0));
                n.fpu_s(2, 6, 4, 4);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54AC));
                n.fpu_s(2, 10, 8, 8);
                cur_pc = 0x801FDEB8;
            }
            0x801FDEB8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_s(0, 16, 6, 10);
                n.r[31] = 0xFFFFFFFF801FDED0u64;
                n.fpu_s(0, 12, 16, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x801FDED0 => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(60, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FDF04; return;
                } else {
                    cur_pc = 0x801FDEF8;
                }
            }
            0x801FDEF8 => {
                cyc += 4;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x801FDF04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdf04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDF04 => {
                cyc += 30;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54B4));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.r[1] = 0x42F00000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(3, 8, 16, 4);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54B0));
                n.r[1] = 0x42F00000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3A8)) as i32 as i64 as u64;
                n.r[5] = 0x30u64;
                n.fpu_s(3, 16, 18, 4);
                n.fpu_s(2, 10, 8, 6);
                cur_pc = 0x801FDF78;
            }
            0x801FDF78 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54AC));
                n.cycles = cyc; n.pc = 0x801FDF84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fdf84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FDF84 => {
                cyc += 30;
                n.r[1] = 0x42F00000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(2, 6, 16, 8);
                n.fpu_s(3, 16, 18, 4);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 10, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[15] = n.fpu_mfc1(18);
                n.w8((n.r[1] as u32).wrapping_sub(0x1C48), n.r[15] as u8);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 16, 8);
                n.fpu_s(13, 16, 4, 0);
                n.r[9] = n.fpu_mfc1(16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.w8((n.r[1] as u32).wrapping_sub(0x1C47), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(13, 6, 8, 0);
                cur_pc = 0x801FDFF8;
            }
            0x801FDFF8 => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF801FE008u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C46), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

