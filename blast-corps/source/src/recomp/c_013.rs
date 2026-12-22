// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80200F84 {
            if v_pc < 0x80200798 {
                if v_pc < 0x80200270 {
                    if v_pc < 0x80200118 {
                        if v_pc >= 0x80200008 && v_pc <= 0x80200088 { f_80200008(n); }
                        else                         if v_pc >= 0x8020008C && v_pc <= 0x802000CC { f_8020008c(n); }
                        else                         if v_pc >= 0x802000D0 && v_pc <= 0x80200114 { f_802000d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80200118 && v_pc <= 0x80200148 { f_80200118(n); }
                        else                         if v_pc >= 0x80200150 && v_pc <= 0x802001A8 { f_80200150(n); }
                        else                         if v_pc >= 0x802001AC && v_pc <= 0x802001F0 { f_802001ac(n); }
                        else                         if v_pc >= 0x802001F8 && v_pc <= 0x80200254 { f_802001f8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802004E0 {
                        if v_pc >= 0x80200270 && v_pc <= 0x80200300 { f_80200270(n); }
                        else                         if v_pc >= 0x80200308 && v_pc <= 0x80200398 { f_80200308(n); }
                        else                         if v_pc >= 0x802003A0 && v_pc <= 0x80200428 { f_802003a0(n); }
                        else                         if v_pc >= 0x80200430 && v_pc <= 0x802004D4 { f_80200430(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802004E0 && v_pc <= 0x80200588 { f_802004e0(n); }
                        else                         if v_pc >= 0x80200590 && v_pc <= 0x80200620 { f_80200590(n); }
                        else                         if v_pc >= 0x80200644 && v_pc <= 0x802006D4 { f_80200644(n); }
                        else                         if v_pc >= 0x802006F0 && v_pc <= 0x8020077C { f_802006f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80200B58 {
                    if v_pc < 0x80200944 {
                        if v_pc >= 0x80200798 && v_pc <= 0x802007E4 { f_80200798(n); }
                        else                         if v_pc >= 0x80200800 && v_pc <= 0x80200880 { f_80200800(n); }
                        else                         if v_pc >= 0x80200890 && v_pc <= 0x80200934 { f_80200890(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80200944 && v_pc <= 0x802009B0 { f_80200944(n); }
                        else                         if v_pc >= 0x802009E4 && v_pc <= 0x80200A4C { f_802009e4(n); }
                        else                         if v_pc >= 0x80200A54 && v_pc <= 0x80200AB0 { f_80200a54(n); }
                        else                         if v_pc >= 0x80200AF0 && v_pc <= 0x80200B4C { f_80200af0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80200D84 {
                        if v_pc >= 0x80200B58 && v_pc <= 0x80200BD4 { f_80200b58(n); }
                        else                         if v_pc >= 0x80200BE0 && v_pc <= 0x80200C7C { f_80200be0(n); }
                        else                         if v_pc >= 0x80200C84 && v_pc <= 0x80200D28 { f_80200c84(n); }
                        else                         if v_pc >= 0x80200D2C && v_pc <= 0x80200D54 { f_80200d2c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80200D84 && v_pc <= 0x80200DE0 { f_80200d84(n); }
                        else                         if v_pc >= 0x80200E04 && v_pc <= 0x80200E60 { f_80200e04(n); }
                        else                         if v_pc >= 0x80200E84 && v_pc <= 0x80200EE0 { f_80200e84(n); }
                        else                         if v_pc >= 0x80200F04 && v_pc <= 0x80200F60 { f_80200f04(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8020176C {
                if v_pc < 0x802012DC {
                    if v_pc < 0x802010E4 {
                        if v_pc >= 0x80200F84 && v_pc <= 0x80200FF8 { f_80200f84(n); }
                        else                         if v_pc >= 0x80201000 && v_pc <= 0x80201000 { f_80201000(n); }
                        else                         if v_pc >= 0x80201080 && v_pc <= 0x80201080 { f_80201080(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802010E4 && v_pc <= 0x802010E4 { f_802010e4(n); }
                        else                         if v_pc >= 0x80201164 && v_pc <= 0x802011D8 { f_80201164(n); }
                        else                         if v_pc >= 0x802011EC && v_pc <= 0x80201288 { f_802011ec(n); }
                        else                         if v_pc >= 0x8020128C && v_pc <= 0x8020128C { f_8020128c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80201534 {
                        if v_pc >= 0x802012DC && v_pc <= 0x8020135C { f_802012dc(n); }
                        else                         if v_pc >= 0x80201364 && v_pc <= 0x80201364 { f_80201364(n); }
                        else                         if v_pc >= 0x802013E4 && v_pc <= 0x80201490 { f_802013e4(n); }
                        else                         if v_pc >= 0x80201498 && v_pc <= 0x80201520 { f_80201498(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80201534 && v_pc <= 0x802015D0 { f_80201534(n); }
                        else                         if v_pc >= 0x802015DC && v_pc <= 0x80201668 { f_802015dc(n); }
                        else                         if v_pc >= 0x80201670 && v_pc <= 0x802016E8 { f_80201670(n); }
                        else                         if v_pc >= 0x802016FC && v_pc <= 0x80201754 { f_802016fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80201BC4 {
                    if v_pc < 0x80201994 {
                        if v_pc >= 0x8020176C && v_pc <= 0x802017EC { f_8020176c(n); }
                        else                         if v_pc >= 0x80201808 && v_pc <= 0x80201888 { f_80201808(n); }
                        else                         if v_pc >= 0x80201894 && v_pc <= 0x80201908 { f_80201894(n); }
                        else                         if v_pc >= 0x80201914 && v_pc <= 0x80201988 { f_80201914(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80201994 && v_pc <= 0x80201A08 { f_80201994(n); }
                        else                         if v_pc >= 0x80201A14 && v_pc <= 0x80201A88 { f_80201a14(n); }
                        else                         if v_pc >= 0x80201A94 && v_pc <= 0x80201B14 { f_80201a94(n); }
                        else                         if v_pc >= 0x80201B30 && v_pc <= 0x80201B44 { f_80201b30(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80201DC4 {
                        if v_pc >= 0x80201BC4 && v_pc <= 0x80201BC4 { f_80201bc4(n); }
                        else                         if v_pc >= 0x80201C44 && v_pc <= 0x80201C44 { f_80201c44(n); }
                        else                         if v_pc >= 0x80201CC4 && v_pc <= 0x80201CC4 { f_80201cc4(n); }
                        else                         if v_pc >= 0x80201D44 && v_pc <= 0x80201D44 { f_80201d44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80201DC4 && v_pc <= 0x80201DC4 { f_80201dc4(n); }
                        else                         if v_pc >= 0x80201E44 && v_pc <= 0x80201EBC { f_80201e44(n); }
                        else                         if v_pc >= 0x80201EF0 && v_pc <= 0x80201F7C { f_80201ef0(n); }
                        else                         if v_pc >= 0x80201F88 && v_pc <= 0x80201FAC { f_80201f88(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80200008 || nxt > 0x80201FAC { return; }
    }
}

pub fn f_80200008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200008 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80200010u64;
                n.cycles = cyc; n.pc = 0x802753F8; return;
            }
            0x80200010 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200018;
                }
            }
            0x80200018 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80200020u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x80200020 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200028;
                }
            }
            0x80200028 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200040;
                }
            }
            0x80200040 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200048;
                }
            }
            0x80200048 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x8020005C;
                }
            }
            0x8020005C => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x20u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200160; return;
                } else {
                    cur_pc = 0x8020007C;
                }
            }
            0x8020007C => {
                cyc += 3;
                n.r[1] = if n.r[8] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020008C; return;
                } else {
                    cur_pc = 0x80200088;
                }
            }
            0x80200088 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200160; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200090; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020008c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020008C => {
                cyc += 2;
                n.r[1] = 0x80000u64;
                cur_pc = 0x80200090;
            }
            0x80200090 => {
                cyc += 3;
                n.r[1] = if n.r[8] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802000FC; return;
                } else {
                    cur_pc = 0x8020009C;
                }
            }
            0x8020009C => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x1u64;
                n.r[1] = if n.r[8] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802000B0;
                } else {
                    cur_pc = 0x802000AC;
                }
            }
            0x802000AC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802000FC; return;
                } else {
                    cur_pc = 0x802000B4;
                }
            }
            0x802000B0 => {
                cyc += 2;
                n.r[1] = 0x400000u64;
                cur_pc = 0x802000B4;
            }
            0x802000B4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802000C0;
                } else {
                    cur_pc = 0x802000BC;
                }
            }
            0x802000BC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200578; return;
                } else {
                    cur_pc = 0x802000C4;
                }
            }
            0x802000C0 => {
                cyc += 2;
                n.r[1] = 0x800000u64;
                cur_pc = 0x802000C4;
            }
            0x802000C4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802000D0; return;
                } else {
                    cur_pc = 0x802000CC;
                }
            }
            0x802000CC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802005F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802000D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802000d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802000D0 => {
                cyc += 2;
                n.r[1] = 0x1000000u64;
                cur_pc = 0x802000D4;
            }
            0x802000D4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802000E0;
                } else {
                    cur_pc = 0x802000DC;
                }
            }
            0x802000DC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200660; return;
                } else {
                    cur_pc = 0x802000E4;
                }
            }
            0x802000E0 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80000000u64;
                cur_pc = 0x802000E4;
            }
            0x802000E4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x802000F4;
                } else {
                    cur_pc = 0x802000EC;
                }
            }
            0x802000EC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020041C; return;
                } else {
                    cur_pc = 0x802000F4;
                }
            }
            0x802000F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006AC; return;
                } else {
                    cur_pc = 0x802000FC;
                }
            }
            0x802000FC => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200114;
                } else {
                    cur_pc = 0x80200110;
                }
            }
            0x80200110 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200308; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200118; return;
                }
            }
            0x80200114 => {
                cyc += 2;
                n.r[1] = 0x100u64;
                n.cycles = cyc; n.pc = 0x80200118; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200118 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200124;
                } else {
                    cur_pc = 0x80200120;
                }
            }
            0x80200120 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200270; return;
                } else {
                    cur_pc = 0x80200128;
                }
            }
            0x80200124 => {
                cyc += 2;
                n.r[1] = 0x8000u64;
                cur_pc = 0x80200128;
            }
            0x80200128 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200134;
                } else {
                    cur_pc = 0x80200130;
                }
            }
            0x80200130 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200590; return;
                } else {
                    cur_pc = 0x80200138;
                }
            }
            0x80200134 => {
                cyc += 2;
                n.r[1] = 0x10000u64;
                cur_pc = 0x80200138;
            }
            0x80200138 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200144;
                } else {
                    cur_pc = 0x80200140;
                }
            }
            0x80200140 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802005B4; return;
                } else {
                    cur_pc = 0x80200148;
                }
            }
            0x80200144 => {
                cyc += 2;
                n.r[1] = 0x80000u64;
                cur_pc = 0x80200148;
            }
            0x80200148 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200158; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200150; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200150 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802005CC; return;
                } else {
                    cur_pc = 0x80200158;
                }
            }
            0x80200158 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006AC; return;
                } else {
                    cur_pc = 0x80200160;
                }
            }
            0x80200160 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x800000u64;
                if b_taken {
                    cur_pc = 0x80200180;
                } else {
                    cur_pc = 0x80200170;
                }
            }
            0x80200170 => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x1u64;
                n.r[1] = if n.r[11] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802001D8; return;
                } else {
                    cur_pc = 0x80200180;
                }
            }
            0x80200180 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    cur_pc = 0x80200190;
                } else {
                    cur_pc = 0x80200188;
                }
            }
            0x80200188 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200430; return;
                } else {
                    cur_pc = 0x80200190;
                }
            }
            0x80200190 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x2000000u64;
                if b_taken {
                    cur_pc = 0x802001A0;
                } else {
                    cur_pc = 0x80200198;
                }
            }
            0x80200198 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802003BC; return;
                } else {
                    cur_pc = 0x802001A0;
                }
            }
            0x802001A0 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802001AC; return;
                } else {
                    cur_pc = 0x802001A8;
                }
            }
            0x802001A8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802004A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802001B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802001ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802001AC => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x802001B0;
            }
            0x802001B0 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802001BC;
                } else {
                    cur_pc = 0x802001B8;
                }
            }
            0x802001B8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x20u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200578; return;
                } else {
                    cur_pc = 0x802001C0;
                }
            }
            0x802001BC => {
                cyc += 2;
                n.r[1] = 0x20u64;
                cur_pc = 0x802001C0;
            }
            0x802001C0 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802001D0;
                } else {
                    cur_pc = 0x802001C8;
                }
            }
            0x802001C8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200530; return;
                } else {
                    cur_pc = 0x802001D0;
                }
            }
            0x802001D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006AC; return;
                } else {
                    cur_pc = 0x802001D8;
                }
            }
            0x802001D8 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    cur_pc = 0x802001F0;
                } else {
                    cur_pc = 0x802001E8;
                }
            }
            0x802001E8 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802004C4; return;
                } else {
                    cur_pc = 0x802001F0;
                }
            }
            0x802001F0 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x20000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200200; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802001F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802001f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802001F8 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x80200238;
                } else {
                    cur_pc = 0x80200200;
                }
            }
            0x80200200 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x100000u64;
                if b_taken {
                    cur_pc = 0x80200210;
                } else {
                    cur_pc = 0x80200208;
                }
            }
            0x80200208 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020028C; return;
                } else {
                    cur_pc = 0x80200210;
                }
            }
            0x80200210 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x200000u64;
                if b_taken {
                    cur_pc = 0x80200220;
                } else {
                    cur_pc = 0x80200218;
                }
            }
            0x80200218 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x80200254;
                } else {
                    cur_pc = 0x80200220;
                }
            }
            0x80200220 => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x800000u64;
                if b_taken {
                    cur_pc = 0x80200230;
                } else {
                    cur_pc = 0x80200228;
                }
            }
            0x80200228 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802003A0; return;
                } else {
                    cur_pc = 0x80200230;
                }
            }
            0x80200230 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006AC; return;
                } else {
                    cur_pc = 0x80200238;
                }
            }
            0x80200238 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x40000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200254;
                }
            }
            0x80200254 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x10000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200270; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200270 => {
                cyc += 7;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x8020028C;
                }
            }
            0x8020028C => {
                cyc += 29;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x80000u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x108), n.r[8] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x10C), 0u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[14] = 0x14u64;
                n.w16((n.r[15] as u32).wrapping_add(0x104), n.r[14] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x104)) as u64;
                n.r[4] = 0x800Cu64;
                n.r[31] = 0xFFFFFFFF80200300u64;
                n.w16((n.r[10] as u32).wrapping_add(0x102), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80200300 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200308; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200308(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200308 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x548C)) as i16 as i64 as u64;
                n.r[12] = 0x80u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x0u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x108), n.r[14] as u32);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x548C)) as i16 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x10C), n.r[13] as u32);
                n.w16((n.r[8] as u32).wrapping_add(0x104), n.r[25] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                cur_pc = 0x80200388;
            }
            0x80200388 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x104)) as u64;
                n.r[4] = 0x800Cu64;
                n.r[31] = 0xFFFFFFFF80200398u64;
                n.w16((n.r[9] as u32).wrapping_add(0x102), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80200398 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802003A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802003a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802003A0 => {
                cyc += 7;
                n.r[24] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x400000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802003BC;
                }
            }
            0x802003BC => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE9), n.r[15] as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x5060)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AEA), n.r[15] as u8);
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200400;
                } else {
                    cur_pc = 0x802003EC;
                }
            }
            0x802003EC => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802003F8u64;
                n.r[5] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x802003F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200400;
                }
            }
            0x80200400 => {
                cyc += 7;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x20000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x8020041C;
                }
            }
            0x8020041C => {
                cyc += 3;
                n.r[4] = 0x4000000u64;
                n.r[31] = 0xFFFFFFFF80200428u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x80200428 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200430; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200430(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200430 => {
                cyc += 10;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[8] = n.r[5] | 0x7u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF80200458u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80200458 => {
                cyc += 13;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0x1000000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[9] = n.r[5] | 0x15u64;
                n.r[5] = n.r[9];
                n.r[24] = n.r[5] | n.r[1];
                n.r[5] = n.r[24];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020048Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x8020048C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80200494u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x80200494 => {
                cyc += 3;
                n.r[4] = 0x1000u64;
                n.r[31] = 0xFFFFFFFF802004A0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x802004A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802004A8;
                }
            }
            0x802004A8 => {
                cyc += 7;
                n.r[12] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x40000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802004C4;
                }
            }
            0x802004C4 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3ABF)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802004E8; return;
                } else {
                    cur_pc = 0x802004D4;
                }
            }
            0x802004D4 => {
                cyc += 3;
                n.r[4] = 0x200000u64;
                n.r[31] = 0xFFFFFFFF802004E0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802004e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802004E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802004E8;
                }
            }
            0x802004E8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x5490)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80200514;
                } else {
                    cur_pc = 0x802004F8;
                }
            }
            0x802004F8 => {
                cyc += 7;
                n.r[10] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x10000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200514;
                }
            }
            0x80200514 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x10000000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200530;
                }
            }
            0x80200530 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x5490)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8020055C;
                } else {
                    cur_pc = 0x80200540;
                }
            }
            0x80200540 => {
                cyc += 7;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x8020055C;
                }
            }
            0x8020055C => {
                cyc += 7;
                n.r[12] = 0x800u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x80200578;
                }
            }
            0x80200578 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x10u64;
                n.r[31] = 0xFFFFFFFF80200588u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x80200588 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200590; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200590(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200590 => {
                cyc += 4;
                n.r[4] = 0x20000u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802005A0u64;
                n.r[6] = 0x3F400000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x802005A0 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF802005ACu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x802005AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802005B4;
                }
            }
            0x802005B4 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802005C4u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x802005C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802005CC;
                }
            }
            0x802005CC => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0x3F190000u64;
                n.r[6] = n.r[6] | 0x999Au64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x4000u64;
                n.r[31] = 0xFFFFFFFF802005F0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x802005F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    cur_pc = 0x802005F8;
                }
            }
            0x802005F8 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE9)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[10] == n.r[11];
                if b_taken {
                    cur_pc = 0x80200620;
                } else {
                    cur_pc = 0x80200610;
                }
            }
            0x80200610 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AEA)) as u64;
                let b_taken = n.r[10] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200644; return;
                } else {
                    cur_pc = 0x80200620;
                }
            }
            0x80200620 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x57D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x57CC)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802006D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200644; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200644 => {
                cyc += 7;
                n.r[24] = 0x1000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802006D4;
                } else {
                    cur_pc = 0x80200660;
                }
            }
            0x80200660 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x548A)) as i16 as i64 as u64;
                n.r[1] = 0xCu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x80200690;
                } else {
                    cur_pc = 0x80200674;
                }
            }
            0x80200674 => {
                cyc += 7;
                n.r[12] = 0x2000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802006D4;
                } else {
                    cur_pc = 0x80200690;
                }
            }
            0x80200690 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x57CC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802006A4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x57D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x802006A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802006D4;
                } else {
                    cur_pc = 0x802006AC;
                }
            }
            0x802006AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802006C0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x802006C0 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5F8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802006D4u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802006D4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802006f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802006F0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF80200704u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x547C)) as u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80200704 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80200714 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5480), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x547C), n.r[15] as u8);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x9u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200BC4; return;
                } else {
                    cur_pc = 0x80200748;
                }
            }
            0x80200748 => {
                cyc += 6;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[1] as u32).wrapping_add(0x620)) as i32 as i64 as u64;
                let j_tgt = n.r[24] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80200760 => {
                cyc += 7;
                n.r[25] = 0x6B0000u64;
                n.r[8] = 0x6C0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD3F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802007B0; return;
                } else {
                    cur_pc = 0x8020077C;
                }
            }
            0x8020077C => {
                cyc += 7;
                n.r[9] = 0x6C0000u64;
                n.r[10] = 0x6D0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF2F0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3D30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802007B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200798; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200798(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200798 => {
                cyc += 7;
                n.r[11] = 0x6D0000u64;
                n.r[12] = 0x6F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x3D30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8980)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                cur_pc = 0x802007B0;
            }
            0x802007B0 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x2u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF802007E4u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x802007E4 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) >> 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = n.r[9] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200BAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200800; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200800(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200800 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[13] as u32) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[14] = ((n.r[15] as i32) >> 11) as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[14] as u8);
                n.r[24] = n.r16(n.r[13] as u32) as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x8u64 { 1 } else { 0 };
                n.r[25] = ((n.r[24] as i32) >> 6) as i64 as u64;
                n.r[8] = n.r[25] & 0x1Fu64;
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[8] as u8);
                n.r[9] = n.r16(n.r[13] as u32) as u64;
                n.r[11] = ((n.r[9] as i32) >> 1) as i64 as u64;
                n.r[10] = n.r[11] & 0x1Fu64;
                let b_taken = n.r[1] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x21), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200B58; return;
                } else {
                    cur_pc = 0x8020084C;
                }
            }
            0x8020084C => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_add(0x644)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80200864 => {
                cyc += 7;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[1] = 0x403F0000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_mtc1(4, 0u32);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200890; return;
                } else {
                    cur_pc = 0x80200880;
                }
            }
            0x80200880 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                n.cycles = cyc; n.pc = 0x80200890; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200890(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200890 => {
                cyc += 9;
                n.r[1] = 0x3FF40000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(2, 6, 16, 18);
                n.fpu_d(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x403F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200950; return;
                } else {
                    cur_pc = 0x802008B4;
                }
            }
            0x802008B4 => {
                cyc += 13;
                n.r[24] = n.fpu_cfc1(31);
                n.r[25] = 0x1u64;
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(36, 8, 10, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    cur_pc = 0x80200934;
                } else {
                    cur_pc = 0x802008E8;
                }
            }
            0x802008E8 => {
                cyc += 13;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[25] = 0x1u64;
                n.fpu_d(1, 8, 10, 8);
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_d(36, 8, 8, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8020092C;
                } else {
                    cur_pc = 0x8020091C;
                }
            }
            0x8020091C => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[25] = n.r[25] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200944; return;
                } else {
                    cur_pc = 0x8020092C;
                }
            }
            0x8020092C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200944; return;
                } else {
                    cur_pc = 0x80200934;
                }
            }
            0x80200934 => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(8);
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020092C; return; }
                    cur_pc = 0x8020092C;
                } else {
                    n.cycles = cyc; n.pc = 0x80200944; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200944(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200944 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200A18; return;
                } else {
                    cur_pc = 0x80200950;
                }
            }
            0x80200950 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 18, 16);
                if b_taken {
                    cur_pc = 0x80200970;
                } else {
                    cur_pc = 0x80200960;
                }
            }
            0x80200960 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 4);
                cur_pc = 0x80200970;
            }
            0x80200970 => {
                cyc += 16;
                n.r[1] = 0x3FF40000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 6, 18, 0);
                n.r[9] = 0x1u64;
                n.fpu_d(2, 8, 6, 10);
                n.r[13] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_d(36, 16, 8, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802009FC; return;
                } else {
                    cur_pc = 0x802009B0;
                }
            }
            0x802009B0 => {
                cyc += 13;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[9] = 0x1u64;
                n.fpu_d(1, 16, 8, 16);
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_d(36, 16, 16, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802009F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802009E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802009e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802009E4 => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(16);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[9] | n.r[1];
                if b_taken {
                    cur_pc = 0x80200A0C;
                } else {
                    cur_pc = 0x802009F4;
                }
            }
            0x802009F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80200A0C;
                } else {
                    cur_pc = 0x802009FC;
                }
            }
            0x802009FC => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(16);
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802009F4; return; }
                    cur_pc = 0x802009F4;
                } else {
                    cur_pc = 0x80200A0C;
                }
            }
            0x80200A0C => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[13] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[9] as u8);
                cur_pc = 0x80200A18;
            }
            0x80200A18 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = if (n.r[11] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80200A30;
                } else {
                    cur_pc = 0x80200A28;
                }
            }
            0x80200A28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x80200A38;
                } else {
                    cur_pc = 0x80200A30;
                }
            }
            0x80200A30 => {
                cyc += 3;
                n.r[10] = 0x3u64;
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[10] as u8);
                cur_pc = 0x80200A38;
            }
            0x80200A38 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[15] = ((n.r[12] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80200A4C;
                } else {
                    cur_pc = 0x80200A44;
                }
            }
            0x80200A44 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x80200A4C;
            }
            0x80200A4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x21), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200B58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200A54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200a54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200A54 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = if (n.r[14] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80200A6C;
                } else {
                    cur_pc = 0x80200A64;
                }
            }
            0x80200A64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x80200A74;
                } else {
                    cur_pc = 0x80200A6C;
                }
            }
            0x80200A6C => {
                cyc += 3;
                n.r[24] = 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[24] as u8);
                cur_pc = 0x80200A74;
            }
            0x80200A74 => {
                cyc += 11;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0x3u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.w8((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x20)) as u64;
                n.r[13] = n.lo;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[13] as u8);
                n.fpu_mtc1(4, n.r[9] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.fpu_w(32, 18, 4);
                if b_taken {
                    cur_pc = 0x80200AB0;
                } else {
                    cur_pc = 0x80200AA0;
                }
            }
            0x80200AA0 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 6);
                cur_pc = 0x80200AB0;
            }
            0x80200AB0 => {
                cyc += 16;
                n.r[1] = 0x3FEA0000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 10, 18, 0);
                n.r[10] = 0x1u64;
                n.fpu_d(2, 16, 10, 8);
                n.r[11] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 4, 16, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200B3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200AF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200af0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200AF0 => {
                cyc += 13;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[10] = 0x1u64;
                n.fpu_d(1, 4, 16, 4);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 4, 4, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80200B34;
                } else {
                    cur_pc = 0x80200B24;
                }
            }
            0x80200B24 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(4);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    cur_pc = 0x80200B4C;
                } else {
                    cur_pc = 0x80200B34;
                }
            }
            0x80200B34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x80200B4C;
                } else {
                    cur_pc = 0x80200B3C;
                }
            }
            0x80200B3C => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(4);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80200B34; return; }
                    cur_pc = 0x80200B34;
                } else {
                    cur_pc = 0x80200B4C;
                }
            }
            0x80200B4C => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[11] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x21), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x80200B58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200B58 => {
                cyc += 21;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[15] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[24];
                n.r[13] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[25] | n.r[13];
                n.r[14] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = n.r[9] | 0x1u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, n.r[11] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) >> 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[13] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200800; return;
                } else {
                    cur_pc = 0x80200BAC;
                }
            }
            0x80200BAC => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                cur_pc = 0x80200BC4;
            }
            0x80200BC4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80200BD4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x5480), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200BE0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBB000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x1301u64;
                n.r[1] = 0xC0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                cur_pc = 0x80200C60;
            }
            0x80200C60 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & n.r[1];
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200C84; return;
                } else {
                    cur_pc = 0x80200C7C;
                }
            }
            0x80200C7C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200D84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200C84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200c84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200C84 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xF0A0000u64;
                n.r[13] = n.r[13] | 0x4000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFC150000u64;
                n.r[24] = n.r[24] | 0x7E2Au64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFDFEu64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                cur_pc = 0x80200D04;
            }
            0x80200D04 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x40000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[12] as u32);
                let b_taken = n.r[12] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200D2C; return;
                } else {
                    cur_pc = 0x80200D28;
                }
            }
            0x80200D28 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x80000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200D40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200D30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200d2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200D2C => {
                cyc += 2;
                n.r[1] = 0x80000u64;
                cur_pc = 0x80200D30;
            }
            0x80200D30 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80200D4C;
                } else {
                    cur_pc = 0x80200D38;
                }
            }
            0x80200D38 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80200D4C;
                } else {
                    cur_pc = 0x80200D40;
                }
            }
            0x80200D40 => {
                cyc += 3;
                n.r[11] = 0x60u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x6B), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x80200D54;
                } else {
                    cur_pc = 0x80200D4C;
                }
            }
            0x80200D4C => {
                cyc += 3;
                n.r[9] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x6B), n.r[9] as u8);
                cur_pc = 0x80200D54;
            }
            0x80200D54 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x6B)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0xFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200DD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80200D84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200D84 => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.r[9] = n.r[9] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = 0x200000u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80200DD8;
            }
            0x80200DD8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                cur_pc = 0x80200DDC;
            }
            0x80200DDC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                cur_pc = 0x80200DE0;
            }
            0x80200DE0 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[14] = n.r[14] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.cycles = cyc; n.pc = 0x80200E04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200e04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200E04 => {
                cyc += 22;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x5480)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x87)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x1FFu64;
                n.r[24] = ((n.r[15] as u32) << 9) as i32 as i64 as u64;
                n.r[25] = n.r[24] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0x7080000u64;
                n.r[10] = n.r[10] | 0x200u64;
                cur_pc = 0x80200E58;
            }
            0x80200E58 => {
                cyc += 2;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x80200E5C;
            }
            0x80200E5C => {
                cyc += 2;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                cur_pc = 0x80200E60;
            }
            0x80200E60 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80200E84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200e84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200E84 => {
                cyc += 22;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[12] = n.r[10] & 0xFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[11] = n.r[13] | n.r[1];
                n.r[24] = n.r[11] | n.r[15];
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFFu64;
                cur_pc = 0x80200ED8;
            }
            0x80200ED8 => {
                cyc += 2;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                cur_pc = 0x80200EDC;
            }
            0x80200EDC => {
                cyc += 2;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x80200EE0;
            }
            0x80200EE0 => {
                cyc += 10;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = n.r[9] | n.r[1];
                n.r[25] = n.r[24] & 0xFFFu64;
                n.r[8] = n.r[14] | n.r[25];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80200F04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200f04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200F04 => {
                cyc += 22;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x87)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0x1FFu64;
                n.r[11] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = n.r[11] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                cur_pc = 0x80200F58;
            }
            0x80200F58 => {
                cyc += 2;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x80200F5C;
            }
            0x80200F5C => {
                cyc += 2;
                n.r[14] = 0x80000u64;
                cur_pc = 0x80200F60;
            }
            0x80200F60 => {
                cyc += 10;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.r[9] = n.r[13] & 0xFFFu64;
                n.cycles = cyc; n.pc = 0x80200F84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80200f84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80200F84 => {
                cyc += 22;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[14] & 0xFFFu64;
                n.r[15] = n.r[11] | n.r[1];
                n.r[8] = n.r[15] | n.r[25];
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0xC0000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[9] & 0xFFFu64;
                n.r[24] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0xFFFu64;
                n.r[10] = n.r[24] | n.r[8];
                cur_pc = 0x80200FD8;
            }
            0x80200FD8 => {
                cyc += 2;
                n.r[14] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80200FDC;
            }
            0x80200FDC => {
                cyc += 2;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x80200FE0;
            }
            0x80200FE0 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & n.r[1];
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201000; return;
                } else {
                    cur_pc = 0x80200FF8;
                }
            }
            0x80200FF8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802010E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201000(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201000 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFu64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[9] = n.r[13] & 0xFFFu64;
                n.r[11] = n.r[15] | n.r[9];
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r[12] & 0xFFFu64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[13] & 0xFFFu64;
                n.r[24] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[24] | n.r[15];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201080(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201080 => {
                cyc += 25;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r[13] & 0xFFFFu64;
                n.r[11] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = n.r[11] & 0xFFFFu64;
                n.r[15] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = n.r[15] | n.r[8];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB2000000u64;
                n.r[9] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x400u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802011C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802010E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802010e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802010E4 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[14] & 0xFFFu64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[24] = n.r[13] | n.r[1];
                n.r[8] = n.r[15] & 0xFFFu64;
                n.r[10] = n.r[24] | n.r[8];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[25] & 0xFFFu64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFu64;
                n.r[9] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[8] = n.r[9] | n.r[24];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201164; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201164(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201164 => {
                cyc += 25;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = n.r[15] & 0xFFFFu64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFFu64;
                n.r[24] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = n.r[24] | n.r[12];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB2000000u64;
                n.r[8] = 0x10000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x400u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x802011C4;
            }
            0x802011C4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (240i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200DE0; return;
                } else {
                    cur_pc = 0x802011D8;
                }
            }
            0x802011D8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (320i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80200DDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802011EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802011ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802011EC => {
                cyc += 20;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1301u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = 0x80000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as i32) >> 3) as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[13] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80201240 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0x6A0000u64;
                n.r[15] = 0x690000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB550)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x32B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80201288u64;
                n.r[7] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80201288 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.cycles = cyc; n.pc = 0x8020128C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020128c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020128C => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5470), n.r[13] as u32);
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020128C; return; }
                    cur_pc = 0x8020128C;
                } else {
                    n.cycles = cyc; n.pc = 0x802012DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802012dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802012DC => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5460), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), 0u64 as u8);
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3E8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), 0u64 as u8);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x1330), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x1BD0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x1334), n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x8020135C;
            }
            0x8020135C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201364(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201364 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x1301u64;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0x100000u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802013E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802013e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802013E4 => {
                cyc += 28;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFC750000u64;
                n.r[14] = n.r[14] | 0x7E4Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFA3Du64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[16] = n.r16((n.r[16] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80201474;
                } else {
                    cur_pc = 0x80201454;
                }
            }
            0x80201454 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80201480;
                } else {
                    cur_pc = 0x8020145C;
                }
            }
            0x8020145C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    cur_pc = 0x80201474;
                } else {
                    cur_pc = 0x80201464;
                }
            }
            0x80201464 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016CC; return;
                } else {
                    cur_pc = 0x8020146C;
                }
            }
            0x8020146C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201730; return;
                } else {
                    cur_pc = 0x80201474;
                }
            }
            0x80201474 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201730; return;
                } else {
                    cur_pc = 0x80201480;
                }
            }
            0x80201480 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x545C)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802014B0; return;
                } else {
                    cur_pc = 0x80201490;
                }
            }
            0x80201490 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201570; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201498; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201498(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201498 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802015A8; return;
                } else {
                    cur_pc = 0x802014A0;
                }
            }
            0x802014A0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201634; return;
                } else {
                    cur_pc = 0x802014A8;
                }
            }
            0x802014A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    cur_pc = 0x802014B0;
                }
            }
            0x802014B0 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x545F)) as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802014D8;
                } else {
                    cur_pc = 0x802014C8;
                }
            }
            0x802014C8 => {
                cyc += 4;
                n.r[12] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x802014EC;
                } else {
                    cur_pc = 0x802014D8;
                }
            }
            0x802014D8 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x545F)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[15] as u8);
                cur_pc = 0x802014EC;
            }
            0x802014EC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x545F)) as u64;
                n.r[1] = if (n.r[24] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x80201508;
                } else {
                    cur_pc = 0x80201500;
                }
            }
            0x80201500 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x80201520;
                } else {
                    cur_pc = 0x80201508;
                }
            }
            0x80201508 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x545F)) as u64;
                n.r[25] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[8] as u8);
                cur_pc = 0x80201520;
            }
            0x80201520 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x545F)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201534; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201534 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x5460)) as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[10] = 0x1u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), n.r[10] as u32);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x1C20)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80201568u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80201568 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    cur_pc = 0x80201570;
                }
            }
            0x80201570 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[13] as u8);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80201590u64;
                n.r[5] = 0x28u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80201590 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    cur_pc = 0x80201598;
                }
            }
            0x80201598 => {
                cyc += 4;
                n.r[15] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    cur_pc = 0x802015A8;
                }
            }
            0x802015A8 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802015B4u64;
                n.r[5] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x802015B4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802015D0;
                } else {
                    cur_pc = 0x802015BC;
                }
            }
            0x802015BC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x545E)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802015DC; return;
                } else {
                    cur_pc = 0x802015D0;
                }
            }
            0x802015D0 => {
                cyc += 4;
                n.r[25] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802015DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802015dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802015DC => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x545E)) as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80201604;
                } else {
                    cur_pc = 0x802015F4;
                }
            }
            0x802015F4 => {
                cyc += 4;
                n.r[9] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80201618;
                } else {
                    cur_pc = 0x80201604;
                }
            }
            0x80201604 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x545E)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[11] as u8);
                cur_pc = 0x80201618;
            }
            0x80201618 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x545E)) as u64;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016AC; return;
                } else {
                    cur_pc = 0x80201634;
                }
            }
            0x80201634 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80201640u64;
                n.r[5] = 0x32u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80201640 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80201654;
                } else {
                    cur_pc = 0x80201648;
                }
            }
            0x80201648 => {
                cyc += 4;
                n.r[24] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), n.r[24] as u32);
                cur_pc = 0x80201654;
            }
            0x80201654 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x545E)) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201670; return;
                } else {
                    cur_pc = 0x80201668;
                }
            }
            0x80201668 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201684; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201670; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201670(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201670 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x545E)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[9] as u8);
                cur_pc = 0x80201684;
            }
            0x80201684 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x545E)) as u64;
                n.r[11] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x802016AC;
                } else {
                    cur_pc = 0x802016A0;
                }
            }
            0x802016A0 => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x545C), n.r[12] as u32);
                cur_pc = 0x802016AC;
            }
            0x802016AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802016B4u64;
                n.cycles = cyc; n.pc = 0x801E96F8; return;
            }
            0x802016B4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201730; return;
                } else {
                    cur_pc = 0x802016BC;
                }
            }
            0x802016BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802016C4u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802016C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201730; return;
                } else {
                    cur_pc = 0x802016CC;
                }
            }
            0x802016CC => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x545F)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x802016E8;
                } else {
                    cur_pc = 0x802016E0;
                }
            }
            0x802016E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802016FC; return;
                } else {
                    cur_pc = 0x802016E8;
                }
            }
            0x802016E8 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x545F)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545F), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x802016FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802016fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802016FC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x545F)) as u64;
                n.r[1] = if (n.r[8] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x80201718;
                } else {
                    cur_pc = 0x80201710;
                }
            }
            0x80201710 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80201730;
                } else {
                    cur_pc = 0x80201718;
                }
            }
            0x80201718 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x545F)) as u64;
                n.r[11] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x545E), n.r[13] as u8);
                cur_pc = 0x80201730;
            }
            0x80201730 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x545E)) as u64;
                n.r[1] = if (n.r[10] as i64) < (61i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020176C; return;
                } else {
                    cur_pc = 0x80201744;
                }
            }
            0x80201744 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x5458)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020176C; return;
                } else {
                    cur_pc = 0x80201754;
                }
            }
            0x80201754 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFABA8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020176Cu64;
                n.r[5] = 0x69u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020176c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020176C => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFA000000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x545E)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFB000000u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x545F)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x31Du64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xF0A0000u64;
                n.r[10] = n.r[10] | 0x4000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802017EC;
            }
            0x802017EC => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[15] = 0x50u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), 0u32);
                n.cycles = cyc; n.pc = 0x80201808; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201808(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201808 => {
                cyc += 4;
                n.r[24] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), 0u32);
                cur_pc = 0x80201814;
            }
            0x80201814 => {
                cyc += 23;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFD100000u64;
                n.r[8] = n.r[8] | 0x9Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x5460)) as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x5470)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                cur_pc = 0x8020186C;
            }
            0x8020186C => {
                cyc += 8;
                n.r[9] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = n.r[9] & 0x1FFu64;
                n.r[10] = ((n.r[13] as u32) << 9) as i32 as i64 as u64;
                n.r[12] = n.r[10] | n.r[1];
                cur_pc = 0x80201888;
            }
            0x80201888 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201894; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201894 => {
                cyc += 23;
                n.r[24] = 0x7080000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                cur_pc = 0x802018EC;
            }
            0x802018EC => {
                cyc += 8;
                n.r[14] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[9] & 0xFFFu64;
                n.r[8] = n.r[14] | n.r[1];
                n.r[10] = n.r[8] | n.r[13];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                cur_pc = 0x80201908;
            }
            0x80201908 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201914 => {
                cyc += 23;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r[25] & 0xFFFu64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[11] | n.r[1];
                n.r[12] = n.r[10] & 0xFFFu64;
                n.r[15] = n.r[9] | n.r[12];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                cur_pc = 0x8020196C;
            }
            0x8020196C => {
                cyc += 8;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                cur_pc = 0x80201988;
            }
            0x80201988 => {
                cyc += 4;
                n.r[11] = n.r[14] & 0x1FFu64;
                n.r[8] = ((n.r[11] as u32) << 9) as i32 as i64 as u64;
                n.r[13] = n.r[8] | n.r[1];
                n.cycles = cyc; n.pc = 0x80201994; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201994(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201994 => {
                cyc += 23;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0x80000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[14] & 0xFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[9] & 0xFFFu64;
                n.r[13] = n.r[8] | n.r[1];
                n.r[15] = n.r[13] | n.r[12];
                n.w32(n.r[24] as u32, n.r[15] as u32);
                cur_pc = 0x802019EC;
            }
            0x802019EC => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                cur_pc = 0x80201A08;
            }
            0x80201A08 => {
                cyc += 4;
                n.r[12] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[11] & 0xFFFu64;
                n.r[10] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201A14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201a14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201A14 => {
                cyc += 23;
                n.r[15] = n.r[12] & 0xFFFu64;
                n.r[24] = n.r[10] | n.r[15];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[10] & 0xFFFu64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[13] & 0xFFFu64;
                n.r[25] = n.r[24] | n.r[1];
                cur_pc = 0x80201A6C;
            }
            0x80201A6C => {
                cyc += 8;
                n.r[10] = n.r[25] | n.r[12];
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80201A88;
            }
            0x80201A88 => {
                cyc += 4;
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201A94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201a94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201A94 => {
                cyc += 23;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFFFu64;
                n.r[13] = ((n.r[9] as u32) << 12) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFu64;
                n.r[14] = n.r[13] | n.r[24];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = n.r[15] & 0xFFFFu64;
                n.r[11] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = n.r[11] & 0xFFFFu64;
                n.r[24] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[24] | n.r[8];
                cur_pc = 0x80201AEC;
            }
            0x80201AEC => {
                cyc += 8;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB2000000u64;
                n.r[14] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80201B08;
            }
            0x80201B08 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                cur_pc = 0x80201B14;
            }
            0x80201B14 => {
                cyc += 7;
                n.r[14] = n.r[14] | 0x400u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (120i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201814; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201B30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201b30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201B30 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (160i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201808; return;
                } else {
                    cur_pc = 0x80201B44;
                }
            }
            0x80201B44 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[14] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x4240u64;
                n.r[9] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201BC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201bc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201BC4 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFFC8C80000u64;
                n.r[12] = n.r[12] | 0xC8FFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFC110000u64;
                n.r[14] = n.r[14] | 0xB223u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFF670000u64;
                n.r[24] = n.r[24] | 0xFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFD180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFAD50)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201C44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201c44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201C44 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = 0x7050000u64;
                n.r[25] = n.r[25] | 0x4300u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0x73F0000u64;
                n.r[12] = n.r[12] | 0xF080u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201CC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201cc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201CC4 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5180000u64;
                n.r[25] = n.r[25] | 0x1000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0x50000u64;
                n.r[10] = n.r[10] | 0x4300u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x70000u64;
                n.r[8] = n.r[8] | 0xC07Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80201D44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201d44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201D44 => {
                cyc += 33;
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFFu64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.r[12] = n.r[25] & 0xFFFu64;
                n.r[24] = n.r[11] | n.r[1];
                n.r[10] = n.r[24] | n.r[12];
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[11] & 0xFFFu64;
                n.r[9] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[10] = n.r[12] & 0xFFFu64;
                n.r[15] = n.r[9] | n.r[10];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80201DC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201dc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201DC4 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB3000000u64;
                n.r[24] = 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB2000000u64;
                n.r[14] = 0xA30000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xC3u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1301u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80201E44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201E44 => {
                cyc += 14;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80201E80 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.r[31] = 0xFFFFFFFF80201E9Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x670)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80201E9C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020EC; return;
                } else {
                    cur_pc = 0x80201EAC;
                }
            }
            0x80201EAC => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201F04; return;
                } else {
                    cur_pc = 0x80201EBC;
                }
            }
            0x80201EBC => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r[25] | 0xAu64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[8] | n.r[10];
                n.r[1] = 0x1000000u64;
                n.r[11] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[31] = 0xFFFFFFFF80201EF0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201ef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201EF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80201F04u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80201F04 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80201F50;
                } else {
                    cur_pc = 0x80201F30;
                }
            }
            0x80201F30 => {
                cyc += 6;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80201F50;
                } else {
                    cur_pc = 0x80201F48;
                }
            }
            0x80201F48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80201F54;
                } else {
                    cur_pc = 0x80201F50;
                }
            }
            0x80201F50 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80201F54;
            }
            0x80201F54 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020C8; return;
                } else {
                    cur_pc = 0x80201F5C;
                }
            }
            0x80201F5C => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x2Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020C8; return;
                } else {
                    cur_pc = 0x80201F6C;
                }
            }
            0x80201F6C => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020C8; return;
                } else {
                    cur_pc = 0x80201F74;
                }
            }
            0x80201F74 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020C8; return;
                } else {
                    cur_pc = 0x80201F7C;
                }
            }
            0x80201F7C => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802020C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80201F88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80201f88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80201F88 => {
                cyc += 9;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x706C)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202018; return;
                } else {
                    cur_pc = 0x80201FAC;
                }
            }
            0x80201FAC => {
                cyc += 22;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[14] = 0x12340000u64;
                n.r[15] = 0xFFFFFFFF87650000u64;
                n.r[15] = n.r[15] | 0x4321u64;
                n.r[14] = n.r[14] | 0x5678u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = n.r[10] | 0xDu64;
                n.r[12] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[11] | n.r[12];
                n.r[1] = 0x1000000u64;
                n.r[25] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF80202004u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

